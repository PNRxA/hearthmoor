use crate::*;
use hm_content::*;
use serde::{Deserialize, Serialize};

/// How a player wants to enter the world.
#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum JoinMode {
    /// Return to the civ this token ruled before; otherwise found a new one or, in a full world, take over an AI civ.
    #[default]
    Auto,
    /// Found a new civ even if an old one is waiting.
    NewCiv,
    /// Take over a living AI civ.
    TakeOver(CivId),
    /// Ask to rule alongside the humans of this civ. They must accept.
    CoRule(CivId),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Hello {
    pub version: u32,
    /// Random secret the client keeps; proves identity when reconnecting. Never logged.
    /// In answer to a [`ServerMsg::Challenge`] it is a public key instead, and `signature` is the proof.
    pub token: [u8; 32],
    pub name: String,
    pub culture: Culture,
    /// In plain words. Never in answer to a [`ServerMsg::Challenge`], see `watchword`.
    pub password: Option<String>,
    /// Ed25519, of [`oath`].
    pub signature: Option<Vec<u8>>,
    /// Shows in answer to a [`ServerMsg::Challenge`] that we know the password, without telling it. HMAC-SHA256, of [`watchword`].
    pub watchword: Option<Vec<u8>>,
}

/// What somebody who joins with a code signs to show that a seat is theirs. `host` is the public key of the host as their
/// own computer has found it, and that is what keeps anybody in between from passing the challenge of another world on to
/// them: be it a dishonest host or whoever hands out the codes, they have another key, so what is signed for them is worth
/// nothing anywhere else. Every part has a fixed length, so there is only one way to read it.
pub fn oath(world: &[u8; 32], nonce: &[u8; 32], host: &[u8; 32]) -> Vec<u8> {
    words(b"hearthmoor guest seat 1\0", &[world, nonce, host])
}

/// The same for the password of the world. The key is made slowly from the password, so that whoever is in between cannot
/// simply try all short ones.
pub fn watchword(world: &[u8; 32], nonce: &[u8; 32], host: &[u8; 32]) -> Vec<u8> {
    words(b"hearthmoor watchword 1\0", &[world, nonce, host])
}

/// What a world signs to show guests that it is the one it says. Only its save holds the key to that. Good for one host only,
/// whose own key nobody else has, so it need not be made anew for every guest.
pub fn deed(world: &[u8; 32], host: &[u8; 32]) -> Vec<u8> {
    words(b"hearthmoor world 1\0", &[world, host])
}

fn words(purpose: &[u8], parts: &[&[u8; 32]]) -> Vec<u8> {
    let mut all = [purpose, &crate::PROTOCOL_VERSION.to_le_bytes()].concat();
    parts.iter().for_each(|p| all.extend(*p));
    all
}

