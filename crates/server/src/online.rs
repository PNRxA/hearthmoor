//! Puts a server online under a short code, with Lilypad, so that nobody has to forward a port. See docs/HOSTING.md.
//!
//! **Everybody who comes this way seems to come from this computer.** That is why they have a door of their own
//! ([`Door::open_for`]) and why Lilypad hears of no other.

use crate::{
    Door, Guests, ServerHandle, Visitor,
    save::{Lock, with_suffix},
};
use anyhow::{Context, Result};
use hm_words::say;
pub use lilypad::{Code, Error, HostOptions, HostStatus, Lilypad, PeerId, Route};
use lilypad::{Config, Hosting};
use std::{
    collections::HashMap,
    fs,
    net::{Ipv4Addr, SocketAddr},
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard, PoisonError, Weak},
    time::{Duration, Instant},
};

/// The word that turns online play off, for places that cannot set an empty variable.
const OFF: &str = "off";

/// How often to look for guests who only take up room.
const SWEEP: Duration = Duration::from_millis(500);
/// Time for a goodbye to arrive.
const FAREWELL: Duration = Duration::from_millis(500);
/// So many places are kept free for the next ones to come, if need be by showing out who has been at the door for longest.
const SPARE: usize = 4;

/// How many may come with the code when so many of them may play. The game counts the seats and refuses whoever is one too many.
/// Lilypad lets in many more, or a few who only stand in the door would keep everybody else out until [`keep_house`] finds them.
/// It also takes half a minute to notice that somebody's game has crashed, and they can return to their seat at once.
pub fn max_guests(seats: u32) -> usize {
    seats as usize * 2 + 16
}

/// The address of the Lilypad server out of a setting. `None` if it is empty or says "off".
pub fn wanted(setting: &str) -> Option<&str> {
    Some(setting.trim()).filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case(OFF))
}

/// Starts Lilypad's threads. Asks nobody anything yet. From then on our library stays in memory until the program ends, so this must
/// never happen in the editor itself, which could not reload it any more. The game has no `@tool` scripts, so it does not.
pub fn lilypad(server: &str) -> Result<Lilypad, Error> {
    Lilypad::new(Config {
        server: server.parse()?,
        // Never to be changed, or old and new games would not even find out that they differ.
        game: "hearthmoor".into(),
        version: hm_protocol::PROTOCOL_VERSION.to_string(),
    })
}

/// A listener for guests. It can go online, offline and online again, and is of no use to anybody in between.
pub struct GuestDoor {
    door: Door,
    lily: Arc<Lilypad>,
    addr: SocketAddr,
    seats: u32,
    /// What is hosted at the moment. Not kept alive by the door, which stays when hosting ends.
    now: Arc<Mutex<Weak<Hosting>>>,
}

fn lock(now: &Mutex<Weak<Hosting>>) -> MutexGuard<'_, Weak<Hosting>> {
    now.lock().unwrap_or_else(PoisonError::into_inner)
}

impl GuestDoor {
    /// Of `max_players` in all, `seats` may come with a code. `lasting` says that the code will be the same every time, which it is
    /// with an identity file.
    pub fn open(door: Door, lily: Arc<Lilypad>, max_players: u32, seats: u32, lasting: bool) -> Result<Self> {
        let now: Arc<Mutex<Weak<Hosting>>> = Arc::default();
        let (peers, hosting) = (lily.peers(), now.clone());
        let guests = Guests {
            who: Arc::new(move |from| peers.guest_ip(from)),
            // Another one every time we go online without an identity file, but the same after a new code.
            host: Arc::new(move || Some(*lock(&hosting).upgrade()?.host_id()?.as_bytes())),
            lasting,
            seats,
        };
        let addr = door.open_for((Ipv4Addr::LOCALHOST, 0).into(), max_players, guests)?;
        Ok(Self {
            door,
            lily,
            addr,
            seats,
            now,
        })
    }

    /// Goes online with room for as many as there should be. Returns at once; ask [`Online::status`] how it is going.
    pub fn host(&self, relay_only: bool, identity: Option<PathBuf>) -> Online {
        self.host_with(HostOptions {
            max_guests: max_guests(self.seats),
            relay_only,
            identity,
        })
    }

