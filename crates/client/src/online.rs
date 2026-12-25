//! Playing over the internet with a code, through Lilypad: hosting our own world, and finding the way to somebody else's.
//! Nothing here waits for the network, so the game may ask every frame. See "Online play" in docs/ARCHITECTURE.md.

use crate::{address::Address, files};
use hm_protocol::{CROWDED, PROTOCOL_VERSION, REMOVED, deed, oath, watchword};
use hm_server::{
    Door,
    online::{Error, GuestDoor, HostStatus, Lilypad, Online, Route, built_in, lilypad, wanted},
    proof::{Watchword, has_signed},
};
use hm_words::{say, which};
use lilypad::{Code, JoinOptions, JoinStatus, Joining};
use ring::signature::{Ed25519KeyPair, KeyPair};
use std::{
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
    time::Duration,
};

/// Players in a world that is open to friends, the host included.
pub const OPEN_GAME_PLAYERS: u32 = 16;
/// Long enough for goodbyes. The game is closing and nobody sees it wait.
const FAREWELL: Duration = Duration::from_millis(500);

/// Where the Lilypad server is. The variable decides when it is there, also to say that there is none: tests set it to "off" and
/// then never go near the server that releases are built for.
fn server_address() -> Option<String> {
    match std::env::var("LILYPAD_SERVER") {
        Ok(set) => wanted(&set).map(String::from),
        Err(_) => built_in().map(String::from),
    }
}

/// Why online play cannot be used at all, or "".
pub fn trouble() -> String {
    match server_address().map(|a| a.parse::<lilypad::ServerAddr>()) {
        Some(Ok(_)) => String::new(),
        Some(Err(e)) => said(&e),
        None => say!("Online play is not set up in this build of the game. Everything else works as usual."),
    }
}

/// What went wrong, in words for players. Lilypad has them too, but only in English, and it does not know which of two versions is
/// the older one.
pub fn said(e: &Error) -> String {
    let host = match e {
        Error::VersionMismatch { host } => host,
        Error::BadServerAddress => return say!("The online server address in the settings is not valid."),
        Error::ServerUnreachable => {
            return say!("The online server can't be reached. Check your internet connection and try again.");
        }
        Error::ServerNotTrusted => {
            return say!(
                "The online server is not the one this game expects. Update the game or check the server address."
            );
        }
        Error::ServerFull => return say!("The online server is full right now. Try again later."),
        Error::TooManyAttempts => return say!("Too many attempts. Wait a minute and try again."),
        Error::BadCode => return say!("That is not a valid code. Codes look like {code}.", code = "7K3M-QX9D"),
        Error::CodeNotFound => {
            return say!(
                "No game with that code is online. Check the code, and ask your friend whether their game is still open and still has the same code."
            );
        }
        Error::WrongGame => return say!("That code belongs to a different game."),
        Error::HostFull => return say!("That game is full."),
        Error::NotUsed => {
            return say!("The connection was closed because your game did not use it. You can join again.");
        }
        Error::HostNotOpen => return say!("That game is not letting anybody new in at the moment."),
        // Whoever is removed by the host hears `REMOVED` from the game. Lilypad would say the same of those who only had no room.
        Error::Kicked => {
            return say!(
                "Your friend's game has ended the connection. That happens when many people try to join at once. You can try again."
            );
        }
        Error::HostGone => return say!("The host has closed the game or lost their connection."),
        Error::TimedOut => return say!("The host could not be reached. Try again in a moment."),
        Error::CodeIsPermanent => return say!("This server always keeps its code."),
        Error::ServerTooOld => return say!("The online server is too old to give out a new code."),
        Error::ServerCannotHide => {
            return say!(
                "The online server needs an update before it can hide IP addresses, so nobody can join yet. It works without that: stop hosting, leave \"Hide my IP address (slower)\" out and host again."
            );
        }
        Error::Local(why) => return say!("Something went wrong on this computer: {why}", why),
        e => return e.to_string(),
    };
    match host.parse::<u32>() {
        Ok(host) if host < PROTOCOL_VERSION => {
            say!("Your friend's game is older than yours. They have to update it, then you can play together.")
        }
        Ok(host) if host > PROTOCOL_VERSION => {
            say!("Your game is older than your friend's. Update it, then you can play together.")
        }
        // Lilypad puts words there for guests whose Lilypad is too old for the host's.
        Err(_) if host.starts_with("newer") => {
            say!("Your game is older than your friend's. Update it, then you can play together.")
        }
        _ => say!("Your friend has another version of the game. Both of you need the newest one."),
    }
}

/// For guests whose friend is gone, and does not come back with the code that we know.
pub fn said_when_missed() -> String {
    say!("Your friend's game cannot be found any more. They have closed it, lost their connection or changed the code.")
}

/// The same for a host whose game keeps trying by itself. Lilypad would ask them to try again, for which there is no button.
pub fn said_while_trying(e: &Error) -> String {
    match e {
        Error::ServerUnreachable => say!("The online server can't be reached at the moment."),
        Error::ServerFull => say!("The online server is full at the moment."),
        Error::TooManyAttempts => say!("The online server is too busy at the moment."),
        e => said(e),
    }
}

