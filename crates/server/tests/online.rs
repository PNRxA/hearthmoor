//! Playing with a code: a real Lilypad server, a real host and real guests, all on this computer.

mod common;

use common::*;
use hm_protocol::*;
use hm_server::{
    online::{Code, Error, GuestDoor, HostOptions, HostStatus, Lilypad, Online, lilypad},
    *,
};
use iroh_base::SecretKey;
use lilypad::{Config, JoinOptions, JoinStatus, Joining, Route};
use lilypad_server::Server;
use std::{
    net::{Ipv4Addr, SocketAddr},
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::time::{sleep, timeout};

const LOCAL: Ipv4Addr = Ipv4Addr::LOCALHOST;
const PATIENCE: Duration = Duration::from_secs(30);

fn lily_config(port: u16) -> lilypad_server::Config {
    lilypad_server::Config::new((LOCAL, port).into(), SecretKey::from_bytes(&[5; 32]))
}

/// On a port that is free for both TCP and UDP.
async fn lily_server() -> Server {
    for _ in 0..20 {
        if let Ok(s) = Server::start(lily_config(0)).await {
            return s;
        }
    }
    panic!("no port is free");
}

/// The same server once more. The system may take a moment to give the port back.
async fn lily_server_again(port: u16) -> Server {
    let start = Instant::now();
    loop {
        match Server::start(lily_config(port)).await {
            Ok(s) => return s,
            Err(e) => assert!(start.elapsed() < PATIENCE, "{e:#}"),
        }
        sleep(Duration::from_millis(50)).await;
    }
}

fn lily(server: &Server) -> Arc<Lilypad> {
    Arc::new(lilypad(&server.address("127.0.0.1").to_string()).unwrap())
}

fn solo() -> ServerConfig {
    ServerConfig {
        solo: true,
        max_players: 1,
        ..config()
    }
}

/// A world of Ana's that is online.
struct Hosted {
    server: ServerHandle,
    door: GuestDoor,
    online: Online,
}

impl Hosted {
    async fn new(at: &Server, config: ServerConfig, tuning: Tuning, max_guests: usize) -> (Self, Code) {
        let server = spawn_with(config, tuning).unwrap();
        let door = GuestDoor::open(server.door(), lily(at), 16, false).unwrap();
        let online = door.host(HostOptions {
            max_guests,
            ..HostOptions::default()
        });
        let code = timeout(PATIENCE, online.online()).await.expect("in time").unwrap();
        let hosted = Self { server, door, online };
        (hosted, code)
    }
}

/// Another computer, and the address on it that leads to the host.
struct Friend {
    _lily: Arc<Lilypad>,
    joining: Joining,
    addr: SocketAddr,
}

async fn try_to_join(at: &Server, code: impl ToString) -> Result<Friend, Error> {
    let lily = lily(at);
    let joining = lily.join(&code.to_string(), JoinOptions::default())?;
    let addr = timeout(PATIENCE, joining.connected()).await.expect("in time")?;
    Ok(Friend {
        _lily: lily,
        joining,
        addr,
    })
}

async fn friend(at: &Server, code: impl ToString) -> Friend {
    try_to_join(at, code).await.expect("joined")
}

async fn until(what: &str, mut done: impl FnMut() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < PATIENCE, "still waiting for: {what}");
        sleep(Duration::from_millis(20)).await;
    }
}

/// Watches somebody who has been left alone in a solo world. True if at any moment they had something that only the player at
/// this computer may have.
async fn takes_over(guest: &mut Client) -> bool {
    let mut host = guest.host;
    let end = Instant::now() + Duration::from_secs(4);
    while Instant::now() < end {
        guest.send(ClientMsg::SetSpeed(0)).await;
        guest.watch(Duration::from_millis(250)).await;
        host |= guest.players.iter().any(|p| p.host) || guest.world.speed != 1;
    }
    assert_eq!(guest.players.len(), 1, "they are alone");
    host
}