    pub fn host_with(&self, options: HostOptions) -> Online {
        let most = options.max_guests;
        let hosting = Arc::new(self.lily.host(self.addr, options));
        *lock(&self.now) = Arc::downgrade(&hosting);
        let keeper = keep_house(Arc::downgrade(&hosting), self.door.clone(), most);
        self.door.runtime.spawn(keeper);
        Online {
            hosting,
            door: self.door.clone(),
        }
    }

    /// Where Lilypad finds the game.
    pub fn addr(&self) -> SocketAddr {
        self.addr
    }
}

/// Shows out whoever takes up a place for nothing: those who have been banished, those who never come on to the game, and when it
/// gets crowded those who have been at the door for longest without entering. Lilypad only knows that their program is alive.
async fn keep_house(hosting: Weak<Hosting>, door: Door, most: usize) {
    let patience = door.shared.tuning.guest_patience;
    // Since when they have been silent, and since when they have not played.
    let mut idle: HashMap<PeerId, (Instant, Instant)> = HashMap::new();
    loop {
        tokio::time::sleep(SWEEP.min(patience / 2)).await;
        let Some(hosting) = hosting.upgrade() else { return };
        let (peers, visitors, unwelcome) = (hosting.peers(), door.guests(), door.unwelcome());
        let now = Instant::now();
        idle.retain(|id, _| peers.iter().any(|p| p.id == *id));
        let mut waiting = Vec::new();
        for p in &peers {
            let (silent, outside) = idle.entry(p.id).or_insert((now, now));
            let mut players = visitors.iter().filter(|v| v.ip == p.stand_in_ip()).peekable();
            if players.peek().is_some() {
                *silent = now;
            }
            if players.any(|v| v.realm.is_some()) {
                *outside = now;
            }
            if unwelcome.contains(&p.stand_in_ip()) || now - *silent > patience {
                hosting.kick(p.id);
            } else if now - *outside > patience {
                waiting.push((*outside, p.id));
            }
        }
        waiting.sort_by_key(|(since, _)| *since);
        for (_, id) in waiting.into_iter().take((peers.len() + SPARE).saturating_sub(most)) {
            hosting.kick(id);
        }
    }
}

/// Somebody who came with the code.
#[derive(Clone, Debug, PartialEq)]
pub struct Guest {
    pub id: PeerId,
    /// More than one if several games run on their computer, and none until they have said hello.
    pub players: Vec<Visitor>,
    pub route: Route,
    pub ping: Duration,
}

impl Guest {
    pub fn names(&self) -> Vec<&str> {
        self.players.iter().map(|p| p.name.as_str()).collect()
    }
}

/// A server that is online. Dropping it takes it offline, and cuts off everybody who came with the code. Stop the server first
/// if it is to say goodbye to them.
pub struct Online {
    hosting: Arc<Hosting>,
    door: Door,
}

impl Online {
    pub fn status(&self) -> HostStatus {
        self.hosting.status()
    }

    pub fn code(&self) -> Option<Code> {
        self.hosting.code()
    }

    /// Everybody who is here, in an order that does not change.
    pub fn guests(&self) -> Vec<Guest> {
        let visitors = self.door.guests();
        let mut guests: Vec<_> = self
            .hosting
            .peers()
            .into_iter()
            .map(|p| Guest {
                id: p.id,
                players: visitors.iter().filter(|v| v.ip == p.stand_in_ip()).cloned().collect(),
                route: p.route,
                ping: p.ping,
            })
            .collect();
        guests.sort_by_cached_key(|g| g.id.to_string());
        guests
    }

    pub fn is_open(&self) -> bool {
        self.hosting.is_open()
    }

    /// Whether anybody new may come in. Those who are here stay.
    pub fn set_open(&self, open: bool) {
        self.hosting.set_open(open);
    }

    /// Ends the connection of a guest, who can come back with the same code.
    pub fn kick(&self, id: PeerId) -> bool {
        self.hosting.kick(id)
    }