impl std::fmt::Debug for Hello {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Hello")
            .field("version", &self.version)
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

/// Those who join with a code hear a `Challenge` before anything else, and their `Hello` answers it.
/// Connection order: client `Hello` -> server `Lobby` (or `Refused`) -> client `Join`
/// -> server `Welcome`, then a stream of updates.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ClientMsg {
    Hello(Hello),
    Join(JoinMode),
    /// `seq` comes back in `ServerMsg::CommandResult`.
    Command {
        seq: u32,
        command: Command,
    },
    Chat {
        channel: ChatChannel,
        text: String,
    },
    /// Flash a marker for co-rulers and allies.
    PingMap {
        at: Pos,
    },
    /// Accept or refuse someone asking to co-rule.
    AnswerCoRule {
        player: PlayerId,
        accept: bool,
    },
    /// Who lives in a house, or how somebody is doing. Answered with [`ServerMsg::Places`] or [`ServerMsg::Person`].
    Folk(FolkQuery),
    /// Solo or host-only: 0 pauses, 1..=3 are speeds, [`HALF_SPEED`] is half of 1.
    SetSpeed(u8),
    /// Cursor position for co-rulers, a few times a second.
    Cursor {
        at: Pos,
    },
    Ping {
        nonce: u32,
    },
    /// One part of one of the packs in the [`Lobby`]. Answered with [`ServerMsg::PackPart`].
    WantPack {
        pack: u8,
        part: u16,
    },
    /// Leave politely; the steward takes over at once.
    Leave,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChatChannel {
    World,
    Allies,
    Civ,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lobby {
    pub server_name: String,
    pub players: u32,
    pub max_players: u32,
    pub year: u32,
    pub season: Season,
    pub civs: Vec<LobbyCiv>,
    /// The civ this token would resume with `JoinMode::Auto`.
    pub yours: Option<CivId>,
    /// What everybody here is playing, unless it is an ordinary world.
    pub scenario: Option<(Scenario, Stage)>,
    /// The map by its name, if somebody drew it.
    pub map: Option<String>,
    /// What this world needs beyond the game itself. Without it nothing after `Welcome` can be understood.
    pub packs: Vec<PackInfo>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LobbyCiv {
    pub id: CivId,
    pub name: String,
    pub culture: Culture,
    pub color: u8,
    pub ruler: Ruler,
    pub rulers: Vec<String>,
    pub age: Age,
    pub score: u32,
    pub population: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ServerMsg {
    Refused {
        reason: String,
    },
    Lobby(Lobby),
    PackPart {
        pack: u8,
        part: u16,
        bytes: Vec<u8>,
    },
    /// Waiting for the rulers of a civ to accept a co-rule request.
    CoRulePending {
        civ: CivId,
    },
    Welcome {
        player: PlayerId,
        civ: CivId,
        map_w: u16,
        map_h: u16,
        /// Where to put the camera.
        start: TilePos,
        /// May this player change speed and pause?
        host: bool,
        /// True when returning to an existing civ.
        resumed: bool,
    },
    /// Tiles the civ has learned about or that changed in view. Row-major `(index, tile)`, index = y * map_w + x.
    Tiles(Vec<(u32, Tile)>),
    /// Complete visibility grid, row-major, run-length encoded with [`pack_sight`]. Sent when it changes.
    Sight(Vec<u8>),
    /// Entity changes since the last update. Removed means destroyed or out of sight;
    /// buildings that merely leave sight are *not* removed.
    Entities {
        tick: u64,
        buildings: Vec<BuildingView>,
        buildings_gone: Vec<BuildingId>,
        units: Vec<UnitView>,
        units_gone: Vec<UnitId>,
        pois: Vec<PoiView>,
        pois_gone: Vec<PoiId>,
    },
    Own(Box<OwnCiv>),
    Civs(Vec<CivPublic>),
    Chronicle(Box<ChronicleView>),
    World(WorldInfo),
    /// Dangers, herds and legends. Sent when something about them changes.
    Nature(Box<NatureView>),
    /// Our notables, stones and gazettes. Sent when something about them changes.
    Folk(Box<FolkView>),
    /// Our heroes, relics and expeditions. Sent when something about them changes.
    Heroes(Box<HeroesView>),
    /// Everybody on the road that we can see. Sent whenever one of them takes a turn.
    Parties(Vec<PartyView>),
    Places(Vec<PlaceView>),
    /// `None` if they are gone, or not for us to know about.
    Person {
        id: PersonId,
        person: Option<Box<PersonView>>,
    },
    /// Gold per unit, indexed by `Resource::index()`, and the last day's prices for sparklines.
    Market {
        prices: Vec<f32>,
        history: Vec<Vec<f32>>,
    },
    Notices(Vec<Notice>),
    Fx(Vec<Fx>),
    CommandResult {
        seq: u32,
        result: Result<(), CommandError>,
    },
    Chat {
        from: String,
        color: u8,
        channel: ChatChannel,
        text: String,
    },
    MapPing {
        from: String,
        color: u8,
        at: Pos,
    },
    /// Someone wants to rule alongside you.
    CoRuleRequest {
        player: PlayerId,
        name: String,
    },
    /// Cursors of the other rulers of your civ.
    Cursors(Vec<(PlayerId, String, Pos)>),
    PlayerList(Vec<PlayerInfo>),
    Pong {
        nonce: u32,
    },
    /// The server is hanging up.
    Goodbye {
        reason: String,
        /// It expects to be back shortly, so keep trying. False when returning would be pointless or unwelcome.
        back_soon: bool,
    },
    /// Who are you? Only for those who join with a code, and before their `Hello`.
    Challenge {
        /// The same for as long as this world exists: its public key.
        world: [u8; 32],
        nonce: [u8; 32],
        /// Ed25519, of [`deed`]. Without it anybody could claim to be a world they have heard of, and find out who plays there.
        deed: Vec<u8>,
        /// The code will still be good another day.
        lasting: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlayerInfo {
    pub id: PlayerId,
    pub name: String,
    pub civ: Option<CivId>,
    pub ping_ms: u16,
    pub host: bool,
}