#[tokio::test(flavor = "multi_thread")]
async fn a_guest_never_becomes_host() {
    let at = lily_server().await;
    let (world, code) = Hosted::new(&at, solo(), quick(), 7).await;
    let mut ana = Client::play(world.server.addr, 1, "Ana", JoinMode::Auto).await;
    assert!(ana.host);
    let home = friend(&at, code).await;
    let mut bob = home.enter(2, "Bob").await;
    bob.join(JoinMode::Auto).await;
    ana.until(|c, _| c.players.len() == 2).await;
    assert!(ana.players.iter().all(|p| p.host == (p.name == "Ana")));

    // This is the moment that matters: while the host is there, nobody else could be host anyway.
    drop(ana);
    bob.until(|c, _| c.players.len() == 1).await;
    assert!(!takes_over(&mut bob).await);

    // The same for somebody on this computer who has found the port that only Lilypad should know.
    drop(bob);
    let mut eve = Client::guest(world.door.addr(), 3, "Eve", &home.host()).await;
    eve.join(JoinMode::Auto).await;
    eve.until(|c, _| c.players.len() == 1).await;
    assert!(!takes_over(&mut eve).await);

    let ana = Client::play(world.server.addr, 1, "Ana", JoinMode::Auto).await;
    assert!(ana.host && ana.resumed, "and the host still is");
}

/// Shows that the test above looks at the right thing: with the player's own door in place of the guests', it would fail.
#[tokio::test(flavor = "multi_thread")]
async fn through_the_wrong_door_a_guest_would_become_host() {
    let at = lily_server().await;
    let server = spawn_with(
        ServerConfig {
            max_players: 4,
            ..solo()
        },
        quick(),
    )
    .unwrap();
    let hosting = lily(&at).host(server.addr, HostOptions::default());
    let code = timeout(PATIENCE, hosting.online()).await.unwrap().unwrap();
    let ana = Client::play(server.addr, 1, "Ana", JoinMode::Auto).await;
    let home = friend(&at, code).await;
    let mut bob = Client::play(home.addr, 2, "Bob", JoinMode::Auto).await;
    assert!(!bob.host, "not at first, which is why this is easy to miss");
    drop(ana);
    bob.until(|c, _| c.players.len() == 1).await;
    assert!(takes_over(&mut bob).await);
}

#[tokio::test(flavor = "multi_thread")]
async fn guests_have_to_prove_who_they_are() {
    let at = lily_server().await;
    let (world, code) = Hosted::new(&at, solo(), quick(), 7).await;
    let home = friend(&at, code).await;
    // Neither a secret, as others send, nor what was signed for no host or for another one.
    let mut eve = Client::connect(world.door.addr()).await;
    eve.send(ClientMsg::Hello(hello(3, "Eve"))).await;
    assert!(eve.refused().await.contains("who you are"));
    for host in [[0; 32], [3; 32]] {
        let mut eve = Client::connect(world.door.addr()).await;
        eve.sign_in(3, "Eve", &host).await;
        assert!(eve.refused().await.contains("who you are"));
    }

    // Bob's seat belongs to his key. The key is no secret, so sending it as one gets nobody anywhere.
    let mut bob = home.enter(2, "Bob").await;
    bob.join(JoinMode::Auto).await;
    use ring::signature::KeyPair;
    let key = ring::signature::Ed25519KeyPair::from_seed_unchecked(&token(2)).unwrap();
    let posing = Hello {
        token: key.public_key().as_ref().try_into().unwrap(),
        ..hello(2, "Bob")
    };
    let eve = Client::lobby(world.server.addr, posing.clone()).await;
    assert_eq!(eve.lobby.unwrap().yours, None);
    // Signatures belong to the guests' door alone.
    let mut eve = Client::connect(world.server.addr).await;
    let signature = Some(vec![0; 64]);
    eve.send(ClientMsg::Hello(Hello { signature, ..posing })).await;
    assert!(eve.refused().await.contains("signature"));
}

