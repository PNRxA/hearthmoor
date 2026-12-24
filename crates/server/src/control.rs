//! How the owner of a dedicated server talks to it while it runs: by starting the program once more, with a question. That works
//! where there is no console, as in a container.
//!
//! The server listens on this computer alone and answers those who know a secret from a file beside the save. An address would
//! not do as proof: strangers seem to come from this computer too, if a tunnel or a proxy passes them on.

use crate::{
    in_english,
    net::random,
    online::{Dedicated, Guest, HostStatus, NotRemoved, Online, Route, why},
    save::with_suffix,
};
use anyhow::{Context, Result, anyhow, bail, ensure};
use std::{
    fs::{self, File},
    io::{ErrorKind, Read, Write},
    net::{Ipv4Addr, TcpStream},
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    sync::{Mutex, Semaphore},
    task::JoinSet,
    time::timeout,
};

const PATIENCE: Duration = Duration::from_secs(20);
/// For whoever has not shown yet that they know the secret, and how many of those may be here at a time.
const INTRODUCTION: Duration = Duration::from_secs(2);
const STRANGERS: usize = 64;
/// How long a question waits for the ones before it. With the time that the longest takes that is less than [`PATIENCE`], so nothing is
/// ever done for somebody who has given up.
const TURN: Duration = Duration::from_secs(8);
/// Longer than any question.
const MAX_QUESTION: u64 = 1024;

#[derive(Clone, Debug, PartialEq)]
pub enum Question {
    /// Who is here with the code, and what it is.
    Guests,
    /// By name, or by the number that `Guests` gives.
    Remove(String),
    NewCode,
}

impl Question {
    fn words(&self) -> String {
        match self {
            Question::Guests => "guests".into(),
            Question::Remove(who) => format!("remove {who}"),
            Question::NewCode => "new code".into(),
        }
    }

    fn parse(words: &str) -> Option<Self> {
        match words.split_once(' ') {
            None if words == "guests" => Some(Question::Guests),
            Some(("remove", who)) => Some(Question::Remove(who.trim().into())),
            Some(("new", "code")) => Some(Question::NewCode),
            _ => None,
        }
    }
}

/// Where a server with this save can be asked.
fn file(save: &Path) -> PathBuf {
    with_suffix(save, ".control")
}

/// Asks the server that has this save open, and returns what it says.
pub fn ask(save: &Path, question: &Question) -> Result<String> {
    let file = file(save);
    let found = fs::read_to_string(&file).with_context(|| {
        format!(
            "no server that can be joined with a code is running with the save {}",
            save.display()
        )
    })?;
    let (port, secret) = found.trim().split_once(' ').context("the control file is damaged")?;
    let mut stream =
        TcpStream::connect((Ipv4Addr::LOCALHOST, port.parse::<u16>()?)).context("the server does not answer")?;
    stream.set_read_timeout(Some(PATIENCE))?;
    stream.write_all(format!("{secret} {}\n", question.words()).as_bytes())?;
    let mut answer = String::new();
    if let Err(e) = stream.read_to_string(&mut answer) {
        ensure!(
            !matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut),
            "the server has not answered for {} seconds. Its log says whether it has done what you asked",
            PATIENCE.as_secs()
        );
        return Err(e).context("the server hung up");
    }
    match answer.split_at_checked(1) {
        Some(("+", answer)) => Ok(answer.into()),
        Some(("-", reason)) => bail!("{reason}"),
        _ => bail!("the server does not answer"),
    }
}

/// Removes its file when dropped.
pub struct Control {
    file: PathBuf,
    secret: Arc<str>,
    listener: TcpListener,
}

impl Control {
    pub async fn open(save: &Path) -> Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
        let secret: [u8; 32] = random().context("no random numbers")?;
        let secret: String = secret.iter().map(|b| format!("{b:02x}")).collect();
        let file = file(save);
        // Left behind by a server that was killed, perhaps with other rights.
        let _ = fs::remove_file(&file);
        let mut options = File::options();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut f = options
            .open(&file)
            .with_context(|| format!("creating {}", file.display()))?;
        writeln!(f, "{} {secret}", listener.local_addr()?.port())?;
        Ok(Self {
            file,
            secret: secret.into(),
            listener,
        })
    }

    /// Carries out one question at a time, but whoever connects and says nothing holds up nobody.
    pub async fn serve(self, server: Arc<Dedicated>) {
        let (strangers, turn) = (Arc::new(Semaphore::new(STRANGERS)), Arc::new(Mutex::new(())));
        let mut tasks = JoinSet::new();
        loop {
            while tasks.try_join_next().is_some() {}
            let Ok(stranger) = strangers.clone().acquire_owned().await else {
                return;
            };
            let Ok((mut stream, _)) = self.listener.accept().await else {
                tokio::time::sleep(Duration::from_millis(100)).await;
                continue;
            };
            let (secret, server, turn) = (self.secret.clone(), server.clone(), turn.clone());
            tasks.spawn(async move {
                let question = timeout(INTRODUCTION, question(&mut stream, &secret)).await;
                drop(stranger);
                let Ok(Ok(question)) = question else { return };
                let answer = match timeout(TURN, turn.lock()).await {
                    Ok(_turn) => reply(&server, &question).await,
                    Err(_) => Err(anyhow!(
                        "the server is busy with other questions, so nothing was done. Try again"
                    )),
                };
                let answer = answer.map_or_else(|e| format!("-{}", in_english(&e)), |text| format!("+{text}"));
                let _ = timeout(INTRODUCTION, async {
                    stream.write_all(answer.as_bytes()).await?;
                    stream.shutdown().await
                })
                .await;
            });
        }
    }
}