    /// Removes a guest for good: they lose their seat and whatever others have shared with them, and none of the players they have
    /// been here gets in again while this server runs. An error means that the code is still the one they know, so that they could
    /// come back as somebody new.
    pub fn ban(&self, id: PeerId) -> Result<(), Error> {
        // In this order. The other way round they could slip back in between.
        let changed = self.hosting.new_code();
        if let Some(p) = self.hosting.peers().into_iter().find(|p| p.id == id) {
            self.door.banish(p.stand_in_ip());
        }
        self.hosting.kick(id);
        changed
    }

    /// Takes the server offline, but not before those who came with the code have heard why. Whoever wants it online again need not
    /// wait for that.
    pub fn close(self: Arc<Self>, reason: &str) {
        self.set_open(false);
        self.door.dismiss_guests(reason);
        let runtime = self.door.runtime.clone();
        runtime.spawn(async move {
            tokio::time::sleep(FAREWELL).await;
            drop(self);
        });
    }

    /// Waits until friends can join.
    pub async fn online(&self) -> Result<Code, Error> {
        self.hosting.online().await
    }
}

/// A dedicated server that friends can join with a code. The code stays the same until its owner wants another one.
pub struct Dedicated {
    lily: Arc<Lilypad>,
    door: GuestDoor,
    identity: PathBuf,
    /// Two servers with one key would have one code, and friends would end up in either.
    _lock: Lock,
    now: Mutex<Option<Arc<Online>>>,
}

impl Dedicated {
    pub fn start(
        server: &ServerHandle,
        address: &str,
        identity: PathBuf,
        max_players: u32,
        seats: u32,
    ) -> Result<Arc<Self>> {
        let lily = Arc::new(lilypad(address)?);
        if let Some(dir) = identity.parent().filter(|d| !d.as_os_str().is_empty()) {
            fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        }
        let lock = Lock::new(&identity).context(
            "every server needs a key of its own, or friends would end up in either; set LILYPAD_IDENTITY to another file",
        )?;
        let door = GuestDoor::open(server.door(), lily.clone(), max_players, seats, true)?;
        let online = door.host(false, Some(identity.clone()));
        Ok(Arc::new(Self {
            lily,
            door,
            identity,
            _lock: lock,
            now: Mutex::new(Some(Arc::new(online))),
        }))
    }

    fn now(&self) -> MutexGuard<'_, Option<Arc<Online>>> {
        self.now.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn online(&self) -> Option<Arc<Online>> {
        self.now().clone()
    }

    /// Goes online under another code. Everybody who came with the old one is cut off, and it leads nowhere from now on. The key
    /// behind it is kept beside the new one, for those who change their mind.
    pub fn new_code(&self) -> Result<Arc<Online>> {
        let mut now = self.now();
        let old = with_suffix(&self.identity, ".old");
        fs::rename(&self.identity, &old)
            .with_context(|| format!("the code stays, because {} cannot be moved", self.identity.display()))?;
        if let Some(online) = now.take() {
            online.close(&say!("This server has another code now. Ask its owner for it."));
        }
        let online = Arc::new(self.door.host(false, Some(self.identity.clone())));
        *now = Some(online.clone());
        Ok(online)
    }

    /// Says in the log what the code is, and when it does not work.
    pub async fn report(self: Arc<Self>) {
        let mut last = (HostStatus::Starting, None);
        while let Some(online) = self.online() {
            let news = (online.status(), online.code());
            if news != last {
                match &news {
                    (HostStatus::Online, Some(code)) => tracing::info!("friends can join with the code {code}"),
                    (HostStatus::Retrying(e), _) => {
                        tracing::warn!("nobody new can join with the code right now, trying again: {e}")
                    }
                    (HostStatus::Failed(e), _) => tracing::error!("nobody can join with a code: {e}"),
                    _ => {}
                }
                last = news;
            }
            drop(online);
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    }

    /// For the end of the program, once the server has said goodbye.
    pub fn stop(&self) {
        *self.now() = None;
        self.lily.shut_down(Duration::from_secs(2));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn online_play_can_be_turned_off() {
        for off in ["", "  ", "off", " OFF\n"] {
            assert_eq!(wanted(off), None, "{off:?}");
        }
        assert_eq!(wanted(" lily.example.net:5459/abc "), Some("lily.example.net:5459/abc"));
        assert_eq!(lilypad("not an address").err(), Some(Error::BadServerAddress));
    }
}