/// The attack itself, with nothing made up: Eve has joined Ana's world, and passes everything on that comes to a code of her own.
#[tokio::test(flavor = "multi_thread")]
async fn somebody_in_between_gets_nothing() {
    let at = lily_server().await;
    let (_world, code) = Hosted::new(&at, solo(), quick(), 7).await;
    let home = friend(&at, code).await;
    let mut bob = home.enter(2, "Bob").await;
    bob.join(JoinMode::Auto).await;
    let civ = bob.civ;
    drop(bob);

    let eve = lily(&at);
    let inside = eve.join(&code.to_string(), JoinOptions::default()).unwrap();
    let inside_at = timeout(PATIENCE, inside.connected()).await.unwrap().unwrap();
    let posing = eve.host(inside_at, HostOptions::default());
    let trap = timeout(PATIENCE, posing.online()).await.unwrap().unwrap();
    let lured = friend(&at, trap).await;
    assert_ne!(lured.host(), home.host());
    let mut bob = Client::connect(lured.addr).await;
    bob.sign_in(2, "Bob", &lured.host()).await;
    assert!(
        bob.refused().await.contains("who you are"),
        "neither the seat nor a new one"
    );

    let bob = home.enter(2, "Bob").await;
    assert_eq!(bob.lobby.unwrap().yours, Some(civ), "with Ana's own code it is theirs");
}

#[tokio::test(flavor = "multi_thread")]
async fn friends_find_their_realm_again_another_day() {
    let at = lily_server().await;
    let dir = tempfile::tempdir().unwrap();
    let config = || ServerConfig {
        save_path: Some(dir.path().join("world.hearth")),
        ..solo()
    };
    let (world, code) = Hosted::new(&at, config(), quick(), 7).await;
    let mut ana = Client::play(world.server.addr, 1, "Ana", JoinMode::Auto).await;
    let home = friend(&at, code).await;
    let mut bob = home.enter(2, "Bob").await;
    bob.join(JoinMode::Auto).await;

    // They keep their seat too when the host gets a new code while they play, and only the connection to the game is lost.
    until("Bob on the list", || {
        world.online.guests().iter().any(|g| g.names == ["Bob"])
    })
    .await;
    world.online.ban(friend(&at, code).await.id(&world)).unwrap();
    let new = timeout(PATIENCE, world.online.online()).await.unwrap().unwrap();
    assert_ne!(code, new);
    let civ = bob.civ;
    drop(bob);
    let mut bob = home.enter(2, "Bob").await;
    bob.join(JoinMode::Auto).await;
    assert!(bob.resumed && bob.civ == civ);

    // The world goes offline and online again while it is played. The host has another key then.
    let (before, Hosted { server, door, online }) = (home.host(), world);
    drop(online);
    assert_eq!(timeout(PATIENCE, home.joining.ended()).await.unwrap(), Error::HostGone);
    drop(bob);
    let online = door.host(HostOptions::default());
    let new = timeout(PATIENCE, online.online()).await.unwrap().unwrap();
    let home = friend(&at, new).await;
    assert_ne!(home.host(), before);
    let mut bob = home.enter(2, "Bob").await;
    bob.join(JoinMode::Auto).await;
    assert!(bob.resumed && bob.civ == civ);

    // The host closes the world: that is said, and heard before the way there is cut.
    ana.watch(Duration::from_millis(100)).await;
    tokio::task::spawn_blocking(move || server.stop()).await.unwrap();
    drop(online);
    let last = bob.until(|_, m| matches!(m, ServerMsg::Goodbye { .. })).await;
    assert!(matches!(last, ServerMsg::Goodbye { back_soon: false, .. }));
    assert_eq!(timeout(PATIENCE, home.joining.ended()).await.unwrap(), Error::HostGone);

    let (_world, newest) = Hosted::new(&at, config(), quick(), 7).await;
    assert_ne!(newest, new);
    assert_eq!(try_to_join(&at, new).await.err(), Some(Error::CodeNotFound));
    let home = friend(&at, newest).await;
    let bob = home.enter(2, "Bob").await;
    assert_eq!(bob.lobby.unwrap().yours, Some(civ));
    let cleo = home.enter(3, "Cleo").await;
    assert_eq!(cleo.lobby.unwrap().yours, None);
}

impl Friend {
    fn host(&self) -> [u8; 32] {
        *self.joining.host_id().expect("known once connected").as_bytes()
    }

    /// Into the lobby, as the player with this number.
    async fn enter(&self, n: u8, name: &str) -> Client {
        Client::guest(self.addr, n, name, &self.host()).await
    }

