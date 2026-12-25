//! Puts a server online under a short code, with Lilypad, so that nobody has to forward a port. See docs/HOSTING.md.
//!
//! **Everybody who comes this way seems to come from this computer.** That is why they have a door of their own
//! ([`Door::open_for`]) and why Lilypad hears of no other.

use crate::{
    Door, Guests, ServerHandle, Visitor, locked,
    save::{Lock, TokenHash, is_locked, with_suffix},
};
use anyhow::{Context, Result};
use hm_words::say;
pub use lilypad::{Code, Error, HostOptions, HostStatus, Lilypad, PeerId, Route};
use lilypad::{Config, Hosting, Peer};
use std::{
    cmp::Reverse,
    collections::{HashMap, HashSet},
    fs,
    net::{IpAddr, Ipv4Addr, SocketAddr},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard, PoisonError, Weak},
    time::{Duration, Instant},
};

/// The word that turns online play off, for places that cannot set an empty variable.
const OFF: &str = "off";
/// After the whole name of the save.
const KEY: &str = ".lilypad.key";

/// How often to look for guests who only take up room.
const SWEEP: Duration = Duration::from_millis(500);
/// Time for a goodbye to arrive.
const FAREWELL: Duration = Duration::from_millis(500);
/// How long the host can remove somebody who has left, and how many of those are listed.
const REMOVABLE: Duration = Duration::from_secs(600);
const GONE: usize = 12;
/// At least so many places are kept free for the next ones to come, or a fifth of them, if need be by showing out who has been at the
/// door for longest.
const SPARE: usize = 4;

/// How many may come with the code when so many of them may play. The game counts the seats and refuses whoever is one too many.
/// Lilypad lets in many more, or a few who only stand in the door would keep everybody else out until [`keep_house`] finds them.
/// It also takes half a minute to notice that somebody's game has crashed, and they can return to their seat at once.
pub fn max_guests(seats: u32) -> usize {
    seats as usize * 2 + 48
}

/// The address of the Lilypad server out of a setting. `None` if it is empty or says "off".
pub fn wanted(setting: &str) -> Option<&str> {
    Some(setting.trim()).filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case(OFF))
}

/// The server that this program was built for. Released ones know it.
pub fn built_in() -> Option<&'static str> {
    option_env!("LILYPAD_SERVER").and_then(wanted)
}

/// Where a dedicated server goes for a code, if anywhere: only when its owner wants one, which they say with an address or with
/// `asked`. An empty setting is none, as a compose file may pass it on, and "off" always means no.
pub fn address<'a>(asked: bool, setting: Option<&'a str>, built_in: Option<&'a str>) -> Result<Option<&'a str>> {
    match setting.map(str::trim).filter(|s| !s.is_empty()) {
        Some(set) => Ok(wanted(set)),
        None if !asked => Ok(None),
        None => built_in.map(Some).context(
            "This server was built without the address of a Lilypad server, so it cannot offer a code to join with. Set --lilypad-server or LILYPAD_SERVER to an address of the form host:port/key, or leave out --join-code and HEARTHMOOR_JOIN_CODE.",
        ),
    }
}

/// The file with the key behind the code of a world. Each has its own, also when several are saved in one folder.
pub fn key_file(save: &Path) -> PathBuf {
    with_suffix(save, KEY)
}

/// Another file beside this one that has the same key and is in use.
fn twin(identity: &Path) -> Option<PathBuf> {
    let key = fs::read(identity).ok()?;
    let folder = identity.parent().filter(|d| !d.as_os_str().is_empty());
    let files = fs::read_dir(folder.unwrap_or(Path::new("."))).ok()?;
    let mut others = files
        .flatten()
        .map(|f| f.path())
        .filter(|p| p.file_name() != identity.file_name());
    others.find(|p| {
        let is_key = p.extension().is_some_and(|e| e == "key");
        is_key && fs::read(p).is_ok_and(|other| other == key) && is_locked(p)
    })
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
    book: Arc<Mutex<Book>>,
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
            book: Arc::default(),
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
        let keeper = keep_house(Arc::downgrade(&hosting), self.door.clone(), self.book.clone(), most);
        self.door.runtime.spawn(keeper);
        Online {
            hosting,
            door: self.door.clone(),
            book: self.book.clone(),
        }
    }

    /// Where Lilypad finds the game.
    pub fn addr(&self) -> SocketAddr {
        self.addr
    }
}