/// The code in what somebody has pasted, which may be the whole message it came in. `None` if there is no code, or more than one.
pub fn find_code(text: &str) -> Option<String> {
    if let Ok(code) = text.parse::<Code>() {
        return Some(code.to_string());
    }
    // In a sentence only as we write it, or every long word would be one.
    let is_dash = |c: char| matches!(c, '-' | '\u{2010}'..='\u{2015}');
    let words = text.split(|c: char| !c.is_ascii_alphanumeric() && !is_dash(c));
    let written = |w: &&str| {
        let mut halves = w.split(is_dash);
        let four = |h: Option<&str>| h.is_some_and(|h| h.len() == 4);
        let shaped = four(halves.next()) && four(halves.next()) && halves.next().is_none();
        shaped && !w.chars().any(|c| c.is_ascii_lowercase())
    };
    let mut codes: Vec<String> = words
        .filter(written)
        .filter_map(|w| Some(w.parse::<Code>().ok()?.to_string()))
        .collect();
    codes.dedup();
    codes.pop().filter(|_| codes.is_empty())
}

/// What we tell a world that we join with a code.
pub struct Answer {
    pub key: [u8; 32],
    pub signature: Vec<u8>,
    pub watchword: Option<Vec<u8>>,
}

/// Why we tell it nothing.
#[derive(Debug, PartialEq)]
pub enum Doubt {
    NoHost,
    /// They claim to be a world, and are not.
    Impostor,
}

/// The way to a world whose host gave us a code.
///
/// It ends at an address on this computer, **but what answers there is a stranger's server**: it is treated like any other out
/// there, and its address, which is another one every time, is never shown, saved or used as a name for anything.
pub struct Invitation {
    lily: Arc<Lilypad>,
    code: Code,
    options: JoinOptions,
    /// Never leaves this computer, see [`Invitation::answer`].
    root: [u8; 32],
    joining: Mutex<Arc<Joining>>,
    lasting: AtomicBool,
}

impl Invitation {
    /// Finds out whether `typed` can be a code, and if so starts looking for its host.
    fn new(lily: Arc<Lilypad>, typed: &str, options: JoinOptions, root: [u8; 32]) -> Result<Self, Error> {
        let code = typed.parse()?;
        let joining = lily.join(typed, options)?;
        Ok(Self {
            lily,
            code,
            options,
            root,
            joining: Mutex::new(Arc::new(joining)),
            lasting: AtomicBool::new(false),
        })
    }

    pub fn status(&self) -> JoinStatus {
        self.joining().status()
    }

    pub fn code(&self) -> String {
        self.code.to_string()
    }

    /// The host hides everyone's address, ours included. Known before anything connects to them, and true whatever we have chosen
    /// ourselves.
    pub fn host_hides(&self) -> bool {
        self.joining().relay_only() == Some(true)
    }

    /// The host has told us that the code stays good.
    pub fn is_lasting(&self) -> bool {
        self.lasting.load(Relaxed)
    }

    fn joining(&self) -> Arc<Joining> {
        self.lock().clone()
    }

    fn lock(&self) -> MutexGuard<'_, Arc<Joining>> {
        self.joining.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Waits for the way to be there.
    pub async fn address(&self) -> Result<Address, Error> {
        let at = self.joining().connected().await?;
        Ok(Address {
            secure: false,
            host: at.ip().to_string(),
            port: at.port(),
            path: "/".into(),
        })
    }

    /// Waits until it is over.
    pub async fn ended(&self) -> Error {
        self.joining().ended().await
    }

    /// Looks for the same host anew.
    pub fn again(&self) -> Result<(), Error> {
        let joining = self.lily.join(&self.code.to_string(), self.options)?;
        *self.lock() = Arc::new(joining);
        Ok(())
    }

    /// The public key of the host, as text. The only name for them that is good for keeping anything under: neither the code nor
    /// the address on this computer stay theirs.
    pub fn host(&self) -> Option<String> {
        Some(self.joining().host_id()?.to_string())
    }

    /// Our key in this world, what we sign with it, and that we know the password. Each world has a key of its own, so that hosts cannot
    /// tell from them that we are the same player. A world shows with its `shown` deed that it is the one it says, so nobody can find
    /// out by claiming to be another. All of it is good for this host only: see [`oath`]. If we do not know who that is, nothing may
    /// be signed.
    pub fn answer(
        &self,
        world: &[u8; 32],
        nonce: &[u8; 32],
        shown: &[u8],
        password: Option<&str>,
        lasting: bool,
    ) -> Result<Answer, Doubt> {
        let host = self.joining().host_id().ok_or(Doubt::NoHost)?;
        let host = host.as_bytes();
        if !has_signed(world, &deed(world, host), shown) {
            return Err(Doubt::Impostor);
        }
        self.lasting.store(lasting, Relaxed);
        let seed = files::seed_for(&self.root, world);
        let pair = Ed25519KeyPair::from_seed_unchecked(&seed).expect("any 32 bytes are a seed");
        let signature = pair.sign(&oath(world, nonce, host));
        Ok(Answer {
            key: pair.public_key().as_ref().try_into().expect("keys have 32 bytes"),
            signature: signature.as_ref().to_vec(),
            watchword: password.map(|p| Watchword::new(p, world).say(&watchword(world, nonce, host))),
        })
    }