    /// What the host knows them by. Only when they are the last to have come.
    fn id(&self, world: &Hosted) -> online::PeerId {
        world
            .online
            .guests()
            .into_iter()
            .find(|g| g.names.is_empty())
            .expect("here")
            .id
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn limits_count_every_guest_apart() {
    let at = lily_server().await;
    let tuning = Tuning {
        connections_per_ip: 2,
        claims_per_ip: 1,
        co_rule_cooldown: Duration::from_secs(60),
        // For a server behind a proxy, which guests do not come through.
        trust_proxy: true,
        ..quick()
    };
    let (world, code) = Hosted::new(&at, config(), tuning, 7).await;
    let (home, other) = (friend(&at, code).await, friend(&at, code).await);
    let mut bob = home.enter(2, "Bob").await;
    bob.join(JoinMode::NewCiv).await;

    // Whatever address a guest claims to have, they are still the same guest.
    let mut second = Client::connect_as(home.addr, Some("127.0.0.1"))
        .await
        .expect("two are allowed");
    second.sign_in(3, "Bob's brother", &home.host()).await;
    second.until(|c, _| c.lobby.is_some()).await;
    second.send(ClientMsg::Join(JoinMode::NewCiv)).await;
    assert!(second.refused().await.contains("claimed several realms"));
    assert!(
        Client::connect_as(home.addr, Some("10.1.2.3")).await.is_none(),
        "three are not"
    );

    // Nobody else has to suffer for it.
    let mut cleo = other.enter(4, "Cleo").await;
    cleo.join(JoinMode::NewCiv).await;
    let mut dan = other.enter(5, "Dan").await;

    // One question per guest and minute.
    sleep(Duration::from_secs(2)).await;
    for asker in [&mut second, &mut dan] {
        asker.send(ClientMsg::Join(JoinMode::CoRule(bob.civ))).await;
        asker.until(|_, m| matches!(m, ServerMsg::CoRulePending { .. })).await;
    }
    drop(dan);
    sleep(Duration::from_millis(500)).await;
    let mut dan = other.enter(5, "Dan").await;
    dan.send(ClientMsg::Join(JoinMode::CoRule(bob.civ))).await;
    assert!(dan.refused().await.contains("asked only a moment ago"));

    until("the host to see who is there", || {
        let mut names: Vec<_> = world.online.guests().into_iter().map(|g| g.names).collect();
        names.sort();
        names
            == [
                vec!["Bob".to_string(), "Bob's brother".into()],
                vec!["Cleo".into(), "Dan".into()],
            ]
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn removing_a_guest() {
    let at = lily_server().await;
    let (world, code) = Hosted::new(&at, solo(), quick(), 7).await;
    let (bob, cleo) = (friend(&at, code).await, friend(&at, code).await);
    let mut playing = bob.enter(2, "Bob").await;
    let _cleo = cleo.enter(3, "Cleo").await;
    let id_of = |name: &str| {
        let guests = world.online.guests();
        guests.into_iter().find(|g| g.names == [name]).map(|g| g.id)
    };
    until("both", || id_of("Bob").is_some() && id_of("Cleo").is_some()).await;

    // Kicked only: they are told, and the code is still good.
    assert!(world.online.kick(id_of("Bob").unwrap()));
    assert_eq!(timeout(PATIENCE, bob.joining.ended()).await.unwrap(), Error::Kicked);
    timeout(PATIENCE, async { while playing.next().await.is_some() {} })
        .await
        .expect("cut off");
    let bob = friend(&at, code).await;
    let _playing = bob.enter(2, "Bob").await;

    // For good.
    until("Bob again", || id_of("Bob").is_some()).await;
    assert_eq!(world.online.ban(id_of("Bob").unwrap()), Ok(()));
    assert_eq!(timeout(PATIENCE, bob.joining.ended()).await.unwrap(), Error::Kicked);
    assert_eq!(try_to_join(&at, code).await.err(), Some(Error::CodeNotFound));
    let new = timeout(PATIENCE, world.online.online()).await.unwrap().unwrap();
    assert_ne!(new, code);
    assert!(
        matches!(cleo.joining.status(), JoinStatus::Connected { .. }),
        "nobody else is affected"
    );
    friend(&at, new).await;

    // Closed doors.
    world.online.set_open(false);
    assert_eq!(try_to_join(&at, new).await.err(), Some(Error::HostNotOpen));
    assert!(matches!(cleo.joining.status(), JoinStatus::Connected { .. }));
    world.online.set_open(true);
    friend(&at, new).await;
}

/// The game counts the seats, not Lilypad. So there is still a way in for somebody whose game has crashed.
#[tokio::test(flavor = "multi_thread")]
async fn a_full_game_refuses_one_guest_too_many() {
    let at = lily_server().await;
    let config = ServerConfig {
        max_players: 2,
        ..solo()
    };
    let server = spawn_with(config, quick()).unwrap();
    let door = GuestDoor::open(server.door(), lily(&at), 2, false).unwrap();
    let online = door.host(HostOptions {
        max_guests: online::max_guests(1),
        ..HostOptions::default()
    });
    let code = timeout(PATIENCE, online.online()).await.unwrap().unwrap();
    let _ana = Client::play(server.addr, 1, "Ana", JoinMode::Auto).await;
    let crashed = friend(&at, code).await;
    let mut bob = crashed.enter(2, "Bob").await;
    bob.join(JoinMode::Auto).await;

    let other = friend(&at, code).await;
    let mut cleo = other.enter(3, "Cleo").await;
    for mode in [JoinMode::Auto, JoinMode::NewCiv, JoinMode::CoRule(bob.civ)] {
        // One question a second.
        sleep(Duration::from_millis(1100)).await;
        cleo.send(ClientMsg::Join(mode)).await;
        assert_eq!(cleo.refused().await, "The server is full");
    }

    // Nobody has noticed yet that Bob's first connection is dead, and Cleo is still at the door.
    let back = friend(&at, code).await;
    assert_eq!(online.guests().len(), 3);
    let mut again = back.enter(2, "Bob").await;
    again.join(JoinMode::Auto).await;
    assert!(again.resumed && again.civ == bob.civ);
    assert_eq!(try_to_join(&at, code).await.err(), Some(Error::HostFull));
}

#[tokio::test(flavor = "multi_thread")]
async fn codes_that_lead_nowhere() {
    let at = lily_server().await;
    let (world, code) = Hosted::new(&at, solo(), quick(), 1).await;
    assert_eq!(try_to_join(&at, "nonsense!").await.err(), Some(Error::BadCode));
    let other = if code.to_string() == "7K3M-QX9D" {
        "7K3M-QX9E"
    } else {
        "7K3M-QX9D"
    };
    assert_eq!(try_to_join(&at, other).await.err(), Some(Error::CodeNotFound));

    let older = Lilypad::new(Config {
        server: at.address("127.0.0.1"),
        game: "hearthmoor".into(),
        version: "1".into(),
    });
    let joining = older
        .as_ref()
        .unwrap()
        .join(&code.to_string(), JoinOptions::default())
        .unwrap();
    let host = PROTOCOL_VERSION.to_string();
    assert_eq!(
        timeout(PATIENCE, joining.connected()).await.unwrap().err(),
        Some(Error::VersionMismatch { host })
    );

    let _bob = friend(&at, code).await;
    assert_eq!(try_to_join(&at, code).await.err(), Some(Error::HostFull));
    drop(world);
}

#[tokio::test(flavor = "multi_thread")]
async fn without_the_lilypad_server() {
    // Away when we begin.
    let at = lily_server().await;
    let port = at.address("127.0.0.1").port;
    let host = lily(&at);
    at.shut_down().await;
    let server = spawn_with(solo(), quick()).unwrap();
    let door = GuestDoor::open(server.door(), host.clone(), 16, false).unwrap();
    let online = door.host(HostOptions::default());
    until("a reason", || {
        online.status() == HostStatus::Retrying(Error::ServerUnreachable)
    })
    .await;
    let mut ana = Client::play(server.addr, 1, "Ana", JoinMode::Auto).await;

    let at = lily_server_again(port).await;
    let code = timeout(PATIENCE, online.online()).await.unwrap().unwrap();
    let home = friend(&at, code).await;
    let mut bob = home.enter(2, "Bob").await;
    bob.join(JoinMode::Auto).await;
    until("a direct route", || {
        matches!(
            home.joining.status(),
            JoinStatus::Connected {
                route: Route::Direct,
                ..
            }
        )
    })
    .await;

    // Away during the game: those who are connected directly do not notice.
    at.shut_down().await;
    until("the host to know", || {
        matches!(online.status(), HostStatus::Retrying(_))
    })
    .await;
    assert_eq!(online.code(), Some(code), "it is still good");
    let said = ClientMsg::Chat {
        channel: ChatChannel::World,
        text: "Still here".into(),
    };
    bob.send(said).await;
    ana.until(|_, m| matches!(m, ServerMsg::Chat { text, .. } if text == "Still here"))
        .await;

    let at = lily_server_again(port).await;
    until("the host to be back", || online.status() == HostStatus::Online).await;
    assert_eq!(online.code(), Some(code));
    friend(&at, code).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn mods_travel_to_guests() {
    let at = lily_server().await;
    let loadout = Library::new("nowhere")
        .loadout(&["ferry_tales".into()], None, None)
        .unwrap();
    let with_mods = ServerConfig {
        loadout: Arc::new(loadout),
        ..solo()
    };
    let (_world, code) = Hosted::new(&at, with_mods, quick(), 7).await;
    let home = friend(&at, code).await;
    let mut bob = home.enter(2, "Bob").await;
    let pack = bob.lobby.as_ref().unwrap().packs[0].clone();
    let mut got = Vec::new();
    for part in 0..(pack.size as usize).div_ceil(PACK_PART) {
        bob.send(ClientMsg::WantPack {
            pack: 0,
            part: part as u16,
        })
        .await;
        match bob.until(|_, m| matches!(m, ServerMsg::PackPart { .. })).await {
            ServerMsg::PackPart { bytes, .. } => got.extend(bytes),
            _ => unreachable!(),
        }
    }
    assert_eq!(got.len(), pack.size as usize);
}

/// Does not outlive a test that fails.
struct Running(std::process::Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// The program itself, as somebody with a server of their own runs it.
#[tokio::test(flavor = "multi_thread")]
async fn a_dedicated_server_keeps_its_code() {
    use std::{
        io::{BufRead, BufReader},
        process::{Command, Stdio},
    };
    let at = lily_server().await;
    let address = at.address("127.0.0.1").to_string();
    let dir = tempfile::tempdir().unwrap();
    let run = |lilypad: &str, port: u16| {
        let mut child = Command::new(env!("CARGO_BIN_EXE_hearthmoor-server"))
            .args([
                "--size",
                "128",
                "--ai-civs",
                "0",
                "--bind",
                &format!("127.0.0.1:{port}"),
                "--save",
            ])
            .arg(dir.path().join("world.hearth"))
            .env("LILYPAD_SERVER", lilypad)
            .env("NO_COLOR", "1")
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let lines = BufReader::new(child.stdout.take().unwrap()).lines();
        (Running(child), lines.map_while(Result::ok))
    };
    let free = || {
        std::net::TcpListener::bind((LOCAL, 0))
            .unwrap()
            .local_addr()
            .unwrap()
            .port()
    };
    let mut codes = Vec::new();
    for _ in 0..2 {
        let (child, mut log) = run(&address, free());
        let line = tokio::task::block_in_place(|| log.find(|l| l.contains("with the code"))).expect("a code");
        let code = line.rsplit(' ').next().unwrap().to_string();
        let home = friend(&at, &code).await;
        let mut bob = Client::connect(home.addr).await;
        let Some(ServerMsg::Challenge { lasting: true, .. }) = bob.next().await else {
            panic!("worth keeping");
        };
        codes.push(code);
        drop(child);
    }
    assert_eq!(codes[0], codes[1]);
    assert!(dir.path().join("lilypad.key").exists());

    // Whatever is wrong with Lilypad, the ordinary port is open.
    for lilypad in ["", "not an address", "127.0.0.1:1"] {
        let port = free();
        let (child, mut log) = run(lilypad, port);
        tokio::task::block_in_place(|| log.find(|l| l.contains("listening on"))).expect("starts");
        Client::lobby((LOCAL, port).into(), hello(1, "Ana")).await;
        drop(child);
    }
}
