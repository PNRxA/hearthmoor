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

/// Ports to try, for one that is free for both TCP and UDP. Windows hands them out in order and keeps whole blocks of either kind to
/// itself, so after the first they are spread.
fn ports() -> impl Iterator<Item = u16> {
    use std::hash::{BuildHasher, Hasher, RandomState};
    let spread = || 20_000 + (RandomState::new().build_hasher().finish() % 29_000) as u16;
    std::iter::once(0).chain(std::iter::repeat_with(spread)).take(40)
}

async fn lily_server() -> Server {
    lily_server_with(|_| {}).await
}

async fn lily_server_with(set: impl Fn(&mut lilypad_server::Limits)) -> Server {
    for port in ports() {
        let mut config = lily_config(port);
        set(&mut config.limits);
        if let Ok(s) = Server::start(config).await {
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
        let door = GuestDoor::open(server.door(), lily(at), 16, 15, false).unwrap();
        let online = door.host_with(HostOptions {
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
        world.online.guests().iter().any(|g| g.names() == ["Bob"])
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
    let online = door.host_with(HostOptions::default());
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
            .find(|g| g.names().is_empty())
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
        let mut names: Vec<_> = world
            .online
            .guests()
            .into_iter()
            .map(|g| g.names().join(" and "))
            .collect();
        names.sort();
        names == ["Bob and Bob's brother", "Cleo and Dan"]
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
        guests.into_iter().find(|g| g.names() == [name]).map(|g| g.id)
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
    let door = GuestDoor::open(server.door(), lily(&at), 2, 1, false).unwrap();
    let online = door.host_with(HostOptions {
        max_guests: 3,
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
        assert!(cleo.refused().await.contains("full"));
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
    let door = GuestDoor::open(server.door(), host.clone(), 16, 15, false).unwrap();
    let online = door.host_with(HostOptions::default());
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

/// Asks to be let in, and says whether they were.
async fn try_to_enter(c: &mut Client, mode: JoinMode) -> Result<CivId, String> {
    c.send(ClientMsg::Join(mode)).await;
    let mut refused = None;
    c.until(|c, m| {
        if let ServerMsg::Refused { reason } = m {
            refused = Some(reason.clone());
        }
        refused.is_some() || c.own.is_some()
    })
    .await;
    refused.map_or(Ok(c.civ), Err)
}

/// Whoever joins again is somebody new to Lilypad, and so to every limit that looks at one guest.
#[tokio::test(flavor = "multi_thread")]
async fn joining_again_does_not_get_around_the_limits() {
    let at = lily_server().await;
    let config = ServerConfig {
        max_players: 12,
        sim: SimConfig {
            width: 256,
            height: 256,
            ai_civs: 14,
            ..config().sim
        },
        ..config()
    };
    let tuning = Tuning {
        claims_per_ip: 5,
        connections_per_ip: 8,
        co_rule_cooldown: Duration::from_secs(60),
        ..quick()
    };
    let (world, code) = Hosted::new(&at, config, tuning, 60).await;
    let (mut taken, mut limits, mut n) = (0, Vec::new(), 10);
    // Takes over one realm after another and leaves it to a steward, where nobody else could have it for a week.
    for _ in 0..5 {
        let eve = friend(&at, code).await;
        for _ in 0..6 {
            n += 1;
            let mut c = eve.enter(n, "Eve").await;
            let civs = &c.lobby.as_ref().unwrap().civs;
            let ai = civs.iter().find(|c| c.ruler == Ruler::Ai).expect("some are left").id;
            match try_to_enter(&mut c, JoinMode::TakeOver(ai)).await {
                Ok(_) => taken += 1,
                Err(e) => {
                    limits.push(e);
                    break;
                }
            }
            c.send(ClientMsg::Leave).await;
            while c.next().await.is_some() {}
        }
    }
    assert_eq!(taken, 8, "{limits:?}");
    assert!(
        limits[0].contains("claimed several"),
        "nobody gets them all at once: {limits:?}"
    );
    assert!(limits.last().unwrap().contains("Many new players"), "{limits:?}");

    // Those who come by address do not suffer for it.
    let mut ana = Client::play(world.server.addr, 1, "Ana", JoinMode::Auto).await;
    // Nor does a guest get around it by letting themselves in.
    let home = friend(&at, code).await;
    let mut one = home.enter(99, "Eve").await;
    ana.agreeable = true;
    let civ = ana.civ;
    let (refused, ()) = tokio::join!(
        try_to_enter(&mut one, JoinMode::CoRule(civ)),
        ana.watch(Duration::from_secs(2))
    );
    assert!(refused.unwrap_err().contains("Many new players"));

    // Once the host has removed them, there is room for others again.
    until("Eve on the list", || !world.online.guests().is_empty()).await;
    world.online.ban(world.online.guests()[0].id).unwrap();
    let new = timeout(PATIENCE, world.online.online()).await.unwrap().unwrap();
    let home = friend(&at, new).await;
    let mut bob = home.enter(2, "Bob").await;
    try_to_enter(&mut bob, JoinMode::Auto).await.unwrap();
}

/// Neither by using up what all guests share, nor by coming again for more.
#[tokio::test(flavor = "multi_thread")]
async fn nobody_can_keep_others_from_returning() {
    let at = lily_server().await;
    let (_world, code) = Hosted::new(&at, solo(), quick(), 9).await;
    let home = friend(&at, code).await;
    let mut bob = home.enter(2, "Bob").await;
    let realm = try_to_enter(&mut bob, JoinMode::Auto).await.unwrap();
    let other = friend(&at, code).await;
    for n in 0..16 {
        let mut eve = other.enter(3, "Eve").await;
        for _ in 0..4 {
            eve.send(ClientMsg::Join(JoinMode::TakeOver(CivId(200)))).await;
        }
        let why = eve.refused().await;
        assert_eq!(why.contains("One moment"), n > 0, "{n}: {why}");
    }
    for _ in 0..3 {
        drop(bob);
        bob = home.enter(2, "Bob").await;
        assert_eq!(try_to_enter(&mut bob, JoinMode::Auto).await, Ok(realm));
    }
}

/// Keys cost nothing, so somebody may have shown many before they play with the last one.
#[tokio::test(flavor = "multi_thread")]
async fn no_key_outlasts_a_removal() {
    let at = lily_server().await;
    let (world, code) = Hosted::new(&at, solo(), quick(), 9).await;
    let mut ana = Client::play(world.server.addr, 1, "Ana", JoinMode::Auto).await;
    ana.agreeable = true;
    let throne = ana.civ;
    let home = friend(&at, code).await;
    for n in 0..31 {
        home.enter(100 + n, "Eve").await;
    }
    let mut eve = home.enter(200, "Eve").await;
    let (shared, ()) = tokio::join!(
        try_to_enter(&mut eve, JoinMode::CoRule(throne)),
        ana.watch(Duration::from_secs(1))
    );
    assert_eq!(shared, Ok(throne));
    let mut one_more = Client::connect(home.addr).await;
    one_more.sign_in(201, "Eve", &home.host()).await;
    let bye = one_more.until(|_, m| matches!(m, ServerMsg::Goodbye { .. })).await;
    assert!(matches!(bye, ServerMsg::Goodbye { reason, .. } if reason.contains("Too many different")));

    until("Eve on the list", || {
        world.online.guests().iter().any(|g| !g.players.is_empty())
    })
    .await;
    world.online.ban(world.online.guests()[0].id).unwrap();
    ana.until(|c, _| c.players.len() == 1).await;
    let new = timeout(PATIENCE, world.online.online()).await.unwrap().unwrap();
    for n in [100, 200] {
        let home = friend(&at, new).await;
        let mut eve = Client::connect(home.addr).await;
        eve.sign_in(n, "Eve", &home.host()).await;
        eve.until(|_, m| matches!(m, ServerMsg::Goodbye { .. })).await;
    }
}

/// One program that joins again and again, and never calls at the game. The Lilypad server would soon stop it, and everybody else at the
/// same address, which here is everybody. So it is one that does not, as those before 0.2.0.
#[tokio::test(flavor = "multi_thread")]
async fn a_crowd_at_the_door_leaves_room_for_others() {
    let at = lily_server_with(|limits| {
        limits.joins.burst = 1000;
        limits.network_joins.burst = 1000;
    })
    .await;
    let tuning = Tuning {
        guest_patience: Duration::from_secs(6),
        ..quick()
    };
    let (_world, code) = Hosted::new(&at, solo(), tuning, 15).await;
    let eve = lily(&at);
    let crowd = tokio::spawn(async move {
        let mut joins = Vec::new();
        loop {
            joins.push(eve.join(&code.to_string(), JoinOptions::default()));
            sleep(Duration::from_millis(250)).await;
        }
    });
    sleep(Duration::from_secs(4)).await;
    let mut turned_away = 0;
    for n in 0..12 {
        match try_to_join(&at, code).await {
            Ok(home) => drop(home.enter(n + 1, "Bob").await),
            Err(e) => {
                assert_eq!(e, Error::HostFull);
                turned_away += 1;
            }
        }
        sleep(Duration::from_millis(400)).await;
    }
    crowd.abort();
    assert_eq!(turned_away, 0);
}

/// What they have here waits for them, so leaving must not save anybody from being removed.
#[tokio::test(flavor = "multi_thread")]
async fn whoever_has_just_left_can_be_removed() {
    let at = lily_server().await;
    let (world, code) = Hosted::new(&at, solo(), quick(), 9).await;
    let mut ana = Client::play(world.server.addr, 1, "Ana", JoinMode::Auto).await;
    ana.agreeable = true;
    let throne = ana.civ;
    let mut home = friend(&at, code).await;
    let mut eve = home.enter(2, "Eve").await;
    let (shared, ()) = tokio::join!(
        try_to_enter(&mut eve, JoinMode::CoRule(throne)),
        ana.watch(Duration::from_secs(1))
    );
    assert_eq!(shared, Ok(throne));
    // They leave and come back as another guest, and it is still one person.
    for _ in 0..2 {
        let listed = || {
            world
                .online
                .guests()
                .iter()
                .map(|g| g.names().join(" and "))
                .collect::<Vec<_>>()
        };
        until("Eve on the list", || listed() == ["Eve"]).await;
        drop((eve, home));
        sleep(Duration::from_secs(2)).await;
        assert_eq!(listed(), ["Eve"], "after they have left");
        home = friend(&at, code).await;
        eve = home.enter(2, "Eve").await;
        until("one Eve", || listed() == ["Eve"]).await;
    }
    until("Eve on the list", || {
        world.online.guests().iter().any(|g| !g.names().is_empty())
    })
    .await;
    // The host is still being asked whether they are sure.
    let id = world.online.guests()[0].id;
    drop((eve, home));
    sleep(Duration::from_secs(2)).await;
    assert!(world.online.ban(id).is_ok());
    assert!(world.online.guests().is_empty());
    assert!(
        world.online.ban(id).is_err(),
        "and nobody claims to have removed them twice"
    );
    let new = timeout(PATIENCE, world.online.online()).await.unwrap().unwrap();
    assert_ne!(new, code);
    let home = friend(&at, new).await;
    let mut eve = Client::connect(home.addr).await;
    eve.sign_in(2, "Eve", &home.host()).await;
    let bye = eve
        .until(|_, m| matches!(m, ServerMsg::Goodbye { .. } | ServerMsg::Lobby(_)))
        .await;
    assert!(matches!(bye, ServerMsg::Goodbye { reason, .. } if reason.contains("removed you")));
}

/// The host may be quicker than anything we know of a guest: they have said nothing yet, or it has not got around.
#[tokio::test(flavor = "multi_thread")]
async fn whoever_is_removed_in_the_first_moment_stays_out() {
    let at = lily_server().await;
    let (world, mut code) = Hosted::new(&at, solo(), quick(), 9).await;
    let removed = |m: &ServerMsg| match m {
        ServerMsg::Goodbye { reason, .. } => hm_words::which(reason) == REMOVED,
        ServerMsg::Lobby(_) => panic!("let in"),
        _ => false,
    };
    // Bob has been here before, so his key is known from then as well.
    let home = friend(&at, code).await;
    let bob = home.enter(2, "Bob").await;
    until("Bob on the list", || {
        world.online.guests().iter().any(|g| g.names() == ["Bob"])
    })
    .await;
    drop((bob, home));
    until("Bob gone", || world.online.guests().iter().any(|g| g.gone)).await;

    for (n, name, silent) in [(2, "Bob", true), (3, "Eve", false), (4, "Cleo", true)] {
        let home = friend(&at, code).await;
        let mut guest = Client::connect(home.addr).await;
        if !silent {
            guest.sign_in(n, name, &home.host()).await;
            guest.until(|_, m| matches!(m, ServerMsg::Lobby(_))).await;
        }
        let here = world.online.guests().into_iter().find(|g| !g.gone).unwrap();
        world.online.ban(here.id).unwrap();
        if silent {
            // They say it now, knowing nothing.
            guest.sign_in(n, name, &home.host()).await;
        }
        guest.until(|_, m| removed(m)).await;
        assert_eq!(world.online.guests(), [], "{name} cannot be removed twice");
        drop((guest, home));

        // Somebody tells them the new code.
        code = timeout(PATIENCE, world.online.online()).await.unwrap().unwrap();
        let home = friend(&at, code).await;
        let mut guest = Client::connect(home.addr).await;
        guest.sign_in(n, name, &home.host()).await;
        guest.until(|_, m| removed(m)).await;
        until("nobody", || world.online.guests().iter().all(|g| g.names().is_empty())).await;
        drop((guest, home));
        until("nobody at all", || world.online.guests().is_empty()).await;
    }
}

/// Somebody who only looked in has no realm that they would be known by.
#[tokio::test(flavor = "multi_thread")]
async fn whoever_looks_in_twice_is_one_guest() {
    let at = lily_server().await;
    let (world, code) = Hosted::new(&at, solo(), quick(), 9).await;
    let home = friend(&at, code).await;
    let mut bob = home.enter(2, "Bob").await;
    let listed = || {
        let all = world.online.guests().into_iter();
        all.map(|g| (g.names().join(" and "), g.gone)).collect::<Vec<_>>()
    };
    until("Bob on the list", || listed() == [("Bob".into(), false)]).await;
    bob.send(ClientMsg::Leave).await;
    while bob.next().await.is_some() {}
    drop(home);
    until("Bob gone", || listed() == [("Bob".into(), true)]).await;

    let home = friend(&at, code).await;
    let mut bob = home.enter(2, "Bob").await;
    try_to_enter(&mut bob, JoinMode::Auto).await.unwrap();
    until("Bob back, and only once", || listed() == [("Bob".into(), false)]).await;
    world.online.ban(world.online.guests()[0].id).unwrap();
    assert_eq!(listed(), []);
}

/// Also the realms they have left before.
#[tokio::test(flavor = "multi_thread")]
async fn nothing_stays_locked_after_a_removal() {
    let at = lily_server().await;
    let (world, code) = Hosted::new(&at, solo(), quick(), 9).await;
    let mut ana = Client::play(world.server.addr, 1, "Ana", JoinMode::Auto).await;
    let home = friend(&at, code).await;
    let mut realms = Vec::new();
    let mut eve = home.enter(2, "Eve").await;
    for _ in 0..2 {
        realms.push(try_to_enter(&mut eve, JoinMode::NewCiv).await.unwrap());
        eve.send(ClientMsg::Leave).await;
        while eve.next().await.is_some() {}
        eve = home.enter(2, "Eve").await;
    }
    assert_ne!(realms[0], realms[1]);
    until("Eve on the list", || !world.online.guests().is_empty()).await;
    world.online.ban(world.online.guests()[0].id).unwrap();
    ana.until(|c, _| realms.iter().all(|r| c.ruler_of(*r).is_some_and(|r| r.0 == Ruler::Ai)))
        .await;
}

/// Four places, which counts as crowded with the first guest.
async fn crowded(at: &Server) -> (Hosted, Code) {
    let tuning = Tuning {
        guest_patience: Duration::from_secs(6),
        grace: Duration::from_secs(6),
        ..quick()
    };
    Hosted::new(at, solo(), tuning, 4).await
}

/// Whoever asks to share a realm gets time for an answer, but not for ever.
#[tokio::test(flavor = "multi_thread")]
async fn asking_is_no_way_to_stay_in_a_crowd() {
    let at = lily_server().await;
    let (_world, code) = crowded(&at).await;
    let home = friend(&at, code).await;
    let mut bob = home.enter(2, "Bob").await;
    let realm = try_to_enter(&mut bob, JoinMode::Auto).await.unwrap();
    let other = friend(&at, code).await;
    let mut eve = other.enter(3, "Eve").await;
    eve.send(ClientMsg::Join(JoinMode::CoRule(realm))).await;
    eve.until(|_, m| matches!(m, ServerMsg::CoRulePending { .. })).await;
    let start = Instant::now();
    let bye = eve.until(|_, m| matches!(m, ServerMsg::Goodbye { .. })).await;
    assert!(matches!(bye, ServerMsg::Goodbye { reason, .. } if hm_words::which(&reason) == CROWDED));
    assert!(start.elapsed() > Duration::from_secs(2), "{:?}", start.elapsed());
}

/// Whose game has lost the connection for a moment has a seat that waits, and so has to have a place.
#[tokio::test(flavor = "multi_thread")]
async fn a_crowd_does_not_cost_anybody_their_seat() {
    let at = lily_server().await;
    let (_world, code) = crowded(&at).await;
    let home = friend(&at, code).await;
    let mut bob = home.enter(2, "Bob").await;
    let realm = try_to_enter(&mut bob, JoinMode::Auto).await.unwrap();
    bob.watch(Duration::from_millis(500)).await;
    drop(bob);
    sleep(Duration::from_secs(4)).await;
    assert!(matches!(home.joining.status(), JoinStatus::Connected { .. }));
    let mut bob = home.enter(2, "Bob").await;
    bob.join(JoinMode::Auto).await;
    assert!(bob.resumed && bob.civ == realm);
}

/// For a moment after a new code there are two who let guests in, and either only knows their own.
#[tokio::test(flavor = "multi_thread")]
async fn whoever_is_not_welcome_is_told_to_those_who_know_them() {
    let s = spawn_with(solo(), quick()).unwrap();
    let ip = std::net::IpAddr::from([10, 1, 2, 3]);
    let guests = Guests {
        who: Arc::new(move |_| ip),
        host: Arc::new(|| Some([9; 32])),
        lasting: false,
        seats: 4,
    };
    let door = s.door();
    let addr = door.open_for((LOCAL, 0).into(), 5, guests).unwrap();
    door.banish(ip);
    let mut eve = Client::connect(addr).await;
    eve.sign_in(2, "Eve", &[9; 32]).await;
    eve.until(|_, m| matches!(m, ServerMsg::Goodbye { .. })).await;
    assert!(door.unwelcome(&[[10, 1, 2, 4].into()]).is_empty());
    assert_eq!(door.unwelcome(&[ip]), [ip]);
    assert!(door.unwelcome(&[ip]).is_empty(), "once is enough");
}

/// One guest who lets themselves in as co-ruler again and again.
#[tokio::test(flavor = "multi_thread")]
async fn some_seats_are_kept_for_those_who_come_by_address() {
    let at = lily_server().await;
    let config = ServerConfig {
        max_players: 4,
        ..config()
    };
    let server = spawn_with(config, quick()).unwrap();
    let door = GuestDoor::open(server.door(), lily(&at), 4, 3, true).unwrap();
    let online = door.host(false, None);
    let code = timeout(PATIENCE, online.online()).await.unwrap().unwrap();
    let mut eves = Vec::new();
    let homes = [friend(&at, code).await, friend(&at, code).await];
    let mut last = Ok(CivId(0));
    for n in 0..4 {
        let mut eve = homes[n / 2].enter(10 + n as u8, "Eve").await;
        last = try_to_enter(&mut eve, JoinMode::Auto).await;
        eves.push(eve);
    }
    assert_eq!(
        hm_words::english(&last.unwrap_err()),
        "All places for players who join with a code are taken"
    );
    Client::play(server.addr, 1, "Ana", JoinMode::Auto).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn silent_guests_do_not_keep_others_out() {
    let at = lily_server().await;
    let tuning = Tuning {
        guest_patience: Duration::from_secs(10),
        ..quick()
    };
    let (_world, code) = Hosted::new(&at, solo(), tuning, 6).await;
    let bob = friend(&at, code).await;
    let mut playing = bob.enter(2, "Bob").await;
    playing.join(JoinMode::Auto).await;
    // They hold a place at Lilypad and never call at the game. This is one program on one computer.
    let eve = lily(&at);
    let joins: Vec<_> = (0..5)
        .map(|_| eve.join(&code.to_string(), JoinOptions::default()).unwrap())
        .collect();
    for j in &joins {
        timeout(PATIENCE, j.connected()).await.unwrap().unwrap();
    }
    assert_eq!(try_to_join(&at, code).await.err(), Some(Error::HostFull));
    for j in &joins {
        assert_eq!(timeout(PATIENCE, j.ended()).await.unwrap(), Error::Kicked);
    }
    // Those who say hello and stay at the door may do so, unless it gets crowded: then whoever has been there longest has to go.
    let cleo = friend(&at, code).await;
    let mut first = cleo.enter(3, "Cleo").await;
    sleep(Duration::from_secs(3)).await;
    assert!(matches!(cleo.joining.status(), JoinStatus::Connected { .. }));
    let dan = friend(&at, code).await;
    let mut second = dan.enter(4, "Dan").await;
    // Not if they wait for an answer.
    second.send(ClientMsg::Join(JoinMode::CoRule(playing.civ))).await;
    let bye = first.until(|_, m| matches!(m, ServerMsg::Goodbye { .. })).await;
    assert!(
        matches!(bye, ServerMsg::Goodbye { reason, .. } if hm_words::which(&reason) == CROWDED),
        "and they hear why"
    );
    assert_eq!(timeout(PATIENCE, cleo.joining.ended()).await.unwrap(), Error::Kicked);
    let _more = friend(&at, code).await.enter(5, "Eve").await;
    sleep(Duration::from_secs(2)).await;
    assert!(matches!(dan.joining.status(), JoinStatus::Connected { .. }));
    playing.watch(Duration::from_millis(500)).await;
    assert!(matches!(bob.joining.status(), JoinStatus::Connected { .. }));
}

#[tokio::test(flavor = "multi_thread")]
async fn removal_holds_for_every_window_they_have_open() {
    let at = lily_server().await;
    // Long enough that they could slip back into their seat unnoticed.
    let tuning = Tuning {
        grace: Duration::from_secs(30),
        ..quick()
    };
    let (world, code) = Hosted::new(&at, solo(), tuning, 9).await;
    let mut ana = Client::play(world.server.addr, 1, "Ana", JoinMode::Auto).await;
    let (one, two, three) = (
        friend(&at, code).await,
        friend(&at, code).await,
        friend(&at, code).await,
    );
    let mut eve = one.enter(2, "Eve").await;
    eve.join(JoinMode::Auto).await;
    let realm = eve.civ;
    let _at_door = three.enter(2, "Eve").await;
    until("Eve on the list", || {
        world
            .online
            .guests()
            .iter()
            .any(|g| g.players.iter().any(|p| p.realm.is_some()))
    })
    .await;
    let id = world
        .online
        .guests()
        .into_iter()
        .find(|g| g.players.iter().any(|p| p.realm.is_some()));
    world.online.ban(id.unwrap().id).unwrap();
    assert_eq!(timeout(PATIENCE, one.joining.ended()).await.unwrap(), Error::Kicked);
    // One that is at the door goes at once, and one that has not said a word as soon as it does.
    assert_eq!(timeout(PATIENCE, three.joining.ended()).await.unwrap(), Error::Kicked);
    assert!(matches!(two.joining.status(), JoinStatus::Connected { .. }));
    let mut again = Client::connect(two.addr).await;
    again.sign_in(2, "Eve", &two.host()).await;
    let bye = again.until(|_, m| matches!(m, ServerMsg::Goodbye { .. })).await;
    assert!(
        matches!(bye, ServerMsg::Goodbye { reason, back_soon: false } if hm_words::english(&reason).contains("removed you"))
    );
    assert_eq!(timeout(PATIENCE, two.joining.ended()).await.unwrap(), Error::Kicked);

    // Their seat is gone, and their realm is for somebody else to have.
    ana.until(|c, _| c.players.len() == 1 && c.notices.iter().any(|n| n.contains("awaits a new ruler")))
        .await;
    let new = timeout(PATIENCE, world.online.online()).await.unwrap().unwrap();
    let bob = friend(&at, new).await;
    let mut bob = bob.enter(3, "Bob").await;
    assert_eq!(try_to_enter(&mut bob, JoinMode::TakeOver(realm)).await, Ok(realm));
    // Even with the new code.
    let eve = friend(&at, new).await;
    let mut again = Client::connect(eve.addr).await;
    again.sign_in(2, "Eve", &eve.host()).await;
    again.until(|_, m| matches!(m, ServerMsg::Goodbye { .. })).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_removed_co_ruler_has_no_way_back_to_the_hosts_throne() {
    let at = lily_server().await;
    let dir = tempfile::tempdir().unwrap();
    let config = || ServerConfig {
        save_path: Some(dir.path().join("world.hearth")),
        ..solo()
    };
    let (world, code) = Hosted::new(&at, config(), quick(), 9).await;
    let mut ana = Client::play(world.server.addr, 1, "Ana", JoinMode::Auto).await;
    ana.agreeable = true;
    let civ = ana.civ;
    let home = friend(&at, code).await;
    let mut eve = home.enter(2, "Eve").await;
    let (shared, ()) = tokio::join!(
        try_to_enter(&mut eve, JoinMode::CoRule(civ)),
        ana.watch(Duration::from_secs(1))
    );
    assert_eq!(shared, Ok(civ));
    ana.agreeable = false;
    world.online.ban(world.online.guests()[0].id).unwrap();
    ana.until(|c, _| c.players.len() == 1).await;

    // Another evening the world is hosted again, and the code finds its way to Eve. They are a stranger now.
    drop(ana);
    let Hosted { server, door, online } = world;
    tokio::task::spawn_blocking(move || server.stop()).await.unwrap();
    drop((online, door));
    let (world, code) = Hosted::new(&at, config(), quick(), 9).await;
    let _ana = Client::play(world.server.addr, 1, "Ana", JoinMode::Auto).await;
    let home = friend(&at, code).await;
    let mut eve = home.enter(2, "Eve").await;
    assert_eq!(eve.lobby.as_ref().unwrap().yours, None);
    eve.send(ClientMsg::Join(JoinMode::CoRule(civ))).await;
    eve.until(|_, m| matches!(m, ServerMsg::CoRulePending { .. })).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn the_host_can_tell_guests_apart() {
    let at = lily_server().await;
    let (world, code) = Hosted::new(&at, solo(), quick(), 9).await;
    let (b, e) = (friend(&at, code).await, friend(&at, code).await);
    let mut bob = b.enter(2, "Bob").await;
    bob.join(JoinMode::Auto).await;
    let _eve = e.enter(3, "bob").await;
    let seen = || {
        let guests = world.online.guests();
        let mut all: Vec<_> = guests
            .into_iter()
            .flat_map(|g| g.players)
            .map(|p| (p.name, p.realm))
            .collect();
        all.sort();
        all
    };
    until("both", || seen().len() == 2).await;
    let seen = seen();
    assert!(seen[0].0 == "Bob" && seen[0].1.is_some(), "{seen:?}");
    assert_eq!(seen[1], ("bob 2".into(), None));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_password_is_shown_to_be_known_but_not_told() {
    let at = lily_server().await;
    let config = ServerConfig {
        password: Some("moss".into()),
        ..config()
    };
    let (_world, code) = Hosted::new(&at, config, quick(), 9).await;
    let mut home = friend(&at, code).await;
    let try_with = async |home: &Friend, password| {
        let mut c = Client::connect(home.addr).await;
        c.sign_in_with(2, "Bob", &home.host(), password).await;
        c.until(|c, m| c.lobby.is_some() || matches!(m, ServerMsg::Refused { .. }))
            .await
    };
    let refused = |m: &ServerMsg, why: &str| matches!(m, ServerMsg::Refused { reason } if hm_words::english(reason).contains(why));
    assert!(refused(&try_with(&home, None).await, "needs a password"));
    assert!(refused(&try_with(&home, Some("fern")).await, "Wrong password"));
    // One guess each, also over another connection.
    assert!(refused(
        &try_with(&home, Some("moss")).await,
        "Too many wrong passwords"
    ));
    // The game joins again for each try.
    home = friend(&at, code).await;
    assert!(matches!(try_with(&home, Some("moss")).await, ServerMsg::Lobby(_)));
    assert!(matches!(try_with(&home, Some("moss")).await, ServerMsg::Lobby(_)));

    // What somebody in between hears is made for their key, and no good at the real door.
    let mut eve = Client::connect(home.addr).await;
    let Some(ServerMsg::Challenge { world, nonce, .. }) = eve.next().await else {
        panic!("asked who they are");
    };
    use ring::signature::{Ed25519KeyPair, KeyPair};
    let pair = Ed25519KeyPair::from_seed_unchecked(&token(3)).unwrap();
    let overheard = proof::Watchword::new("moss", &world).say(&watchword(&world, &nonce, &[7; 32]));
    eve.send(ClientMsg::Hello(Hello {
        token: pair.public_key().as_ref().try_into().unwrap(),
        signature: Some(pair.sign(&oath(&world, &nonce, &home.host())).as_ref().to_vec()),
        watchword: Some(overheard),
        ..hello(3, "Eve")
    }))
    .await;
    assert!(eve.refused().await.contains("Wrong password"));
}

#[tokio::test(flavor = "multi_thread")]
async fn worlds_prove_which_one_they_are() {
    let at = lily_server().await;
    let (_world, code) = Hosted::new(&at, solo(), quick(), 9).await;
    let home = friend(&at, code).await;
    let mut bob = Client::connect(home.addr).await;
    let Some(ServerMsg::Challenge { world, deed: shown, .. }) = bob.next().await else {
        panic!("asked who they are");
    };
    assert!(proof::has_signed(&world, &deed(&world, &home.host()), &shown));
    assert!(!proof::has_signed(&world, &deed(&world, &[7; 32]), &shown), "only here");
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
struct Program {
    child: Running,
    port: u16,
    log: Box<dyn Iterator<Item = String> + Send>,
}

fn program(save: &std::path::Path, args: &[&str]) -> std::process::Command {
    let mut c = std::process::Command::new(env!("CARGO_BIN_EXE_hearthmoor-server"));
    c.args(args).arg("--save").arg(save).env("NO_COLOR", "1");
    c.env_remove("LILYPAD_SERVER").env_remove("HEARTHMOOR_JOIN_CODE");
    c.env_remove("HEARTHMOOR_HIDE_ADDRESSES");
    c
}

impl Program {
    fn start(save: &std::path::Path, lilypad: &str, env: &[(&str, &str)]) -> Self {
        use std::io::{BufRead, BufReader};
        let free = std::net::TcpListener::bind((LOCAL, 0)).unwrap();
        let port = free.local_addr().unwrap().port();
        drop(free);
        let bind = format!("127.0.0.1:{port}");
        let mut child = program(save, &["--size", "128", "--ai-civs", "0", "--bind", &bind])
            .env("LILYPAD_SERVER", lilypad)
            .envs(env.iter().copied())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let log = BufReader::new(child.stdout.take().unwrap())
            .lines()
            .map_while(Result::ok);
        Self {
            child: Running(child),
            port,
            log: Box::new(log),
        }
    }

    /// Waits for a line in the log.
    fn says(&mut self, what: &str) -> String {
        tokio::task::block_in_place(|| self.log.find(|l| l.contains(what)))
            .unwrap_or_else(|| panic!("never said: {what}"))
    }

    fn code(&mut self) -> String {
        self.says("with the code").rsplit(' ').next().unwrap().to_string()
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_dedicated_server_keeps_its_code() {
    let at = lily_server().await;
    let address = at.address("127.0.0.1").to_string();
    let dir = tempfile::tempdir().unwrap();
    let save = dir.path().join("world.hearth");
    // As docs/HOSTING.md has it for more detail in the log, and as a compose file passes on what is not set.
    let env = [
        ("RUST_LOG", "hm_server=debug"),
        ("LILYPAD_IDENTITY", ""),
        ("LILYPAD_SEATS", ""),
    ];
    let mut codes = Vec::new();
    for _ in 0..2 {
        let mut server = Program::start(&save, &address, &env);
        let code = server.code();
        let home = friend(&at, &code).await;
        let mut bob = Client::connect(home.addr).await;
        let Some(ServerMsg::Challenge { lasting: true, .. }) = bob.next().await else {
            panic!("worth keeping");
        };
        codes.push(code);
    }
    assert_eq!(codes[0], codes[1]);
    assert!(dir.path().join("world.hearth.lilypad.key").exists());

    // Whatever is wrong with Lilypad, the ordinary port is open.
    for lilypad in ["", "not an address", "127.0.0.1:1"] {
        let mut server = Program::start(&save, lilypad, &[]);
        server.says("listening on");
        Client::lobby((LOCAL, server.port).into(), hello(1, "Ana")).await;
    }
}

/// How many UDP sockets a program has. Without any it has no address to tell others.
#[cfg(target_os = "linux")]
fn udp_sockets(pid: u32) -> usize {
    let of = |file: &str| std::fs::read_to_string(format!("/proc/{pid}/net/{file}")).unwrap_or_default();
    let all = of("udp") + &of("udp6");
    let all: Vec<&str> = all.lines().filter_map(|l| l.split_whitespace().nth(9)).collect();
    let open = std::fs::read_dir(format!("/proc/{pid}/fd")).unwrap();
    let open = open.filter_map(|fd| Some(std::fs::read_link(fd.ok()?.path()).ok()?.to_string_lossy().into_owned()));
    open.filter(|to| {
        let inode = to.strip_prefix("socket:[").and_then(|t| t.strip_suffix(']'));
        inode.is_some_and(|i| all.contains(&i))
    })
    .count()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_dedicated_server_can_hide_everybody() {
    let at = lily_server().await;
    let address = at.address("127.0.0.1").to_string();
    let dir = tempfile::tempdir().unwrap();
    let save = dir.path().join("world.hearth");
    for hides in [false, true] {
        let env = [("HEARTHMOOR_HIDE_ADDRESSES", if hides { "true" } else { "" })];
        let mut server = Program::start(&save, &address, &env);
        let code = server.code();
        // Bob has chosen nothing.
        let home = friend(&at, &code).await;
        assert_eq!(home.joining.relay_only(), Some(hides));
        let mut bob = home.enter(2, "Bob").await;
        bob.join(JoinMode::Auto).await;
        let route = || match home.joining.status() {
            JoinStatus::Connected { route, .. } => route,
            other => panic!("{other:?}"),
        };
        if hides {
            // Long enough to have found a direct way, if there were one.
            bob.watch(Duration::from_secs(4)).await;
            assert_eq!(route(), Route::Relayed);
        } else {
            until("a direct route", || route() == Route::Direct).await;
        }
        #[cfg(target_os = "linux")]
        assert_eq!(udp_sockets(server.child.0.id()) == 0, hides);
    }

    // The same after a new code.
    let mut server = Program::start(&save, &address, &[("HEARTHMOOR_HIDE_ADDRESSES", "1")]);
    let old = server.code();
    let done = tokio::task::block_in_place(|| program(&save, &["--new-code"]).output().unwrap());
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let new = server.code();
    assert_ne!(old, new);
    assert_eq!(friend(&at, &new).await.joining.relay_only(), Some(true));
}

/// Rather no code than one that promises too much.
#[tokio::test(flavor = "multi_thread")]
async fn an_old_lilypad_server_cannot_hide_anybody() {
    let mut old = None;
    for port in ports() {
        let config = lilypad_server_old::Config::new((LOCAL, port).into(), SecretKey::from_bytes(&[5; 32]));
        old = lilypad_server_old::Server::start(config).await.ok();
        if old.is_some() {
            break;
        }
    }
    let at = old.expect("a free port");
    let address = at.address("127.0.0.1").to_string();
    let dir = tempfile::tempdir().unwrap();
    let save = dir.path().join("world.hearth");
    let mut server = Program::start(&save, &address, &[("HEARTHMOOR_HIDE_ADDRESSES", "true")]);
    let why = server.says("nobody new can join");
    assert!(
        why.contains("needs an update") && why.contains("HEARTHMOOR_HIDE_ADDRESSES"),
        "{why}"
    );
    let list = tokio::task::block_in_place(|| program(&save, &["--guests"]).output().unwrap());
    let list = String::from_utf8_lossy(&list.stdout).into_owned();
    assert!(
        list.contains("needs an update") && list.contains("--hide-addresses"),
        "{list}"
    );
    Client::lobby((LOCAL, server.port).into(), hello(1, "Ana")).await;
    drop(server);

    let mut server = Program::start(&save, &address, &[]);
    let code = server.code();
    let bob = Lilypad::new(Config {
        server: address.parse().unwrap(),
        game: "hearthmoor".into(),
        version: PROTOCOL_VERSION.to_string(),
    })
    .unwrap();
    let joining = bob.join(&code, JoinOptions::default()).unwrap();
    timeout(PATIENCE, joining.connected()).await.unwrap().unwrap();
    assert_eq!(joining.relay_only(), Some(false));
}

/// Several worlds in one folder have a code each, and friends end up in the right one.
#[tokio::test(flavor = "multi_thread")]
async fn every_world_has_a_code_of_its_own() {
    let at = lily_server().await;
    let address = at.address("127.0.0.1").to_string();
    let dir = tempfile::tempdir().unwrap();
    let file = |name: &str| dir.path().join(name);
    let world = async |code: &str| {
        let home = friend(&at, code).await;
        let mut bob = Client::connect(home.addr).await;
        match bob.next().await {
            Some(ServerMsg::Challenge { world, .. }) => world,
            m => panic!("{m:?}"),
        }
    };
    // Names that differ only after a dot.
    let mut first = Program::start(&file("Rivers 1.2"), &address, &[]);
    let mut second = Program::start(&file("Rivers 1.3"), &address, &[]);
    let (one, two) = (first.code(), second.code());
    assert_ne!(one, two);
    assert_ne!(world(&one).await, world(&two).await);
    drop(second);

    // A copy with the key would have the same code. While both run, only one may.
    for part in ["", ".lilypad.key"] {
        std::fs::copy(file(&format!("Rivers 1.3{part}")), file(&format!("Copy{part}"))).unwrap();
    }
    let mut second = Program::start(&file("Rivers 1.3"), &address, &[]);
    assert_eq!(second.code(), two);
    let refused = |save: &str, identity: &str| {
        let mut server = Program::start(&file(save), &address, &[("LILYPAD_IDENTITY", identity)]);
        let why = server.says("cannot offer a code");
        assert!(!why.contains(|c: char| c.is_control()), "{why:?}");
        (server, why)
    };
    let (copy, why) = refused("Copy", "");
    assert!(
        why.contains("Copy.lilypad.key and ") && why.contains("hold the same key"),
        "{why}"
    );
    Client::lobby((LOCAL, copy.port).into(), hello(1, "Ana")).await;
    drop(copy);
    let same = file("Rivers 1.3.lilypad.key");
    let (copy, why) = refused("Copy", same.to_str().unwrap());
    assert!(why.contains("in use by another server"), "{why}");
    drop(copy);

    // Without the key it is a world with a code of its own.
    std::fs::remove_file(file("Copy.lilypad.key")).unwrap();
    let code = Program::start(&file("Copy"), &address, &[]).code();
    assert!(code != one && code != two);

    // And renamed together with its key, a world keeps its code.
    drop(first);
    for part in ["", ".lilypad.key"] {
        std::fs::rename(file(&format!("Rivers 1.2{part}")), file(&format!("Lakes{part}"))).unwrap();
    }
    assert_eq!(Program::start(&file("Lakes"), &address, &[]).code(), one);
}

/// Containers are given secrets that way. Nothing can be created beside them.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn a_key_need_not_be_writable() {
    let at = lily_server().await;
    let address = at.address("127.0.0.1").to_string();
    let dir = tempfile::tempdir().unwrap();
    let (save, key) = (dir.path().join("world"), dir.path().join("world.lilypad.key"));
    let code = Program::start(&save, &address, &[]).code();
    // A folder in the way of the lock, as rights mean nothing to whoever runs tests as root.
    let secret = dir.path().join("secret");
    std::fs::copy(key, &secret).unwrap();
    std::fs::create_dir(dir.path().join("secret.lock")).unwrap();
    let mut server = Program::start(&save, &address, &[("LILYPAD_IDENTITY", secret.to_str().unwrap())]);
    assert!(server.says("cannot see whether another server").contains("secret"));
    assert_eq!(server.code(), code);
}

/// Releases are built with an address. Whoever does not ask for a code must not find their server talking to somebody.
#[tokio::test(flavor = "multi_thread")]
async fn a_code_has_to_be_asked_for() {
    let at = lily_server().await;
    let address = at.address("127.0.0.1").to_string();
    let dir = tempfile::tempdir().unwrap();
    let save = dir.path().join("world.hearth");
    let key = dir.path().join("world.hearth.lilypad.key");
    let quiet = async |lilypad: &str, env: &[(&str, &str)]| {
        let mut server = Program::start(&save, lilypad, env);
        server.says("listening on");
        Client::lobby((LOCAL, server.port).into(), hello(1, "Ana")).await;
        sleep(Duration::from_secs(1)).await;
        assert!(!key.exists(), "{env:?}");
    };
    quiet("", &[]).await;
    quiet("", &[("HEARTHMOOR_JOIN_CODE", "false")]).await;
    quiet("off", &[("HEARTHMOOR_JOIN_CODE", "true")]).await;

    quiet("", &[("HEARTHMOOR_JOIN_CODE", ""), ("HEARTHMOOR_TRUST_PROXY", "")]).await;

    for yes in ["true", "1", "Yes"] {
        let mut server = Program::start(&save, &address, &[("HEARTHMOOR_JOIN_CODE", yes)]);
        friend(&at, server.code()).await;
    }
    let out = program(&save, &[])
        .env("HEARTHMOOR_JOIN_CODE", "maybe")
        .output()
        .unwrap();
    assert!(!out.status.success(), "neither yes nor no");

    // This program was built without an address, unless somebody runs the tests like a release.
    if hm_server::online::built_in().is_none() {
        let out = program(&save, &["--join-code"]).output().unwrap();
        let why = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success() && why.contains("LILYPAD_SERVER"), "{why}");
    }
}

/// Lilypad lets go of guests without a connection to the game. Ours have one all the time, also while they only read or wait.
#[tokio::test(flavor = "multi_thread")]
async fn those_who_wait_in_the_lobby_are_not_let_go() {
    let at = lily_server().await;
    let server = spawn_with(solo(), quick()).unwrap();
    let home = lily(&at);
    home.set_patience(2, 4);
    let door = GuestDoor::open(server.door(), home, 16, 15, false).unwrap();
    let online = door.host_with(HostOptions::default());
    let code = timeout(PATIENCE, online.online()).await.unwrap().unwrap();
    let waiting = friend(&at, code).await;
    let mut bob = waiting.enter(2, "Bob").await;
    let idle = friend(&at, code).await;
    assert_eq!(timeout(PATIENCE, idle.joining.ended()).await.unwrap(), Error::NotUsed);
    bob.watch(Duration::from_secs(8)).await;
    assert!(matches!(waiting.joining.status(), JoinStatus::Connected { .. }));
    bob.join(JoinMode::Auto).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn the_owner_of_a_dedicated_server_can_remove_guests() {
    let at = lily_server().await;
    let dir = tempfile::tempdir().unwrap();
    let save = dir.path().join("world.hearth");
    let mut server = Program::start(&save, &at.address("127.0.0.1").to_string(), &[]);
    let ask = |args: &[&str]| {
        let out = tokio::task::block_in_place(|| program(&save, args).output().unwrap());
        let text = String::from_utf8(if out.status.success() { out.stdout } else { out.stderr }).unwrap();
        (out.status.success(), text)
    };
    let code = server.code();
    let home = friend(&at, &code).await;
    let mut bob = home.enter(2, "Bob").await;
    bob.join(JoinMode::Auto).await;
    bob.watch(Duration::from_millis(500)).await;
    let (ok, list) = ask(&["--guests"]);
    assert!(ok && list.contains(&code) && list.contains("Bob, ruler of "), "{list}");
    let (ok, why) = ask(&["--remove-guest", "Cleo"]);
    assert!(!ok && why.contains("nobody called"), "{why}");
    // Eve goes by the number that stands before Bob in the list.
    let number = list.lines().last().unwrap().split(' ').next().unwrap().to_string();
    let other = friend(&at, &code).await;
    let _eve = other.enter(3, &number).await;
    // Whoever connects and says nothing holds up nobody.
    let real = std::fs::read_to_string(dir.path().join("world.hearth.control")).unwrap();
    let port: u16 = real.split(' ').next().unwrap().parse().unwrap();
    let silent: Vec<_> = (0..40)
        .map(|_| std::net::TcpStream::connect((LOCAL, port)).unwrap())
        .collect();
    let start = Instant::now();
    let (ok, done) = ask(&["--remove-guest", &number]);
    assert!(ok && done.contains("Removed Bob"), "{done}");
    assert!(start.elapsed() < Duration::from_secs(5), "{:?}", start.elapsed());
    drop(silent);
    assert!(matches!(other.joining.status(), JoinStatus::Connected { .. }));
    assert_eq!(timeout(PATIENCE, home.joining.ended()).await.unwrap(), Error::Kicked);

    // Those who have left are on the list too, and it is no way out.
    drop((_eve, other));
    let away = friend(&at, &code).await;
    let mut cleo = away.enter(4, "Cleo").await;
    cleo.join(JoinMode::Auto).await;
    cleo.watch(Duration::from_millis(500)).await;
    assert!(ask(&["--guests"]).1.contains("Cleo, ruler of "));
    drop((cleo, away));
    sleep(Duration::from_secs(1)).await;
    let (_, list) = ask(&["--guests"]);
    assert!(
        list.lines()
            .any(|l| l.contains("Cleo, ruler of ") && l.ends_with("(has left)")),
        "{list}"
    );
    let (ok, done) = ask(&["--remove-guest", "cleo"]);
    assert!(ok && done.contains("Removed Cleo"), "{done}");
    assert!(!ask(&["--guests"]).1.contains("Cleo"));
    let away = friend(&at, &code).await;
    let mut cleo = Client::connect(away.addr).await;
    cleo.sign_in(4, "Cleo", &away.host()).await;
    cleo.until(|_, m| matches!(m, ServerMsg::Goodbye { reason, .. } if hm_words::which(reason) == REMOVED))
        .await;

    let (ok, new) = ask(&["--new-code"]);
    assert!(ok && !new.contains(&code), "{new}");
    let new = server.code();
    assert_ne!(new, code);
    // For a moment the old one is still known, while those who came with it hear the goodbye. It lets nobody in.
    while let why = try_to_join(&at, &code).await.err()
        && why != Some(Error::CodeNotFound)
    {
        assert_eq!(why, Some(Error::HostNotOpen));
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let home = friend(&at, &new).await;
    let (ok, list) = ask(&["--guests"]);
    assert!(ok && list.contains("still arriving"), "{list}");
    drop(home);

    // Only those who can read the file next to the save may ask.
    let control = dir.path().join("world.hearth.control");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(control.metadata().unwrap().permissions().mode() & 0o777, 0o600);
    }
    let real = std::fs::read_to_string(&control).unwrap();
    std::fs::write(&control, format!("{} wrong", real.split(' ').next().unwrap())).unwrap();
    assert!(!ask(&["--new-code"]).0);
    drop(server.child);
    let (ok, why) = ask(&["--guests"]);
    assert!(!ok && why.contains("does not answer"), "{why}");
    let _ = std::fs::remove_file(control);
    assert!(
        ask(&["--guests"])
            .1
            .contains("no server that can be joined with a code")
    );
}