/// An error means that they do not know the secret, or that this is no question.
async fn question(stream: &mut tokio::net::TcpStream, secret: &str) -> Result<Question> {
    let mut said = Vec::new();
    let mut reader = stream.take(MAX_QUESTION);
    while !said.ends_with(b"\n") {
        ensure!(reader.read_buf(&mut said).await? > 0, "hung up");
    }
    let said = String::from_utf8(said)?;
    let (theirs, question) = said.trim_end().split_once(' ').context("no question")?;
    ensure!(same(theirs, secret), "wrong secret");
    Question::parse(question).context("not a question")
}

/// Whom the owner means: a number from the list, or else a name. Players choose their names, so a number always goes first, and nobody
/// is removed if more than one goes by that name.
fn find<'a>(guests: &'a [Guest], who: &str) -> Result<&'a Guest> {
    if let Some(guest) = guests.iter().find(|g| g.id.to_string() == who) {
        return Ok(guest);
    }
    let called = |g: &&Guest| g.players.iter().any(|p| p.name.to_lowercase() == who.to_lowercase());
    let mut named = guests.iter().filter(called);
    let guest = named
        .next()
        .with_context(|| format!("nobody called \"{who}\" is here with the code"))?;
    ensure!(
        named.next().is_none(),
        "more than one guest is called \"{who}\". Use the number that --guests shows"
    );
    Ok(guest)
}

impl Drop for Control {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.file);
    }
}

fn same(a: &str, b: &str) -> bool {
    use sha2::{Digest, Sha256};
    // Digests, so how long this takes says nothing about the secret.
    Sha256::digest(a) == Sha256::digest(b)
}

async fn reply(server: &Dedicated, question: &Question) -> Result<String> {
    let online = server.online().context("the server is stopping")?;
    match question {
        Question::Guests => Ok(list(&online)),
        Question::Remove(who) => {
            let guests = online.guests();
            let guest = find(&guests, who)?;
            // The code of a dedicated server stays, and that is what the other error would tell us.
            ensure!(
                online.ban(guest.id) != Err(NotRemoved::Unknown),
                "{} is not on the list any more, so nobody was removed",
                describe(guest)
            );
            tracing::info!("removed {}", describe(guest));
            Ok(format!(
                "Removed {}. The same player cannot come back until this server restarts.\nThe code is still the same, so they \
                 could come back as somebody new. Use --new-code if they do.",
                describe(guest)
            ))
        }
        Question::NewCode => {
            drop(online);
            let online = server.new_code()?;
            let code = timeout(PATIENCE / 2, online.online()).await;
            let code = code.context("the new code is not there yet, it will be in the log")??;
            Ok(format!(
                "The new code is {code}. The old one leads nowhere from now on, and those who came with it were cut off."
            ))
        }
    }
}

fn list(online: &Online) -> String {
    let code = match (online.status(), online.code()) {
        (HostStatus::Online, Some(code)) => format!("Friends can join with the code {code}."),
        (HostStatus::Retrying(e) | HostStatus::Failed(e), _) => {
            format!("Nobody new can join with the code: {}", why(&e))
        }
        _ => "Going online.".into(),
    };
    let guests = online.guests();
    let lines = guests.iter().map(|g| {
        let route = match g.route {
            Route::Direct => "direct",
            Route::Relayed => "relayed",
        };
        match g.gone {
            true => format!("\n{}  {} (has left)", g.id, describe(g)),
            false => format!("\n{}  {} ({route}, {} ms)", g.id, describe(g), g.ping.as_millis()),
        }
    });
    let lines: String = lines.collect();
    if lines.is_empty() {
        code + "\nNobody has come with the code lately."
    } else {
        code + "\nCame with the code:" + &lines
    }
}

fn describe(guest: &Guest) -> String {
    let players: Vec<String> = guest
        .players
        .iter()
        .map(|p| match &p.realm {
            Some(realm) => format!("{}, ruler of {realm}", p.name),
            None if guest.gone => p.name.clone(),
            None => format!("{}, at the door", p.name),
        })
        .collect();
    if players.is_empty() {
        "somebody who is still arriving".into()
    } else {
        players.join(" and ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn questions_survive_the_way() {
        for q in [
            Question::Guests,
            Question::Remove("Bob the Second".into()),
            Question::NewCode,
        ] {
            assert_eq!(Question::parse(&q.words()), Some(q));
        }
        assert_eq!(Question::parse("shut down"), None);
    }
}
