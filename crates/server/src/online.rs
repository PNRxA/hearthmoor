//! Puts a server online under a short code, with Lilypad, so that nobody has to forward a port. See docs/HOSTING.md.
//!
//! **Everybody who comes this way seems to come from this computer.** That is why they have a door of their own
//! ([`Door::open_for`]) and why Lilypad hears of no other.

use crate::{Door, Guests};
use anyhow::Result;
pub use lilypad::{Code, Error, HostOptions, HostStatus, Lilypad, PeerId, Route};
use lilypad::{Config, Hosting};
use std::{
    net::{Ipv4Addr, SocketAddr},
    sync::{Arc, Mutex, MutexGuard, PoisonError, Weak},
    time::Duration,
};

/// The word that turns online play off, for places that cannot set an empty variable.
const OFF: &str = "off";

/// How many may come with the code when so many seats are free. The game counts the seats and refuses whoever is one too many.
/// Lilypad lets in a few more, because it takes half a minute to notice that somebody's game has crashed: they can return to their
/// seat at once.
pub fn max_guests(free_seats: u32) -> usize {
    free_seats as usize + 2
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
    /// What is hosted at the moment. Not kept alive by the door, which stays when hosting ends.
    now: Arc<Mutex<Weak<Hosting>>>,
}

fn lock(now: &Mutex<Weak<Hosting>>) -> MutexGuard<'_, Weak<Hosting>> {
    now.lock().unwrap_or_else(PoisonError::into_inner)
}

impl GuestDoor {
    /// `lasting` says that the code will be the same every time, which it is with an identity file.
    pub fn open(door: Door, lily: Arc<Lilypad>, max_players: u32, lasting: bool) -> Result<Self> {
        let now: Arc<Mutex<Weak<Hosting>>> = Arc::default();
        let (peers, hosting) = (lily.peers(), now.clone());
        let guests = Guests {
            who: Arc::new(move |from| peers.guest_ip(from)),
            // Another one every time we go online without an identity file, but the same after a new code.
            host: Arc::new(move || Some(*lock(&hosting).upgrade()?.host_id()?.as_bytes())),
            lasting,
        };
        let addr = door.open_for((Ipv4Addr::LOCALHOST, 0).into(), max_players, guests)?;
        Ok(Self { door, lily, addr, now })
    }

    /// Goes online. Returns at once; ask [`Online::status`] how it is going.
    pub fn host(&self, options: HostOptions) -> Online {
        let hosting = Arc::new(self.lily.host(self.addr, options));
        *lock(&self.now) = Arc::downgrade(&hosting);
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

/// Somebody who came with the code.
#[derive(Clone, Debug, PartialEq)]
pub struct Guest {
    pub id: PeerId,
    /// More than one if several games run on their computer, and none until they have said hello.
    pub names: Vec<String>,
    pub route: Route,
    pub ping: Duration,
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
        let names = self.door.guests();
        let mut guests: Vec<_> = self
            .hosting
            .peers()
            .into_iter()
            .map(|p| Guest {
                id: p.id,
                names: names
                    .iter()
                    .filter(|n| n.0 == p.stand_in_ip())
                    .map(|n| n.1.clone())
                    .collect(),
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

    /// Removes a guest for good, unless this returns an error: then they are gone too, but the code is still the one they know.
    pub fn ban(&self, id: PeerId) -> Result<(), Error> {
        // In this order. The other way round they could slip back in between.
        let changed = self.hosting.new_code();
        self.hosting.kick(id);
        changed
    }

    /// Waits until friends can join.
    pub async fn online(&self) -> Result<Code, Error> {
        self.hosting.online().await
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