    /// See `code_state` of the bridge. `been_in` says whether we have seen the world, and `reason` is the message for the player.
    pub fn code_state(&self, been_in: bool, reason: &str) -> &'static str {
        match self.status() {
            _ if which(reason) == REMOVED => "removed",
            _ if which(reason) == CROWDED => "",
            // Without a word, so it was for lack of room, as far as anybody can tell.
            JoinStatus::Ended(Error::Kicked) => "",
            JoinStatus::Ended(Error::BadCode | Error::WrongGame) => "wrong",
            _ if been_in && !self.is_lasting() => "spent",
            _ => "",
        }
    }
}

/// Our own world, while it runs.
struct Hosted {
    door: GuestDoor,
    /// `None` once stopped. The door stays, for the next time.
    online: Option<Online>,
    hidden: bool,
    /// As last told to the player.
    was: HostStatus,
}

/// Something the player should hear about, even if they are not looking at the window about it.
pub enum News {
    Lost(Error),
    Back,
    GivenUp(Error),
}

/// Everything about online play that the game keeps. Lilypad starts when it is first needed and stays.
#[derive(Default)]
pub struct Desk {
    lily: Option<(String, Arc<Lilypad>)>,
    hosted: Option<Hosted>,
}

impl Desk {
    fn lily(&mut self) -> Result<Arc<Lilypad>, String> {
        let address = server_address().ok_or_else(trouble)?;
        if let Some((_, lily)) = self.lily.as_ref().filter(|l| l.0 == address) {
            return Ok(lily.clone());
        }
        let lily = Arc::new(lilypad(&address).map_err(|e| said(&e))?);
        self.lily = Some((address, lily.clone()));
        Ok(lily)
    }

    pub fn join(&mut self, typed: &str, hide_ip: bool, root: [u8; 32]) -> Result<Invitation, String> {
        let options = JoinOptions { relay_only: hide_ip };
        let lily = self.lily()?;
        Invitation::new(lily, typed, options, root).map_err(|e| said(&e))
    }

    /// Puts our world online, on a door of its own that nobody but Lilypad is told about.
    pub fn host(&mut self, door: &Door, hide_ip: bool) -> Result<(), String> {
        let lily = self.lily()?;
        if self.hosted.is_none() {
            let door = GuestDoor::open(door.clone(), lily, OPEN_GAME_PLAYERS, OPEN_GAME_PLAYERS - 1, false);
            self.hosted = Some(Hosted {
                door: door.map_err(|e| say!("Could not open your world: {why}", why = format!("{e:#}")))?,
                online: None,
                hidden: hide_ip,
                was: HostStatus::Starting,
            });
        }
        if let Some(h) = &mut self.hosted {
            // The old one first, or the new one would count as one host more.
            h.online = None;
            h.was = HostStatus::Starting;
            h.online = Some(h.door.host(hide_ip, None));
            h.hidden = hide_ip;
        }
        Ok(())
    }

    pub fn online(&self) -> Option<&Online> {
        self.hosted.as_ref()?.online.as_ref()
    }

    /// Whether we and our guests cannot learn each other's address.
    pub fn is_hidden(&self) -> bool {
        self.hosted.as_ref().is_some_and(|h| h.hidden)
    }

    /// Guests are told, and cut off. The game goes on.
    pub fn stop(&mut self) {
        if let Some(online) = self.hosted.as_mut().and_then(|h| h.online.take()) {
            Arc::new(online).close(&say!("Your friend has stopped hosting online."));
        }
    }

    /// Our world is closed. Only after its server has stopped, whose goodbye would not reach the guests otherwise.
    pub fn world_closed(&mut self) {
        self.hosted = None;
    }

    /// For the end of the program, after everything else.
    pub fn shut_down(&mut self) {
        self.hosted = None;
        if let Some((_, lily)) = self.lily.take() {
            lily.shut_down(FAREWELL);
        }
    }

    pub fn news(&mut self) -> Option<News> {
        let h = self.hosted.as_mut()?;
        let now = h.online.as_ref()?.status();
        if now == h.was {
            return None;
        }
        // On the way to a new code it is `Starting` for a moment, which is nothing to talk about.
        let was = match now {
            HostStatus::Starting => return None,
            _ => std::mem::replace(&mut h.was, now.clone()),
        };
        match (was, now) {
            (HostStatus::Retrying(_), HostStatus::Online) => Some(News::Back),
            (HostStatus::Retrying(_), HostStatus::Retrying(_)) => None,
            (_, HostStatus::Retrying(e)) => Some(News::Lost(e)),
            (_, HostStatus::Failed(e)) => Some(News::GivenUp(e)),
            _ => None,
        }
    }
}

