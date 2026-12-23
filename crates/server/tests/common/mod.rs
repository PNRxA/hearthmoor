//! A minimal client with a mirror of what the server told it. Shared by the tests and the bots.
#![allow(dead_code)]

use futures_util::{SinkExt, StreamExt};
use hm_content::Culture;
use hm_protocol::*;
use hm_server::{patient::Patient, proof::Watchword, *};
use ring::signature::{Ed25519KeyPair, KeyPair};
use std::{
    collections::{BTreeMap, HashMap},
    net::SocketAddr,
    time::Duration,
};
use tokio::{net::TcpStream, time::timeout};
use tokio_tungstenite::{
    WebSocketStream, client_async_with_config,
    tungstenite::{Message, client::IntoClientRequest},
};

const PATIENCE: Duration = Duration::from_secs(20);

pub struct Client {
    pub ws: WebSocketStream<Patient<TcpStream>>,
    pub me: PlayerId,
    pub civ: CivId,
    pub size: (u16, u16),
    pub start: TilePos,
    pub host: bool,
    pub resumed: bool,
    pub tiles: BTreeMap<u32, Tile>,
    pub sight: Vec<Sight>,
    pub buildings: HashMap<BuildingId, BuildingView>,
    pub units: HashMap<UnitId, UnitView>,
    pub own: Option<OwnCiv>,
    pub civs: Vec<CivPublic>,
    pub chronicle: Option<ChronicleView>,
    pub folk: Option<FolkView>,
    pub world: WorldInfo,
    pub players: Vec<PlayerInfo>,
    pub lobby: Option<Lobby>,
    pub notices: Vec<String>,
    /// Payload bytes received, by message type.
    pub received: BTreeMap<&'static str, u64>,
    /// Lets everyone share the throne.
    pub agreeable: bool,
    seq: u32,
}

pub fn token(n: u8) -> [u8; 32] {
    [n; 32]
}

pub fn hello(n: u8, name: &str) -> Hello {
    Hello {
        version: PROTOCOL_VERSION,
        token: token(n),
        name: name.into(),
        culture: Culture::Aldermoor,
        password: None,
        signature: None,
        watchword: None,
    }
}

/// A small world on a free port.
pub fn config() -> ServerConfig {
    ServerConfig {
        bind: ([127, 0, 0, 1], 0).into(),
        name: "Test".into(),
        sim: SimConfig {
            seed: 7,
            width: 192,
            height: 192,
            ai_civs: 2,
            ..SimConfig::default()
        },
        ..ServerConfig::default()
    }
}

pub fn quick() -> Tuning {
    Tuning {
        grace: Duration::from_millis(600),
        refusal_delay: Duration::from_millis(10),
        ping_interval: Duration::from_millis(300),
        // Everyone in the tests comes from the same address.
        connections_per_ip: 1000,
        claims_per_ip: 1000,
        co_rule_cooldown: Duration::ZERO,
        ..Tuning::default()
    }
}

impl Client {
    /// Connects without saying anything.
    pub async fn connect(addr: SocketAddr) -> Self {
        Self::connect_as(addr, None).await.expect("connect")
    }

    /// The same, claiming to come from another address, as a proxy would. `None` if the server hangs up.
    pub async fn connect_as(addr: SocketAddr, forwarded_for: Option<&str>) -> Option<Self> {
        Self::over(TcpStream::connect(addr).await.ok()?, addr, forwarded_for).await
    }

    pub async fn over(stream: TcpStream, addr: SocketAddr, forwarded_for: Option<&str>) -> Option<Self> {
        stream.set_nodelay(true).unwrap();
        let mut request = format!("ws://{addr}/").into_client_request().unwrap();
        if let Some(ip) = forwarded_for {
            request.headers_mut().insert("X-Forwarded-For", ip.parse().unwrap());
        }
        let (ws, _) = client_async_with_config(request, Patient::new(stream), None)
            .await
            .ok()?;
        Some(Self {
            ws,
            me: PlayerId(0),
            civ: CivId(0),
            size: (0, 0),
            start: TilePos::default(),
            host: false,
            resumed: false,
            tiles: BTreeMap::new(),
            sight: vec![],
            buildings: HashMap::new(),
            units: HashMap::new(),
            own: None,
            civs: vec![],
            chronicle: None,
            folk: None,
            world: WorldInfo::default(),
            players: vec![],
            lobby: None,
            notices: vec![],
            received: BTreeMap::new(),
            agreeable: false,
            seq: 0,
        })
    }

