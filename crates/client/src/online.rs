//! Playing over the internet with a code, through Lilypad: hosting our own world, and finding the way to somebody else's.
//! Nothing here waits for the network, so the game may ask every frame. See "Online play" in docs/ARCHITECTURE.md.

use crate::{address::Address, files};
use hm_protocol::oath;
use hm_server::{
    Door,
    online::{Error, GuestDoor, HostOptions, HostStatus, Lilypad, Online, Route, lilypad, max_guests, wanted},
};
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
    let set = std::env::var("LILYPAD_SERVER").ok();
    let set = set.as_deref().or(option_env!("LILYPAD_SERVER")).unwrap_or_default();
    wanted(set).map(String::from)
}

/// Why online play cannot be used at all, or "".
pub fn trouble() -> String {
    match server_address().map(|a| a.parse::<lilypad::ServerAddr>()) {
        Some(Ok(_)) => String::new(),
        Some(Err(e)) => e.to_string(),
        None => "Online play is not set up in this build of the game. Everything else works as usual.".into(),
    }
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

    /// Our key in this world and what we sign with it. Each world has a key of its own, so that hosts cannot tell from them that
    /// we are the same player. A host can claim to be any world, which gets them nothing: see [`oath`]. `None` if we do not know
    /// who the host is, and then nothing may be signed.
    pub fn answer(&self, world: &[u8; 16], nonce: &[u8; 32], lasting: bool) -> Option<([u8; 32], Vec<u8>)> {
        let host = self.joining().host_id()?;
        self.lasting.store(lasting, Relaxed);
        let seed = files::seed_for(&self.root, world);
        let pair = Ed25519KeyPair::from_seed_unchecked(&seed).expect("any 32 bytes are a seed");
        let signature = pair.sign(&oath(world, nonce, host.as_bytes()));
        let key = pair.public_key().as_ref().try_into().expect("keys have 32 bytes");
        Some((key, signature.as_ref().to_vec()))
    }
}

/// Our own world, while it runs.
struct Hosted {
    door: GuestDoor,
    /// `None` once stopped. The door stays, for the next time.
    online: Option<Online>,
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
        let lily = Arc::new(lilypad(&address).map_err(|e| e.to_string())?);
        self.lily = Some((address, lily.clone()));
        Ok(lily)
    }

    pub fn join(&mut self, typed: &str, hide_ip: bool, root: [u8; 32]) -> Result<Invitation, String> {
        let options = JoinOptions { relay_only: hide_ip };
        let lily = self.lily()?;
        Invitation::new(lily, typed, options, root).map_err(|e| e.to_string())
    }

    /// Puts our world online, on a door of its own that nobody but Lilypad is told about.
    pub fn host(&mut self, door: &Door, hide_ip: bool) -> Result<(), String> {
        let lily = self.lily()?;
        if self.hosted.is_none() {
            let door = GuestDoor::open(door.clone(), lily, OPEN_GAME_PLAYERS, false);
            self.hosted = Some(Hosted {
                door: door.map_err(|e| format!("Could not open your world: {e:#}"))?,
                online: None,
                was: HostStatus::Starting,
            });
        }
        if let Some(h) = &mut self.hosted {
            // The old one first, or the new one would count as one host more.
            h.online = None;
            h.was = HostStatus::Starting;
            h.online = Some(h.door.host(HostOptions {
                max_guests: max_guests(OPEN_GAME_PLAYERS - 1),
                relay_only: hide_ip,
                identity: None,
            }));
        }
        Ok(())
    }

    pub fn online(&self) -> Option<&Online> {
        self.hosted.as_ref()?.online.as_ref()
    }

    /// Guests are cut off, and the game goes on.
    pub fn stop(&mut self) {
        if let Some(h) = &mut self.hosted {
            h.online = None;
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
    use hm_server::{ServerConfig, ServerHandle, SimConfig, spawn};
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

    async fn lily_server() -> Server {
        for _ in 0..20 {
            let config = lilypad_server::Config::new("127.0.0.1:0".parse().unwrap(), SecretKey::from_bytes(&[5; 32]));
            if let Ok(s) = Server::start(config).await {
                return s;
            }
        }
        panic!("no port is free");
    }

    fn lily(at: &Server) -> Arc<Lilypad> {
        Arc::new(lilypad(&at.address("127.0.0.1").to_string()).unwrap())
    }

    fn open(invitation: Arc<Invitation>) -> Link {
        Link::open(Session {
            target: Target::Code(invitation),
            hello: Hello {
                version: PROTOCOL_VERSION,
                token: [0; 32],
                name: "Bob".into(),
                culture: Culture::Aldermoor,
                password: None,
                signature: None,
            },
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
        let door = GuestDoor::open(server.door(), lily(&at), OPEN_GAME_PLAYERS, false).unwrap();
        let online = door.host(HostOptions::default());
        let code = rt.block_on(async { timeout(PATIENCE, online.online()).await.unwrap().unwrap() });

        let (guest, invitation) = link(&at, &code.to_string().to_lowercase());
        play(&guest);
        assert!(!invitation.is_lasting());
        assert!(matches!(invitation.status(), JoinStatus::Connected { .. }));
        online.kick(online.guests()[0].id);
        assert_eq!(ended(&guest), Error::Kicked.to_string());
        assert_eq!(invitation.status(), JoinStatus::Ended(Error::Kicked));
        // The code is still good, but whoever was thrown out does not knock again by themselves.
        std::thread::sleep(Duration::from_secs(3));
        assert!(online.guests().is_empty());

        // Everybody hears it when the world is closed.
        let (guest, _) = link(&at, &code.to_string());
        play(&guest);
        server.stop();
        assert!(ended(&guest).contains("clos"));

        // And if there was no time to say it, Lilypad knows.
        let server = world();
        let door = GuestDoor::open(server.door(), lily(&at), OPEN_GAME_PLAYERS, false).unwrap();
        let online = door.host(HostOptions::default());
        let code = rt.block_on(async { timeout(PATIENCE, online.online()).await.unwrap().unwrap() });
        let (guest, _) = link(&at, &code.to_string());
        play(&guest);
        drop(online);
        assert_eq!(ended(&guest), Error::HostGone.to_string());

        let (nobody, _) = link(&at, &code.to_string());
        assert_eq!(ended(&nobody), Error::CodeNotFound.to_string());
        let friend = lily(&at);
        rt.block_on(at.shut_down());
        let options = JoinOptions::default();
        let gone = Arc::new(Invitation::new(friend, &code.to_string(), options, ROOT).unwrap());
        let nobody = open(gone);
        assert_eq!(ended(&nobody), Error::ServerUnreachable.to_string());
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

        async fn challenge(&mut self, world: u8, lasting: bool) -> Hello {
            let (world, nonce) = ([world; 16], [7; 32]);
            self.send(ServerMsg::Challenge { world, nonce, lasting }).await;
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
        let visit = |world| {
            let (link, invitation) = link(&at, &code);
            let hello = rt.block_on(async { Stranger::accept(&listener).await.challenge(world, true).await });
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
        let (link, _) = link(&at, &code.to_string());
        std::thread::scope(|s| {
            s.spawn(|| {
                rt.block_on(async {
                    let mut server = Stranger::accept(&listener).await;
                    server.challenge(1, true).await;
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
            server.challenge(1, true).await;
            server.let_in().await;
            assert!(matches!(next(&link), Event::Msg(ServerMsg::Welcome { .. })));
        });
    }
}