pub fn route_id(route: Route) -> &'static str {
    match route {
        Route::Direct => "direct",
        Route::Relayed => "relayed",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::net::{Event, Link, Session, Target, tests::next};
    use futures_util::{SinkExt, StreamExt};
    use hm_content::*;
    use hm_protocol::*;
    use hm_server::{
        ServerConfig, ServerHandle, SimConfig, Tuning, online::HostOptions, proof::WorldKey, spawn, spawn_with,
    };
    use iroh_base::SecretKey;
    use lilypad_server::Server;
    use std::time::Instant;
    use tokio::{
        net::{TcpListener, TcpStream},
        runtime::Runtime,
        time::timeout,
    };
    use tokio_tungstenite::{WebSocketStream, tungstenite::Message};

    /// What tells us apart from everybody else at addresses. Nobody we join with a code may ever see it.
    const ROOT: [u8; 32] = [9; 32];
    const PATIENCE: Duration = Duration::from_secs(30);

    /// Ports to try, for one that is free for both TCP and UDP. Windows hands them out in order and keeps whole blocks of either kind to
    /// itself, so after the first they are spread.
    fn ports() -> impl Iterator<Item = u16> {
        use std::hash::{BuildHasher, Hasher, RandomState};
        let spread = || 20_000 + (RandomState::new().build_hasher().finish() % 29_000) as u16;
        std::iter::once(0).chain(std::iter::repeat_with(spread)).take(40)
    }

    fn lily_config(port: u16) -> lilypad_server::Config {
        let bind = (std::net::Ipv4Addr::LOCALHOST, port).into();
        lilypad_server::Config::new(bind, SecretKey::from_bytes(&[5; 32]))
    }

    async fn lily_server() -> Server {
        for port in ports() {
            if let Ok(s) = Server::start(lily_config(port)).await {
                return s;
            }
        }
        panic!("no port is free");
    }

    fn lily(at: &Server) -> Arc<Lilypad> {
        Arc::new(lilypad(&at.address("127.0.0.1").to_string()).unwrap())
    }

    fn hello() -> Hello {
        Hello {
            version: PROTOCOL_VERSION,
            token: [0; 32],
            name: "Bob".into(),
            culture: Culture::Aldermoor,
            password: None,
            signature: None,
            watchword: None,
        }
    }

    fn open(invitation: Arc<Invitation>) -> Link {
        Link::open(Session {
            target: Target::Code(invitation),
            hello: hello(),
            shelf: None,
        })
    }

    fn link(at: &Server, code: &str) -> (Link, Arc<Invitation>) {
        let options = JoinOptions::default();
        let invitation = Arc::new(Invitation::new(lily(at), code, options, ROOT).unwrap());
        (open(invitation.clone()), invitation)
    }

    fn world() -> ServerHandle {
        spawn(ServerConfig {
            bind: "127.0.0.1:0".parse().unwrap(),
            solo: true,
            max_players: 1,
            sim: SimConfig {
                width: 128,
                height: 128,
                ai_civs: 0,
                ..Default::default()
            },
            ..Default::default()
        })
        .unwrap()
    }

    fn ended(link: &Link) -> String {
        let end = Instant::now() + PATIENCE;
        while Instant::now() < end {
            if let Event::Ended(reason) = next(link) {
                assert!(
                    !reason.contains("127.0.0.1"),
                    "an address nobody can do anything with: {reason}"
                );
                return reason;
            }
        }
        panic!("it never ended");
    }

    fn play(link: &Link) {
        assert!(matches!(next(link), Event::Msg(ServerMsg::Lobby(_))));
        link.send(ClientMsg::Join(JoinMode::Auto));
        assert!(matches!(next(link), Event::Msg(ServerMsg::Welcome { host: false, .. })));
    }

    #[test]
    fn plays_with_a_code_until_removed_or_the_host_leaves() {
        let rt = Runtime::new().unwrap();
        let at = rt.block_on(lily_server());
        let server = world();
        let door = GuestDoor::open(server.door(), lily(&at), OPEN_GAME_PLAYERS, 15, false).unwrap();
        let online = door.host(false, None);
        let code = rt.block_on(async { timeout(PATIENCE, online.online()).await.unwrap().unwrap() });

        let (guest, invitation) = link(&at, &code.to_string().to_lowercase());
        play(&guest);
        assert!(!invitation.is_lasting());
        assert!(matches!(invitation.status(), JoinStatus::Connected { .. }));
        // For lack of room, as the host's game does it by itself. Nobody was removed, so nobody is told that.
        online.kick(online.guests()[0].id);
        let why = ended(&guest);
        assert!(why.contains("try again") && !why.contains("removed"), "{why}");
        assert_eq!(invitation.status(), JoinStatus::Ended(Error::Kicked));
        assert_eq!(invitation.code_state(true, &why), "");
        // The code is still good, but whoever was thrown out does not knock again by themselves.
        std::thread::sleep(Duration::from_secs(3));
        assert!(online.guests().iter().all(|g| g.gone));

        let (guest, invitation) = link(&at, &code.to_string());
        play(&guest);
        let here = online.guests().into_iter().find(|g| !g.gone).unwrap();
        online.ban(here.id).unwrap();
        let why = ended(&guest);
        assert_eq!((which(&why), invitation.code_state(true, &why)), (REMOVED, "removed"));
        assert!(online.guests().is_empty(), "nobody is left to be removed");
        let code = rt.block_on(async { timeout(PATIENCE, online.online()).await.unwrap().unwrap() });

        // Everybody hears it when the world is closed.
        let friend = Arc::new(Invitation::new(lily(&at), &code.to_string(), JoinOptions::default(), [8; 32]).unwrap());
        let guest = open(friend);
        play(&guest);
        server.stop();
        assert!(ended(&guest).contains("clos"));

        // And if there was no time to say it, Lilypad knows.
        let server = world();
        let door = GuestDoor::open(server.door(), lily(&at), OPEN_GAME_PLAYERS, 15, false).unwrap();
        let online = door.host(false, None);
        let code = rt.block_on(async { timeout(PATIENCE, online.online()).await.unwrap().unwrap() });
        let (guest, _) = link(&at, &code.to_string());
        play(&guest);
        drop(online);
        assert_eq!(ended(&guest), said_when_missed());

        let (nobody, _) = link(&at, &code.to_string());
        assert_eq!(ended(&nobody), said(&Error::CodeNotFound));
        let friend = lily(&at);
        rt.block_on(at.shut_down());
        let options = JoinOptions::default();
        let gone = Arc::new(Invitation::new(friend, &code.to_string(), options, ROOT).unwrap());
        let nobody = open(gone);
        assert_eq!(ended(&nobody), said(&Error::ServerUnreachable));
    }

    /// A guest who has chosen nothing.
    #[test]
    fn a_host_can_hide_everybody() {
        let rt = Runtime::new().unwrap();
        let at = rt.block_on(lily_server());
        let server = world();
        let door = GuestDoor::open(server.door(), lily(&at), OPEN_GAME_PLAYERS, 15, false).unwrap();
        for hides in [true, false] {
            let online = door.host(hides, None);
            let code = rt.block_on(async { timeout(PATIENCE, online.online()).await.unwrap().unwrap() });
            let (guest, invitation) = link(&at, &code.to_string());
            play(&guest);
            assert_eq!(invitation.host_hides(), hides);
            assert!(
                !invitation.options.relay_only,
                "what we have chosen ourselves is another matter"
            );
            if hides {
                std::thread::sleep(Duration::from_secs(4));
                assert!(online.guests().iter().all(|g| g.route == Route::Relayed));
            }
        }
    }

    /// A Lilypad server gives out leave to use it for 48 hours. Here that is over after a second, and then the server starts again.
    #[test]
    fn a_long_game_outlives_the_lilypad_server() {
        let rt = Runtime::new().unwrap();
        let brief = |port| {
            let mut config = lily_config(port);
            config.limits.token_time = Duration::from_secs(1);
            config
        };
        let (mut at, port) = rt.block_on(async {
            for port in ports() {
                if let Ok(s) = Server::start(brief(port)).await {
                    let port = s.address("127.0.0.1").port;
                    return (s, port);
                }
            }
            panic!("no port is free")
        });
        let server = world();
        let door = GuestDoor::open(server.door(), lily(&at), OPEN_GAME_PLAYERS, 15, true).unwrap();
        // Everything goes through the server, so that it is felt when it is gone.
        let online = door.host(true, None);
        let code = rt.block_on(async { timeout(PATIENCE, online.online()).await.unwrap().unwrap() });
        let (guest, _) = link(&at, &code.to_string());
        play(&guest);
        std::thread::sleep(Duration::from_secs(3));

        // It takes a while until both sides give up the old way.
        let hears = |what: &str, wanted: fn(&Event) -> bool| {
            let since = Instant::now();
            while !guest.poll().is_some_and(|e| wanted(&e)) {
                assert!(since.elapsed() < PATIENCE * 2, "{what}");
                std::thread::sleep(Duration::from_millis(10));
            }
        };
        rt.block_on(at.shut_down());
        hears("they notice", |e| matches!(e, Event::Reconnecting(_)));
        assert!(matches!(online.status(), HostStatus::Retrying(_)));
        let since = Instant::now();
        at = rt.block_on(async {
            loop {
                match Server::start(brief(port)).await {
                    Ok(s) => return s,
                    Err(e) => assert!(since.elapsed() < PATIENCE, "{e:#}"),
                }
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        });
        hears("they are back", |e| matches!(e, Event::Msg(ServerMsg::Welcome { .. })));
        assert_eq!((online.status(), online.code()), (HostStatus::Online, Some(code)));
        let (another, _) = link(&at, &code.to_string());
        assert!(matches!(next(&another), Event::Msg(ServerMsg::Lobby(_))));
    }

    /// Rust programs ignore SIGPIPE and do not notice what it does to Godot, so the test runs once more as a program that does not.
    /// It hosts and joins, while its connections to the Lilypad server break at the worst moment, again and again.
    #[cfg(unix)]
    #[test]
    fn a_connection_that_is_gone_does_not_end_the_game() {
        use std::io::{BufRead, BufReader, Read};
        const NAME: &str = "online::tests::a_connection_that_is_gone_does_not_end_the_game";
        if let Ok(at) = std::env::var("PIPE_LILYPAD") {
            return unlike_rust(&at);
        }
        let rt = Runtime::new().unwrap();
        let at = rt.block_on(lily_server());
        let mut address = at.address("127.0.0.1");
        let (cut, is_cut) = tokio::sync::watch::channel(false);
        let ended = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        address.port = rt.block_on(road(([127, 0, 0, 1], address.port).into(), is_cut, ended.clone()));
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", NAME, "--nocapture"])
            .env("PIPE_LILYPAD", address.to_string())
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let mut out = BufReader::new(child.stdout.take().unwrap());
        let mut line = String::new();
        while !line.contains("playing") {
            line.clear();
            assert_ne!(out.read_line(&mut line).unwrap(), 0, "it ended early");
        }
        cut.send(true).unwrap();
        std::thread::sleep(Duration::from_secs(3));
        assert_eq!(child.try_wait().unwrap(), None, "it ended when the connection did");
        assert!(ended.load(Relaxed) > 0, "nothing was cut");
        drop(child.stdin.take());
        let mut rest = String::new();
        out.read_to_string(&mut rest).unwrap();
        assert!(child.wait().unwrap().success(), "{rest}");
    }

    #[cfg(unix)]
    fn unlike_rust(at: &str) {
        // SAFETY: only the default action is set, which needs no handler.
        unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) };
        let mine = Arc::new(lilypad(at).unwrap());
        let server = world();
        let door = GuestDoor::open(server.door(), mine.clone(), OPEN_GAME_PLAYERS, 15, false).unwrap();
        let online = door.host(false, None);
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let code = rt.block_on(async { timeout(PATIENCE, online.online()).await.unwrap().unwrap() });
        let options = JoinOptions { relay_only: true };
        let invitation = Invitation::new(mine, &code.to_string(), options, ROOT).unwrap();
        let guest = open(Arc::new(invitation));
        play(&guest);
        #[cfg(target_os = "linux")]
        all_block_sigpipe();
        println!("playing");
        std::io::stdin().read_line(&mut String::new()).unwrap();
    }

    /// Not every one of them can be brought to write at the wrong moment today, but each might after the next update of a library.
    #[cfg(target_os = "linux")]
    fn all_block_sigpipe() {
        let mut ours = std::collections::BTreeMap::new();
        for task in std::fs::read_dir("/proc/self/task").unwrap() {
            let Ok(status) = std::fs::read_to_string(task.unwrap().path().join("status")) else {
                continue;
            };
            let of = |what: &str| status.lines().find_map(|l| l.strip_prefix(what)).unwrap().trim();
            let (name, blocked) = (of("Name:"), u64::from_str_radix(of("SigBlk:"), 16).unwrap());
            if ["hearthmoor", "lilypad", "tokio"].iter().any(|n| name.starts_with(n)) {
                assert_ne!(blocked & 1 << (libc::SIGPIPE - 1), 0, "{name}");
                *ours.entry(name.to_string()).or_insert(0) += 1;
            }
        }
        for name in ["hearthmoor-net", "hearthmoor-serv", "hearthmoor-io", "lilypad"] {
            assert!(ours.contains_key(name), "{name} is not among {ours:?}");
        }
    }

    /// Passes connections on until they are cut. Whoever connects after that gets the first answer together with the end of the
    /// connection: in TLS it is their turn then, and nobody is left to write to.
    #[cfg(unix)]
    async fn road(
        to: std::net::SocketAddr,
        cut: tokio::sync::watch::Receiver<bool>,
        ended: Arc<std::sync::atomic::AtomicUsize>,
    ) -> u16 {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            while let Ok((mut near, _)) = listener.accept().await {
                let (mut cut, ended) = (cut.clone(), ended.clone());
                tokio::spawn(async move {
                    let mut far = TcpStream::connect(to).await?;
                    if !*cut.borrow() {
                        tokio::select! {
                            _ = tokio::io::copy_bidirectional(&mut near, &mut far) => {}
                            _ = cut.changed() => {}
                        }
                        return Ok(());
                    }
                    let mut part = [0; 16384];
                    let n = near.read(&mut part).await?;
                    far.write_all(&part[..n]).await?;
                    let n = far.read(&mut part).await?;
                    near.write_all(&part[..n]).await?;
                    near.shutdown().await?;
                    ended.fetch_add(1, Relaxed);
                    // Closing it now is a reset.
                    near.set_zero_linger()
                });
            }
        });
        port
    }

    #[test]
    fn whoever_makes_room_for_others_hears_why() {
        let rt = Runtime::new().unwrap();
        let at = rt.block_on(lily_server());
        let tuning = Tuning {
            guest_patience: Duration::from_secs(4),
            ..Tuning::default()
        };
        let config = ServerConfig {
            bind: "127.0.0.1:0".parse().unwrap(),
            solo: true,
            ..ServerConfig::default()
        };
        let server = spawn_with(config, tuning).unwrap();
        let door = GuestDoor::open(server.door(), lily(&at), OPEN_GAME_PLAYERS, 15, false).unwrap();
        let options = HostOptions {
            max_guests: 4,
            ..HostOptions::default()
        };
        let online = door.host_with(options);
        let code = rt.block_on(async { timeout(PATIENCE, online.online()).await.unwrap().unwrap() });
        let (guest, _) = link(&at, &code.to_string());
        assert!(matches!(next(&guest), Event::Msg(ServerMsg::Lobby(_))));
        assert_eq!(which(&ended(&guest)), CROWDED, "and not that the host has removed them");
        let (guest, _) = link(&at, &code.to_string());
        play(&guest);
    }

    /// Somebody else's program behind a code, which may say anything.
    struct Stranger(WebSocketStream<TcpStream>);

    impl Stranger {
        async fn accept(listener: &TcpListener) -> Self {
            let (tcp, _) = listener.accept().await.unwrap();
            Self(tokio_tungstenite::accept_async(tcp).await.unwrap())
        }

        async fn send(&mut self, msg: ServerMsg) {
            self.0.send(Message::binary(encode(&msg))).await.unwrap();
        }

        /// `None` if they hang up.
        async fn recv(&mut self) -> Option<ClientMsg> {
            loop {
                match self.0.next().await?.ok()? {
                    Message::Binary(b) => return Some(decode(&b).unwrap()),
                    Message::Close(_) => return None,
                    _ => {}
                }
            }
        }

        async fn challenge(&mut self, world: u8, host: &[u8; 32], lasting: bool) -> Hello {
            let key = WorldKey::new(&[world; 32]);
            let (world, nonce) = (key.number(), [7; 32]);
            let deed = key.sign(&deed(&world, host));
            self.send(ServerMsg::Challenge {
                world,
                nonce,
                deed,
                lasting,
            })
            .await;
            match self.recv().await {
                Some(ClientMsg::Hello(h)) => h,
                other => panic!("{other:?}"),
            }
        }

        async fn let_in(&mut self) {
            self.send(ServerMsg::Lobby(Lobby {
                server_name: "S".into(),
                players: 0,
                max_players: 1,
                year: 1,
                season: Season::Spring,
                civs: vec![],
                yours: None,
                scenario: None,
                map: None,
                packs: vec![],
            }))
            .await;
            assert!(matches!(self.recv().await, Some(ClientMsg::Join(_))));
            self.send(ServerMsg::Welcome {
                player: PlayerId(1),
                civ: Default::default(),
                map_w: 1,
                map_h: 1,
                start: Default::default(),
                host: false,
                resumed: false,
            })
            .await;
        }
    }

    #[test]
    fn hosts_learn_a_key_and_nothing_else() {
        let rt = Runtime::new().unwrap();
        let at = rt.block_on(lily_server());
        let (listener, hosting, code) = rt.block_on(async {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let hosting = lily(&at).host(listener.local_addr().unwrap(), HostOptions::default());
            let code = timeout(PATIENCE, hosting.online()).await.unwrap().unwrap().to_string();
            (listener, hosting, code)
        });
        let host = *hosting.host_id().unwrap().as_bytes();
        let visit = |world| {
            let (link, invitation) = link(&at, &code);
            let hello = rt.block_on(async { Stranger::accept(&listener).await.challenge(world, &host, true).await });
            assert!(invitation.is_lasting());
            drop(link);
            hello
        };
        let (one, again, other) = (visit(1), visit(1), visit(2));
        assert_eq!(one.token, again.token, "the same player in the same world");
        assert_ne!(one.token, other.token, "but nobody can follow them to another");
        assert_ne!(one.token, ROOT);
        assert!(one.signature.is_some());

        // Whoever does not ask hears nothing, least of all what we would tell a server at an address.
        let (link, _) = link(&at, &code);
        let heard = rt.block_on(async {
            let mut stranger = Stranger::accept(&listener).await;
            stranger
                .send(ServerMsg::Refused {
                    reason: "Who are you?".into(),
                })
                .await;
            stranger.recv().await
        });
        assert_eq!(heard, None);
        assert!(ended(&link).contains("does not understand"));
        drop(hosting);
    }

    /// Eve answers a code of her own, or whoever runs the Lilypad server answers somebody else's.
    #[test]
    fn nobody_in_between_learns_the_password_or_who_plays_where() {
        let rt = Runtime::new().unwrap();
        let at = rt.block_on(lily_server());
        let (listener, hosting, code) = rt.block_on(async {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let hosting = lily(&at).host(listener.local_addr().unwrap(), HostOptions::default());
            let code = timeout(PATIENCE, hosting.online()).await.unwrap().unwrap().to_string();
            (listener, hosting, code)
        });
        let host = *hosting.host_id().unwrap().as_bytes();
        let join = || {
            let invitation = Invitation::new(lily(&at), &code, JoinOptions::default(), ROOT).unwrap();
            let mut hello = hello();
            hello.password = Some("moss".into());
            Link::open(Session {
                target: Target::Code(Arc::new(invitation)),
                hello,
                shelf: None,
            })
        };
        let link = join();
        let heard = rt.block_on(async { Stranger::accept(&listener).await.challenge(1, &host, true).await });
        assert_eq!(heard.password, None);
        let world = WorldKey::new(&[1; 32]).number();
        let real = watchword(&world, &[7; 32], &[8; 32]);
        let said = heard.watchword.expect("they show that they know it");
        assert!(Watchword::new("moss", &world).is(&watchword(&world, &[7; 32], &host), &said));
        assert!(
            !Watchword::new("moss", &world).is(&real, &said),
            "but only to this host"
        );
        drop(link);

        // Eve has been in world 1 and knows its number, but not its key.
        let link = join();
        let heard = rt.block_on(async {
            let mut eve = Stranger::accept(&listener).await;
            let elsewhere = WorldKey::new(&[1; 32]).sign(&deed(&world, &[8; 32]));
            eve.send(ServerMsg::Challenge {
                world,
                nonce: [7; 32],
                deed: elsewhere,
                lasting: true,
            })
            .await;
            eve.recv().await
        });
        assert_eq!(heard, None);
        assert!(ended(&link).contains("told it nothing about you"));
    }

    #[test]
    fn who_has_to_update() {
        let said = |host: &str| said(&Error::VersionMismatch { host: host.into() });
        assert!(said("9").contains("They have to update"));
        assert!(said("99").contains("Update it"));
        assert!(said("x").contains("Both of you"));
        assert!(said(lilypad::wire::NEWER).contains("Update it"));
        for e in [Error::ServerUnreachable, Error::ServerFull, Error::TooManyAttempts] {
            assert!(!said_while_trying(&e).to_lowercase().contains("again"));
        }
    }

    #[test]
    fn codes_are_found_in_messages() {
        for text in [
            "7K3M-QX9D",
            " 7k3m qx9d ",
            "7k3mqx9d\n",
            "Join me! The code is 7K3M-QX9D.",
            "Hearthmoor: \"7K3M\u{2013}QX9D\" (tonight, eight-ish)",
            "7K3M-QX9D, I said 7K3M-QX9D",
        ] {
            assert_eq!(find_code(text).as_deref(), Some("7K3M-QX9D"), "{text:?}");
        }
        for text in [
            "",
            "hello there",
            "7K3M",
            "Well-made and half-time",
            "Either 7K3M-QX9D or 7K3M-QX9E",
            "On 2026-12-23 at eight",
            "play.example.org:7777",
        ] {
            assert_eq!(find_code(text), None, "{text:?}");
        }
    }

    /// Without a goodbye it may have been the line, or a program that was killed and starts again.
    #[test]
    fn looks_for_a_host_who_vanished() {
        let rt = Runtime::new().unwrap();
        let at = rt.block_on(lily_server());
        let dir = tempfile::tempdir().unwrap();
        let host = lily(&at);
        let listener = rt.block_on(TcpListener::bind("127.0.0.1:0")).unwrap();
        let addr = listener.local_addr().unwrap();
        for lasting in [true, false] {
            let start = || {
                host.host(
                    addr,
                    HostOptions {
                        identity: Some(dir.path().join("lilypad.key")),
                        ..HostOptions::default()
                    },
                )
            };
            let hosting = start();
            let code = rt.block_on(async { timeout(PATIENCE, hosting.online()).await.unwrap().unwrap() });
            let key = *hosting.host_id().unwrap().as_bytes();
            let (link, _) = link(&at, &code.to_string());
            let enter = || {
                rt.block_on(async {
                    let mut server = timeout(PATIENCE, Stranger::accept(&listener)).await.expect("they come");
                    server.challenge(1, &key, lasting).await;
                    server.let_in().await;
                    server
                })
            };
            let server = std::thread::scope(|s| {
                let server = s.spawn(enter);
                play(&link);
                server.join().unwrap()
            });
            drop(hosting);
            drop(server);
            assert!(matches!(next(&link), Event::Reconnecting(_)));
            std::thread::sleep(Duration::from_secs(2));
            assert!(link.poll().is_none(), "patience");
            let hosting = start();
            let _server = enter();
            assert!(matches!(next(&link), Event::Msg(ServerMsg::Welcome { .. })));
            drop(hosting);
            if !lasting {
                // A friend who does not come back gets another code next time.
                let since = Instant::now();
                assert_eq!(ended(&link), said_when_missed());
                assert!(since.elapsed() < Duration::from_secs(12));
            }
        }
    }

    #[test]
    fn waits_for_a_server_that_said_it_will_be_back() {
        let rt = Runtime::new().unwrap();
        let at = rt.block_on(lily_server());
        let dir = tempfile::tempdir().unwrap();
        let host = lily(&at);
        let listener = rt.block_on(TcpListener::bind("127.0.0.1:0")).unwrap();
        let start = || {
            host.host(
                listener.local_addr().unwrap(),
                HostOptions {
                    identity: Some(dir.path().join("lilypad.key")),
                    ..HostOptions::default()
                },
            )
        };
        let hosting = start();
        let code = rt.block_on(async { timeout(PATIENCE, hosting.online()).await.unwrap().unwrap() });
        let host = *hosting.host_id().unwrap().as_bytes();
        let (link, _) = link(&at, &code.to_string());
        std::thread::scope(|s| {
            s.spawn(|| {
                rt.block_on(async {
                    let mut server = Stranger::accept(&listener).await;
                    server.challenge(1, &host, true).await;
                    server.let_in().await;
                    server
                        .send(ServerMsg::Goodbye {
                            reason: "Restarting".into(),
                            back_soon: true,
                        })
                        .await;
                    while server.recv().await.is_some() {}
                })
            });
            play(&link);
        });
        drop(hosting);
        assert!(matches!(next(&link), Event::Reconnecting(r) if r == "Restarting"));
        std::thread::sleep(Duration::from_secs(3));
        assert!(link.poll().is_none(), "patience");
        let _hosting = start();
        rt.block_on(async {
            let mut server = timeout(PATIENCE, Stranger::accept(&listener))
                .await
                .expect("they come back");
            server.challenge(1, &host, true).await;
            server.let_in().await;
            assert!(matches!(next(&link), Event::Msg(ServerMsg::Welcome { .. })));
        });
    }
}