    /// Answers the question that guests are asked, as somebody who has found this host.
    pub async fn sign_in(&mut self, n: u8, name: &str, host: &[u8; 32]) {
        self.sign_in_with(n, name, host, None).await;
    }

    pub async fn sign_in_with(&mut self, n: u8, name: &str, host: &[u8; 32], password: Option<&str>) {
        let Some(ServerMsg::Challenge { world, nonce, .. }) = self.next().await else {
            panic!("guests are asked who they are");
        };
        let said = |p| Watchword::new(p, &world).say(&watchword(&world, &nonce, host));
        let pair = Ed25519KeyPair::from_seed_unchecked(&token(n)).unwrap();
        let hello = Hello {
            token: pair.public_key().as_ref().try_into().unwrap(),
            signature: Some(pair.sign(&oath(&world, &nonce, host)).as_ref().to_vec()),
            watchword: password.map(said),
            ..hello(n, name)
        };
        self.send(ClientMsg::Hello(hello)).await;
    }

    /// Comes in with a code, as far as the lobby.
    pub async fn guest(addr: SocketAddr, n: u8, name: &str, host: &[u8; 32]) -> Self {
        let mut c = Self::connect(addr).await;
        c.sign_in(n, name, host).await;
        c.until(|c, _| c.lobby.is_some()).await;
        c
    }

    /// Connects and waits for the lobby.
    pub async fn lobby(addr: SocketAddr, hello: Hello) -> Self {
        let mut c = Self::connect(addr).await;
        c.send(ClientMsg::Hello(hello)).await;
        c.until(|c, _| c.lobby.is_some()).await;
        c
    }

    /// All the way into the world, until the own civ and its surroundings are known.
    pub async fn play(addr: SocketAddr, n: u8, name: &str, mode: JoinMode) -> Self {
        let mut c = Self::lobby(addr, hello(n, name)).await;
        c.join(mode).await;
        c
    }

    pub async fn join(&mut self, mode: JoinMode) {
        self.send(ClientMsg::Join(mode)).await;
        self.until(|c, _| c.own.is_some() && !c.tiles.is_empty() && !c.buildings.is_empty())
            .await;
    }

    /// Finds some realm to rule: a new one, one led by the computer, or a shared one.
    pub async fn join_anywhere(&mut self) {
        for _ in 0..5 {
            let civs = self.lobby.as_ref().expect("in the lobby").civs.clone();
            let led_by = |r: Ruler| civs.iter().filter(move |c| c.ruler == r).map(|c| c.id);
            let modes = std::iter::once(JoinMode::Auto)
                .chain(led_by(Ruler::Ai).map(JoinMode::TakeOver))
                .chain(led_by(Ruler::Human).map(JoinMode::CoRule));
            for mode in modes {
                self.send(ClientMsg::Join(mode)).await;
                let mut refused = false;
                self.until(|c, m| {
                    refused = matches!(m, ServerMsg::Refused { .. });
                    refused || c.own.is_some() && !c.tiles.is_empty() && !c.buildings.is_empty()
                })
                .await;
                if !refused {
                    return;
                }
                // Joining is rate limited.
                tokio::time::sleep(Duration::from_millis(500)).await;
            }
        }
        panic!("no room anywhere");
    }

    pub async fn send(&mut self, msg: ClientMsg) {
        let _ = self.ws.send(Message::Binary(encode(&msg).into())).await;
    }

    pub async fn order(&mut self, command: Command) -> Result<(), CommandError> {
        self.seq += 1;
        let seq = self.seq;
        self.send(ClientMsg::Command { seq, command }).await;
        loop {
            if let ServerMsg::CommandResult { seq: s, result } = self.recv().await
                && s == seq
            {
                return result;
            }
        }
    }

    /// Who is to be found somewhere. Asks again until somebody is.
    pub async fn who_is_at(&mut self, place: BuildingId) -> Vec<PasserBy> {
        loop {
            self.send(ClientMsg::Folk(FolkQuery::Places(vec![place]))).await;
            let answer = self.until(|_, m| matches!(m, ServerMsg::Places(_))).await;
            if let ServerMsg::Places(p) = answer
                && let Some(p) = p.into_iter().find(|p| !p.people.is_empty())
            {
                return p.people;
            }
            self.watch(Duration::from_millis(300)).await;
        }
    }

    pub async fn ask_about(&mut self, who: PersonId) -> Option<PersonView> {
        self.send(ClientMsg::Folk(FolkQuery::Person(who))).await;
        let answer = self
            .until(|_, m| matches!(m, ServerMsg::Person { id, .. } if *id == who))
            .await;
        match answer {
            ServerMsg::Person { person, .. } => person.map(|p| *p),
            _ => unreachable!(),
        }
    }