/// Shows out whoever takes up a place for nothing: those who have been removed, and those who never come on to the game. Lilypad only
/// knows that their program is alive.
///
/// When it gets crowded, that goes for others too. A Lilypad server lets one address join 30 times and then every other second, older
/// ones four times a second, so with the usual patience one program could hold most places. First those go who have been silent for
/// longest, though a slow line gets a few seconds, and then those who have been at the door for longest. They hear why and may come
/// back. Nobody goes who plays or whose seat waits for them, and whoever has asked to share a realm gets some time for an answer, once.
async fn keep_house(hosting: Weak<Hosting>, door: Door, book: Arc<Mutex<Book>>, most: usize) {
    let patience = door.shared.tuning.guest_patience;
    let (silence, dawdling, answer) = (patience / 8, patience / 5, patience / 2);
    let spare = SPARE.max(most / 5);
    // Who has been told to go, and when: because they were removed, or because there is no room.
    let (mut removed, mut told) = (HashMap::new(), HashMap::new());
    // Since when they have been silent, since when they have not played, and when they first asked to share a realm.
    let mut idle: HashMap<PeerId, (Instant, Instant, Option<Instant>)> = HashMap::new();
    loop {
        tokio::time::sleep(SWEEP.min(patience / 2)).await;
        let Some(hosting) = hosting.upgrade() else { return };
        let (peers, visitors) = (hosting.peers(), door.guests());
        let unwelcome = door.unwelcome(&peers.iter().map(Peer::stand_in_ip).collect::<Vec<_>>());
        let now = Instant::now();
        let mut book = locked(&book);
        book.note(&peers, &visitors);
        idle.retain(|id, _| peers.iter().any(|p| p.id == *id));
        for past in [&mut removed, &mut told] {
            past.retain(|id, _| idle.contains_key(id));
        }
        let (mut waiting, mut leaving) = (Vec::new(), 0);
        for p in &peers {
            let (silent, outside, asked) = idle.entry(p.id).or_insert((now, now, None));
            let players: Vec<_> = visitors.iter().filter(|v| v.ip == p.stand_in_ip()).collect();
            let here = !players.is_empty() || door.is_connected(p.stand_in_ip());
            if here {
                *silent = now;
            }
            if players.iter().any(|v| v.realm.is_some()) {
                *outside = now;
                told.remove(&p.id);
            }
            if players.iter().any(|v| v.asking) {
                asked.get_or_insert(now);
            }
            if book.removed.contains(&p.id) || unwelcome.contains(&p.stand_in_ip()) {
                removed.entry(p.id).or_insert(now);
            }
            let heard = |at: &Instant| now - *at > FAREWELL;
            if let Some(at) = removed.get(&p.id).or(told.get(&p.id)) {
                leaving += 1;
                if heard(at) {
                    hosting.kick(p.id);
                }
            } else if now - *silent > patience {
                hosting.kick(p.id);
                leaving += 1;
            } else if asked.is_some_and(|at| now - at < answer) {
                // Not now.
            } else if !here && now - *silent > silence || here && now - *outside > dawdling {
                waiting.push((here, if here { *outside } else { *silent }, p));
            }
        }
        waiting.sort_by_key(|(here, since, _)| (*here, *since));
        for (here, _, p) in waiting
            .into_iter()
            .take((peers.len() - leaving + spare).saturating_sub(most))
        {
            if here {
                door.show_out(p.stand_in_ip());
                told.insert(p.id, now);
            } else {
                hosting.kick(p.id);
            }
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
    /// They have left not long ago. What they have here waits for them, so they can still be removed.
    pub gone: bool,
}

impl Guest {
    pub fn names(&self) -> Vec<&str> {
        self.players.iter().map(|p| p.name.as_str()).collect()
    }
}

/// Why somebody could not be removed as they should.
#[derive(Clone, Debug, PartialEq)]
pub enum NotRemoved {
    /// Nobody was: there is no such guest, or no longer.
    Unknown,
    /// They were, but the code is still the one they know, so that they could come back as somebody new.
    SameCode(Error),
}

/// Who has come with the code, for as long as the host may want to remove them. Leaving does not get anybody out of that.
///
/// Somebody who joins again is another guest to Lilypad, with another number and stand-in address, and neither is ever used again.
#[derive(Default)]
struct Book {
    guests: HashMap<PeerId, Entry>,
    removed: HashSet<PeerId>,
    /// The players that these were.
    banished: HashSet<TokenHash>,
}

struct Entry {
    ip: IpAddr,
    /// Those who have ruled something, and whoever was here last.
    players: Vec<Visitor>,
    route: Route,
    ping: Duration,
    seen: Instant,
}

impl Book {
    fn note(&mut self, peers: &[Peer], visitors: &[Visitor]) {
        self.guests.retain(|_, e| e.seen.elapsed() < REMOVABLE);
        for p in peers.iter().filter(|p| !self.removed.contains(&p.id)) {
            let e = self.guests.entry(p.id).or_insert_with(|| Entry {
                ip: p.stand_in_ip(),
                players: Vec::new(),
                route: p.route,
                ping: p.ping,
                seen: Instant::now(),
            });
            (e.route, e.ping, e.seen) = (p.route, p.ping, Instant::now());
            let here: Vec<_> = visitors.iter().filter(|v| v.ip == e.ip).cloned().collect();
            if here.is_empty() {
                continue;
            }
            let before = std::mem::take(&mut e.players);
            let ruled = |who| before.iter().find(|b| b.who == who).and_then(|b| b.realm.clone());
            e.players = here
                .iter()
                .map(|v| Visitor {
                    realm: v.realm.clone().or_else(|| ruled(v.who)),
                    ..v.clone()
                })
                .collect();
            let others = before
                .into_iter()
                .filter(|b| b.realm.is_some() && here.iter().all(|v| v.who != b.who));
            e.players.extend(others);
        }
    }

    /// Everybody who is here, and then the last who have left. Of those only the ones who have not come back as another guest, for
    /// then that one is to be removed.
    fn list(&self, peers: &[Peer], visitors: &[Visitor]) -> Vec<Guest> {
        let guest = |id: &PeerId, e: &Entry, players: Vec<Visitor>, gone| Guest {
            id: *id,
            players,
            route: e.route,
            ping: e.ping,
            gone,
        };
        let (here, mut gone): (Vec<_>, Vec<_>) = self
            .guests
            .iter()
            .partition(|(id, _)| peers.iter().any(|p| p.id == **id));
        let mut listed: Vec<Guest> = here
            .into_iter()
            .map(|(id, e)| {
                let now: Vec<_> = visitors.iter().filter(|v| v.ip == e.ip).cloned().collect();
                guest(id, e, if now.is_empty() { e.players.clone() } else { now }, false)
            })
            .collect();
        listed.sort_by_cached_key(|g| g.id.to_string());
        let mut known: HashSet<TokenHash> = self.banished.clone();
        known.extend(listed.iter().flat_map(|g| &g.players).map(|p| p.who));
        // Those who have ruled first, or somebody could hide behind many others who only looked in.
        gone.sort_by_key(|(_, e)| (e.players.iter().all(|p| p.realm.is_none()), Reverse(e.seen)));
        let mut left = Vec::new();
        for (id, e) in gone {
            if left.len() < GONE && e.players.iter().any(|p| !known.contains(&p.who)) {
                known.extend(e.players.iter().map(|p| p.who));
                left.push(guest(id, e, e.players.clone(), true));
            }
        }
        left.sort_by_cached_key(|g| g.id.to_string());
        listed.extend(left);
        listed
    }

    /// Returns where they came from. Whoever is still here is shown out by [`keep_house`].
    fn remove(&mut self, id: PeerId) -> Option<IpAddr> {
        let e = self.guests.remove(&id)?;
        self.removed.insert(id);
        self.banished.extend(e.players.iter().map(|p| p.who));
        Some(e.ip)
    }
}

/// A server that is online. Dropping it takes it offline, and cuts off everybody who came with the code. Stop the server first
/// if it is to say goodbye to them.
pub struct Online {
    hosting: Arc<Hosting>,
    door: Door,
    book: Arc<Mutex<Book>>,
}

impl Online {
    pub fn status(&self) -> HostStatus {
        self.hosting.status()
    }

    pub fn code(&self) -> Option<Code> {
        self.hosting.code()
    }

    /// Everybody who is here, and then those who have left not long ago, both in an order that does not change.
    pub fn guests(&self) -> Vec<Guest> {
        let (peers, visitors) = (self.hosting.peers(), self.door.guests());
        let mut book = locked(&self.book);
        // Whoever is listed can be removed, even if they go before anybody has looked again.
        book.note(&peers, &visitors);
        // Somebody may be removed before we have heard which player they are. The game knows by the time that they hear of it.
        book.banished.extend(self.door.banished());
        book.list(&peers, &visitors)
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

    /// Removes a guest for good, also if they have just left: they lose their seat and whatever others have shared with them, and none
    /// of the players they have been here gets in again while this server runs. An error says what is not as it should be.
    pub fn ban(&self, id: PeerId) -> Result<(), NotRemoved> {
        let from = locked(&self.book).remove(id).ok_or(NotRemoved::Unknown)?;
        // In this order. The other way round they could slip back in between.
        let changed = self.hosting.new_code();
        self.door.banish(from);
        changed.map_err(NotRemoved::SameCode)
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

/// What is wrong, for the owner of a dedicated server.
pub(crate) fn why(e: &Error) -> String {
    match e {
        Error::ServerCannotHide => format!("{e} It works without --hide-addresses (HEARTHMOOR_HIDE_ADDRESSES)."),
        e => e.to_string(),
    }
}

/// A dedicated server that friends can join with a code. The code stays the same until its owner wants another one.
pub struct Dedicated {
    lily: Arc<Lilypad>,
    door: GuestDoor,
    identity: PathBuf,
    /// Nobody who comes with the code learns anybody's address, nor do we learn theirs.
    relay_only: bool,
    /// Two servers with one key would have one code, and friends would end up in either.
    _lock: Option<Lock>,
    now: Mutex<Option<Arc<Online>>>,
}

impl Dedicated {
    pub fn start(
        server: &ServerHandle,
        address: &str,
        identity: PathBuf,
        max_players: u32,
        seats: u32,
        relay_only: bool,
    ) -> Result<Arc<Self>> {
        let lily = Arc::new(lilypad(address)?);
        if let Some(dir) = identity.parent().filter(|d| !d.as_os_str().is_empty()) {
            fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        }
        let lock = match Lock::new(&identity) {
            Ok(lock) => Some(lock),
            // As with a secret that a container is given. Then it is for their owner to see that no other server has it.
            Err(e) if e.is::<std::io::Error>() && fs::File::open(&identity).is_ok() => {
                tracing::warn!(
                    "cannot see whether another server uses {} as well: {e:#}",
                    identity.display()
                );
                None
            }
            Err(e) => {
                return Err(e.context(
                    "every server needs a key of its own, or friends would end up in either; set LILYPAD_IDENTITY to another file",
                ));
            }
        };
        if let Some(other) = twin(&identity) {
            anyhow::bail!(
                "{} and {} hold the same key, and another server is using the second one, so friends would end up in either; if you have copied a world, delete the key of the copy, and it gets a code of its own",
                identity.display(),
                other.display()
            );
        }
        let door = GuestDoor::open(server.door(), lily.clone(), max_players, seats, true)?;
        let online = door.host(relay_only, Some(identity.clone()));
        Ok(Arc::new(Self {
            lily,
            door,
            identity,
            relay_only,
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
        let online = Arc::new(self.door.host(self.relay_only, Some(self.identity.clone())));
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
                        tracing::warn!("nobody new can join with the code right now, trying again: {}", why(e))
                    }
                    (HostStatus::Failed(e), _) => tracing::error!("nobody can join with a code: {}", why(e)),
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
    fn a_code_is_only_for_those_who_ask() {
        let known = Some("known:1/key");
        let at = |asked, setting| address(asked, setting, known).unwrap();
        assert_eq!(at(false, None), None);
        assert_eq!(at(false, Some("")), None);
        assert_eq!(at(true, None), known);
        assert_eq!(at(true, Some(" ")), known);
        for asked in [false, true] {
            assert_eq!(at(asked, Some("other:1/key")), Some("other:1/key"));
            assert_eq!(at(asked, Some("Off")), None);
        }
        assert_eq!(address(true, Some("off"), None).unwrap(), None);
        assert!(
            address(true, None, None)
                .unwrap_err()
                .to_string()
                .contains("LILYPAD_SERVER")
        );
    }

    #[test]
    fn every_world_has_a_key_of_its_own() {
        let of = |save: &str| key_file(Path::new(save));
        assert_eq!(
            of("saves/World 1.2.hearth"),
            Path::new("saves/World 1.2.hearth.lilypad.key")
        );
        assert_ne!(of("World 1.2"), of("World 1.3"));
    }

    #[test]
    fn online_play_can_be_turned_off() {
        for off in ["", "  ", "off", " OFF\n"] {
            assert_eq!(wanted(off), None, "{off:?}");
        }
        assert_eq!(wanted(" lily.example.net:5459/abc "), Some("lily.example.net:5459/abc"));
        assert_eq!(lilypad("not an address").err(), Some(Error::BadServerAddress));
    }
}