    /// Next message, applied to the mirror. `None` once the connection is over.
    pub async fn next(&mut self) -> Option<ServerMsg> {
        loop {
            match timeout(PATIENCE, self.ws.next()).await.expect("server went quiet") {
                Some(Ok(Message::Binary(b))) => {
                    assert!(b.len() <= MAX_SERVER_FRAME);
                    let msg = decode::<ServerMsg>(&b).expect("valid message");
                    let mut bounded = msg.clone();
                    bound(&mut bounded);
                    assert!(encode(&bounded)[..] == b[..], "clients would cut this: {msg:?}");
                    *self.received.entry(kind(&msg)).or_default() += b.len() as u64;
                    self.apply(&msg);
                    if let (ServerMsg::CoRuleRequest { player, .. }, true) = (&msg, self.agreeable) {
                        self.send(ClientMsg::AnswerCoRule {
                            player: *player,
                            accept: true,
                        })
                        .await;
                    }
                    return Some(msg);
                }
                Some(Ok(Message::Close(_)) | Err(_)) | None => return None,
                Some(Ok(_)) => {}
            }
        }
    }

    pub async fn recv(&mut self) -> ServerMsg {
        self.next().await.expect("connection closed")
    }

    pub async fn until(&mut self, mut done: impl FnMut(&Self, &ServerMsg) -> bool) -> ServerMsg {
        let wait = async {
            loop {
                let m = self.recv().await;
                if done(self, &m) {
                    return m;
                }
            }
        };
        timeout(PATIENCE, wait).await.expect("expected message never came")
    }

    pub async fn refused(&mut self) -> String {
        match self.until(|_, m| matches!(m, ServerMsg::Refused { .. })).await {
            ServerMsg::Refused { reason } => hm_words::english(&reason),
            _ => unreachable!(),
        }
    }

    /// Keeps receiving for a while.
    pub async fn watch(&mut self, time: Duration) {
        let _ = timeout(time, async { while self.next().await.is_some() {} }).await;
    }

    pub fn ruler_of(&self, civ: CivId) -> Option<(Ruler, Vec<String>)> {
        self.civs
            .iter()
            .find(|c| c.id == civ)
            .map(|c| (c.ruler, c.rulers.clone()))
    }

    fn apply(&mut self, msg: &ServerMsg) {
        match msg.clone() {
            ServerMsg::Welcome {
                player,
                civ,
                map_w,
                map_h,
                start,
                host,
                resumed,
            } => {
                (self.me, self.civ, self.size, self.start) = (player, civ, (map_w, map_h), start);
                (self.host, self.resumed) = (host, resumed);
                self.tiles.clear();
                self.buildings.clear();
                self.units.clear();
                self.own = None;
            }
            ServerMsg::Lobby(l) => self.lobby = Some(l),
            ServerMsg::Tiles(t) => self.tiles.extend(t),
            ServerMsg::Sight(s) => self.sight = unpack_sight(&s, self.size.0 as usize * self.size.1 as usize),
            ServerMsg::Entities {
                buildings,
                buildings_gone,
                units,
                units_gone,
                ..
            } => {
                self.buildings.retain(|id, _| !buildings_gone.contains(id));
                self.units.retain(|id, _| !units_gone.contains(id));
                self.buildings.extend(buildings.into_iter().map(|b| (b.id, b)));
                self.units.extend(units.into_iter().map(|u| (u.id, u)));
            }
            ServerMsg::Own(o) => self.own = Some(*o),
            ServerMsg::Civs(c) => self.civs = c,
            ServerMsg::Chronicle(c) => self.chronicle = Some(*c),
            ServerMsg::Folk(f) => self.folk = Some(*f),
            ServerMsg::World(w) => self.world = w,
            ServerMsg::PlayerList(p) => self.players = p,
            ServerMsg::Notices(n) => self.notices.extend(n.into_iter().map(|n| hm_words::english(&n.text))),
            _ => {}
        }
    }
}

fn kind(msg: &ServerMsg) -> &'static str {
    match msg {
        ServerMsg::Tiles(_) => "tiles",
        ServerMsg::Sight(_) => "sight",
        ServerMsg::Entities { .. } => "entities",
        ServerMsg::Own(_) => "own",
        ServerMsg::Civs(_) => "civs",
        ServerMsg::Market { .. } => "market",
        _ => "other",
    }
}
