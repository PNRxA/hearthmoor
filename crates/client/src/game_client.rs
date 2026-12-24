//! The `GameClient` node: everything GDScript can ask or tell the game. See `docs/ARCHITECTURE.md`.

use crate::{
    address::Address,
    catalog,
    dict::{self, shown},
    files, lan,
    mirror::{Mirror, SharedMirror, is_planned, mirror},
    net::{Event, Link, Session, Target, open_to_friends},
    online::{self, Desk, Invitation, News, route_id},
    order, packs,
    view::Wardrobe,
    workshop,
};
use godot::{
    classes::{INode, ImageTexture, Node, ProjectSettings, node::ProcessMode},
    prelude::*,
};
use hm_content::{Resource, *};
use hm_mods::{Look, Looks};
use hm_protocol::*;
use hm_server::{
    Door, ServerConfig,
    online::{Error, HostStatus, NotRemoved},
};
use hm_sim::SimConfig;
use hm_words::{known, mark, say};
use lilypad::JoinStatus;
use std::{
    collections::{HashMap, VecDeque},
    net::{Ipv4Addr, SocketAddr},
    path::PathBuf,
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

/// `own_updated` and its siblings fire at most this often each.
const UPDATE_PERIOD: Duration = Duration::from_millis(200);
const CURSOR_PERIOD: Duration = Duration::from_millis(200);
const AUTOSAVE_SECS: u32 = 60;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum State {
    #[default]
    Offline,
    Connecting,
    Lobby,
    Joining,
    Playing,
}

impl State {
    fn id(self) -> &'static str {
        match self {
            State::Offline => "offline",
            State::Connecting => "connecting",
            State::Lobby => "lobby",
            State::Joining => "joining",
            State::Playing => "playing",
        }
    }
}

/// The server may be a stranger's. What comes faster than this waits for the next frame.
const FRAME_TIME: Duration = Duration::from_millis(50);
const FRAME_SIGNALS: usize = 256;
const TOO_MUCH: &str = mark!("This server sent more than any world can hold, so your game has left it.");
/// Notices, chats and the like of each kind that are shown in one frame, the latest.
const FRAME_NEWS: usize = 40;

/// Signals waiting for the end of the frame, when nothing is borrowed and handlers may call us back.
enum Out {
    State(State),
    Failed(String),
    Lobby,
    /// Another book is open.
    Book,
    CoRulePending(CivId),
    Notice(Notice),
    CommandFailed(u32, &'static str, String),
    Chat(String, u8, ChatChannel, String),
    CoRuleRequest(PlayerId, String),
    MapPing(String, u8, Pos),
    Fx(Fx),
    Dilemma(Dilemma),
    Age(Age),
    Tech(Tech),
    Era(u32),
    Person(PersonId),
}

#[derive(Clone, Copy)]
enum Topic {
    Own,
    Civs,
    World,
    Market,
    Players,
    Chronicle,
    Nature,
    Heroes,
    Parties,
    Folk,
}

impl Out {
    /// What may be left out if there is too much of its kind: which kind, and how many of the latest are enough.
    fn enough(&self) -> Option<(usize, usize)> {
        match self {
            Out::Notice(_) => Some((0, FRAME_NEWS)),
            Out::Chat(..) => Some((1, FRAME_NEWS)),
            Out::MapPing(..) => Some((2, FRAME_NEWS)),
            Out::CoRuleRequest(..) => Some((3, FRAME_NEWS)),
            Out::Fx(_) => Some((4, FX_PER_FRAME)),
            // Handlers only look at the latest.
            Out::Person(_) => Some((5, 8)),
            Out::Lobby => Some((6, 1)),
            Out::CoRulePending(_) => Some((7, 1)),
            // Each opens a window, or has music played.
            Out::Failed(_) => Some((8, 1)),
            Out::Era(_) => Some((9, 1)),
            Out::Age(_) => Some((10, 1)),
            Out::Dilemma(_) => Some((11, 1)),
            Out::Tech(_) => Some((12, 4)),
            // The last one is where we are. The game makes the others itself, from what we have asked of it.
            Out::State(_) => Some((13, 8)),
            Out::Book | Out::CommandFailed(..) => None,
        }
    }

    /// Leaves out the oldest of each kind that there is too much of.
    fn thin(all: &mut VecDeque<Self>) {
        let mut seen = [0; 14];
        let mut keep = Vec::with_capacity(all.len());
        for out in all.iter().rev() {
            keep.push(out.enough().is_none_or(|(kind, most)| {
                seen[kind] += 1;
                seen[kind] <= most
            }));
        }
        all.retain(|_| keep.pop().unwrap_or(true));
    }

    /// What handlers of this signal look at, which must have been announced before it.
    fn about(&self) -> Option<Topic> {
        match self {
            Out::Dilemma(_) | Out::Tech(_) => Some(Topic::Own),
            Out::Age(_) => Some(Topic::Civs),
            Out::Era(_) => Some(Topic::Chronicle),
            Out::Person(_) => Some(Topic::Folk),
            _ => None,
        }
    }
}

/// An `*_updated` signal that is sent when due rather than for every message.
#[derive(Clone, Copy, Default)]
struct Update {
    pending: bool,
    sent: Option<Instant>,
}

/// The parts of our realm whose changes are announced. `None` until first heard of after joining.
#[derive(Default)]
struct Known {
    techs: Option<Vec<Tech>>,
    age: Option<Age>,
    /// Outer `None`: not heard yet. Inner: no dilemma is open.
    dilemma: Option<Option<Dilemma>>,
    era: Option<u32>,
}

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct GameClient {
    base: Base<Node>,
    #[init(val = mirror())]
    mirror: SharedMirror,
    state: State,
    link: Option<Link>,
    #[init(val = String::from("Ruler"))]
    name: String,
    #[init(val = Culture::Aldermoor)]
    culture: Culture,
    host: bool,
    /// Of our own server, when we run one.
    door: Option<Door>,
    /// Where friends can reach it.
    open_at: Option<SocketAddr>,
    /// Hosting with a code, and joining with one.
    desk: Desk,
    /// How we got into somebody else's world with a code.
    invitation: Option<Arc<Invitation>>,
    /// Go online as soon as our own world is there, and whether to hide our address.
    go_online: Option<bool>,
    /// What has become of the code we joined with, see `code_state`.
    code_state: &'static str,
    /// Why we are reconnecting.
    dropped: String,
    lobby: Option<Lobby>,
    players: Vec<PlayerInfo>,
    prices: Vec<f32>,
    price_history: Vec<Vec<f32>>,
    known: Known,
    last_seq: u32,
    /// Commands without an answer yet.
    in_flight: HashMap<u32, &'static str>,
    signals_out: VecDeque<Out>,
    updates: [Update; 10],
    cursor_sent: Option<Instant>,
    /// With the language it is written in.
    catalog: Option<(String, VarDictionary)>,
    /// How everything looks that a mod has added.
    pub(crate) looks: Rc<Looks>,
    /// What is still being fetched from the server.
    fetching: Option<packs::Progress>,
    /// What `WorldView` wears.
    pub(crate) wardrobe: Wardrobe,
}

#[godot_api]
impl INode for GameClient {
    fn ready(&mut self) {
        // The world goes on while the scene tree is paused.
        self.base_mut().set_process_mode(ProcessMode::ALWAYS);
    }

    fn process(&mut self, _delta: f64) {
        let mut me = self.to_gd().upcast::<Node>();
        self.wardrobe.work(&mut me);
        self.receive();
        self.tell_online_news();
        self.send_orders();
        let _span = crate::view::perf::span("signals");
        self.emit_signals();
    }

    fn exit_tree(&mut self) {
        // Quitting: do not let the process end before the goodbye is out and the world is saved.
        if let Some(link) = self.link.take() {
            link.close();
        }
        self.reset(State::Offline);
        // Last, so that everybody has heard the goodbye by now.
        self.desk.shut_down();
    }
}

#[godot_api]
impl GameClient {
    #[signal]
    fn state_changed(state: GString);
    #[signal]
    fn connection_failed(reason: GString);
    #[signal]
    fn lobby_received(lobby: VarDictionary);
    /// The rules have changed: the catalogue has other things in it now, because of mods or a scenario somebody made.
    #[signal]
    fn book_changed();
    #[signal]
    fn co_rule_pending(civ: i64);
    #[signal]
    fn own_updated();
    #[signal]
    fn civs_updated();
    #[signal]
    fn world_updated();
    #[signal]
    fn market_updated();
    #[signal]
    fn players_updated();
    #[signal]
    fn notice(kind: GString, text: GString, tile: Vector2i, which: GString);
    #[signal]
    fn command_failed(seq: i64, name: GString, reason: GString);
    #[signal]
    fn chat_received(from: GString, color: i64, channel: GString, text: GString);
    #[signal]
    fn co_rule_request(player: i64, name: GString);
    #[signal]
    fn map_ping(from: GString, color: i64, at: Vector2);
    #[signal]
    fn fx(name: GString, at: Vector2, data: VarDictionary);
    #[signal]
    fn dilemma_received(id: GString);
    #[signal]
    fn age_reached(age_id: GString);
    #[signal]
    fn tech_completed(tech_id: GString);
    #[signal]
    fn chronicle_updated();
    #[signal]
    fn nature_updated();
    /// Heroes, relics or expeditions have changed.
    #[signal]
    fn heroes_updated();
    /// Somebody on the road has come into sight, turned a corner or gone.
    #[signal]
    fn parties_updated();
    /// An era has closed, and this one, counted from 1, has begun.
    #[signal]
    fn era_began(era: i64);
    /// Notables, stones, feuds or gazettes have changed.
    #[signal]
    fn folk_updated();
    /// Word has come of somebody who was asked about, or of who lives or works in a place: then `id` is -1.
    #[signal]
    fn person_updated(id: i64);

    // Coming and going

    #[func]
    fn connect_state(&self) -> GString {
        self.state.id().into()
    }

    #[func]
    fn start_solo(&mut self, save_name: GString, opts: VarDictionary) {
        self.leave();
        match self.solo_config(&save_name.to_string(), &opts) {
            Ok((config, open)) => {
                self.go_online = opts
                    .get("online")
                    .and_then(|v| v.try_to::<bool>().ok())
                    .filter(|on| *on);
                if self.go_online.is_some() {
                    self.go_online = Some(opts.get("hide_ip").is_some_and(|v| v.try_to::<bool>().unwrap_or(false)));
                }
                let config = Box::new(config);
                let lapse = opts.get("lapse").and_then(|v| v.try_to::<i64>().ok()).unwrap_or(1);
                let lapse = lapse.clamp(1, 50) as u32;
                self.open(Target::Solo { config, open, lapse }, None);
            }
            Err(reason) => self.fail(reason),
        }
    }

    #[func]
    fn connect_to(&mut self, address: GString, password: GString) {
        self.leave();
        let password = Some(password.to_string()).filter(|p| !p.is_empty());
        match Address::parse(&address.to_string()) {
            Ok(address) => self.open(Target::Remote(address), password),
            Err(reason) => self.fail(reason),
        }
    }

    /// Looks for the world with this code, which somebody has put online with `host_online`.
    #[func]
    fn join_code(&mut self, code: GString, password: GString, hide_ip: bool) {
        self.leave();
        let password = Some(password.to_string()).filter(|p| !p.is_empty());
        let mut wrong = false;
        let invitation = match files::identity(&user_path("identity")) {
            Ok(root) => self.desk.join(&code.to_string(), hide_ip, root).inspect_err(|e| {
                wrong = *e == online::said(&Error::BadCode);
            }),
            Err(e) => Err(say!(
                "Could not read or create your player identity: {why}",
                why = e.to_string()
            )),
        };
        match invitation {
            Ok(i) => self.open(Target::Code(Arc::new(i)), password),
            Err(reason) => {
                self.fail(reason);
                self.code_state = if wrong { "wrong" } else { "" };
            }
        }
    }

    /// Why nobody can play online in this build of the game, or "" if everything is ready for it.
    #[func]
    fn online_trouble(&self) -> GString {
        shown(&online::trouble())
    }

    /// Puts the world we are hosting online. Returns why that is not possible, or "": then see `online`.
    #[func]
    fn host_online(&mut self, hide_ip: bool) -> GString {
        let done = match &self.door {
            Some(door) => self.desk.host(door, hide_ip),
            None => Err(say!("Only a world of your own can go online")),
        };
        shown(&done.err().unwrap_or_default())
    }

    /// Takes our world offline. Guests with the code are cut off, and we play on.
    #[func]
    fn stop_online(&mut self) {
        self.desk.stop();
    }

    /// How hosting online is going: `{status, code, reason, open, hidden, guests}`. `hidden` says whether our address and those
    /// of the guests are kept from each other. A guest is `{id, players, route, ping_ms, gone}` with `{name, realm}` for each player,
    /// `realm` being "" at the door.
    /// `gone` is for those who have left lately and can still be removed.
    #[func]
    fn online(&self) -> VarDictionary {
        let Some(o) = self.desk.online() else {
            return dict::dict_of! { "status": "off", "code": "", "reason": "", "open": false, "hidden": false, "guests": dict::dicts([]) };
        };
        let (status, reason) = match o.status() {
            HostStatus::Starting => ("starting", String::new()),
            HostStatus::Online => ("online", String::new()),
            HostStatus::Retrying(e) => ("retrying", online::said_while_trying(&e)),
            HostStatus::Failed(e) => ("failed", online::said(&e)),
        };
        let guests = o.guests();
        let guests = guests.iter().map(|g| {
            let players = g.players.iter().map(|p| {
                dict::dict_of! { "name": p.name.as_str(), "realm": p.realm.clone().unwrap_or_default() }
            });
            dict::dict_of! {
                "id": g.id.to_string(),
                "players": dict::dicts(players),
                "route": route_id(g.route),
                "ping_ms": g.ping.as_millis() as i64,
                "gone": g.gone,
            }
        });
        dict::dict_of! {
            "status": status,
            "code": o.code().map(|c| c.to_string()).unwrap_or_default(),
            "reason": reason,
            "open": o.is_open(),
            "hidden": self.desk.is_hidden(),
            "guests": dict::dicts(guests),
        }
    }

    /// Whether anybody new may come in with the code.
    #[func]
    fn set_online_open(&mut self, open: bool) {
        if let Some(o) = self.desk.online() {
            o.set_open(open);
        }
    }

    /// Removes a guest, by their `id` in `online`, and changes the code so that they cannot come back. Returns `{removed, trouble}`:
    /// whether they are, and if the code could not be changed, or nobody was removed, why.
    #[func]
    fn remove_guest(&mut self, id: GString) -> VarDictionary {
        let id = id.to_string();
        let done = match self.desk.online() {
            None => Err(say!("Your world is not online any more, so nobody was removed.")),
            Some(o) => match o
                .guests()
                .into_iter()
                .find(|g| g.id.to_string() == id)
                .map(|g| o.ban(g.id))
            {
                Some(Ok(())) => Ok(String::new()),
                Some(Err(NotRemoved::SameCode(e))) => Ok(online::said(&e)),
                Some(Err(NotRemoved::Unknown)) | None => {
                    Err(say!("This guest is not on the list any more, so nobody was removed."))
                }
            },
        };
        let removed = done.is_ok();
        dict::dict_of! { "removed": removed, "trouble": done.unwrap_or_else(|e| e) }
    }

    /// How we are connected to the world we are in: `{way, code, host, host_hides, lasting, route, ping_ms}`. `way` is "own",
    /// "address", "code" or "". `host_hides` says that the host hides everyone's address, which is known before we connect to them.
    /// `route` is "direct", "relayed", or "" while it is not known.
    #[func]
    fn connection(&self) -> VarDictionary {
        let way = match (&self.link, &self.invitation, &self.door) {
            (None, ..) => "",
            (_, Some(_), _) => "code",
            (_, _, Some(_)) => "own",
            _ => "address",
        };
        let i = self.invitation.as_ref();
        let (route, ping) = match i.map(|i| i.status()) {
            Some(JoinStatus::Connected { route, ping, .. }) => (route_id(route), ping.as_millis() as i64),
            _ => ("", 0),
        };
        dict::dict_of! {
            "way": way,
            "code": i.map(|i| i.code()).unwrap_or_default(),
            "host": i.and_then(|i| i.host()).unwrap_or_default(),
            "host_hides": i.is_some_and(|i| i.host_hides()),
            "lasting": i.is_some_and(|i| i.is_lasting()),
            "route": route,
            "ping_ms": ping,
        }
    }

    /// Why it is no use to try the code again with which we joined last: "removed" if the host has shown us the door, "spent" if they
    /// have closed their world and get another code next time, "wrong" if it cannot be anybody's, or "" if it may still work.
    #[func]
    fn code_state(&self) -> GString {
        self.code_state.into()
    }

    /// The code in a text that somebody has sent, or "" if there is none.
    #[func]
    fn find_code(&self, text: GString) -> GString {
        GString::from(&online::find_code(&text.to_string()).unwrap_or_default())
    }

    #[func]
    fn set_profile(&mut self, name: GString, culture_id: GString) {
        let name = clip(&name.to_string(), MAX_NAME_LEN);
        self.name = if name.is_empty() {
            hm_words::told(&say!(in "name of a player who gave none"; "Ruler"))
        } else {
            name
        };
        match Culture::from_id(&culture_id.to_string()) {
            Some(culture) => self.culture = culture,
            None => godot_error!("set_profile: there is no culture \"{culture_id}\""),
        }
    }

    #[func]
    fn join(&mut self, mode: GString, civ_id: i64) {
        if self.state != State::Lobby {
            godot_error!("join: only possible in the lobby, not while {}", self.state.id());
            return;
        }
        let civ = u16::try_from(civ_id).map(CivId);
        let mode = match (mode.to_string().as_str(), civ) {
            ("auto", _) => JoinMode::Auto,
            ("new", _) => JoinMode::NewCiv,
            ("take_over", Ok(civ)) => JoinMode::TakeOver(civ),
            ("co_rule", Ok(civ)) => JoinMode::CoRule(civ),
            _ => {
                godot_error!("join: cannot join as \"{mode}\" with civ {civ_id}");
                return;
            }
        };
        self.send(ClientMsg::Join(mode));
        self.set_state(State::Joining);
    }

    #[func]
    fn leave(&mut self) {
        // For solo games this waits until the world is saved.
        self.link = None;
        if self.state != State::Offline {
            self.signals_out.clear();
            self.reset(State::Offline);
            self.signals_out.push_back(Out::State(State::Offline));
        }
    }

    #[func]
    fn list_saves(&self) -> Array<VarDictionary> {
        let saves = files::list_saves(&saves_dir());
        dict::dicts(
            saves
                .iter()
                .map(|(name, modified)| dict::dict_of! { "name": *name, "modified": *modified }),
        )
    }

    /// Whether a world of this name exists, or one that would be kept in the same file.
    #[func]
    fn save_exists(&self, name: GString) -> bool {
        files::save_path(&saves_dir(), &name.to_string()).exists()
    }

    #[func]
    fn delete_save(&mut self, name: GString) {
        if let Err(e) = files::delete_save(&saves_dir(), &name.to_string()) {
            godot_error!("delete_save: could not delete \"{name}\": {e}");
        }
    }

    #[func]
    fn host_address(&self) -> GString {
        let Some(open_at) = self.open_at else {
            return GString::new();
        };
        let ip = lan::address().unwrap_or(Ipv4Addr::LOCALHOST.into());
        GString::from(&SocketAddr::new(ip, open_at.port()).to_string())
    }

    /// Lets friends join the solo game we are playing, without interrupting it. Returns the address they type in,
    /// or "" if this is not our own world or it cannot be opened, which `notice` explains.
    #[func]
    fn open_to_friends(&mut self) -> GString {
        if let (None, Some(door)) = (self.open_at, &self.door) {
            match open_to_friends(door) {
                Ok(at) => self.open_at = Some(at),
                Err(text) => self.signals_out.push_back(Out::Notice(Notice {
                    kind: NoticeKind::Warning,
                    text,
                    at: None,
                })),
            }
        }
        self.host_address()
    }

    /// Mods on their way from the server: `{name, got, of}` in bytes. Empty when nothing is being fetched.
    #[func]
    fn fetching(&self) -> VarDictionary {
        let f = self.fetching.as_ref();
        f.map(|f| dict::dict_of! { "name": f.name, "got": f.got, "of": f.of })
            .unwrap_or_default()
    }

    /// Whether friends can join the world we are hosting.
    #[func]
    fn is_open(&self) -> bool {
        self.open_at.is_some()
    }

    /// Whether this world runs inside our own game, so that `open_to_friends` can work.
    #[func]
    fn is_hosting(&self) -> bool {
        self.door.is_some()
    }

    /// While reconnecting: what happened to the connection.
    #[func]
    fn reconnect_reason(&self) -> GString {
        shown(&self.dropped)
    }

    #[func]
    fn is_host(&self) -> bool {
        self.host
    }

    // Orders

    #[func]
    fn command(&mut self, name: GString, args: VarDictionary) -> i64 {
        match order::parse(&name.to_string(), &args) {
            Ok(command) => self.order(command).into(),
            Err(reason) => {
                godot_error!("command \"{name}\": {reason}");
                -1
            }
        }
    }

    #[func]
    fn chat(&mut self, channel: GString, text: GString) {
        let channel = match channel.to_string().as_str() {
            "world" => ChatChannel::World,
            "allies" => ChatChannel::Allies,
            "civ" => ChatChannel::Civ,
            _ => {
                godot_error!("chat: there is no channel \"{channel}\"");
                return;
            }
        };
        let text = clip(&text.to_string(), MAX_CHAT_LEN);
        if !text.is_empty() {
            self.send_playing(ClientMsg::Chat { channel, text });
        }
    }

    #[func]
    fn ping_map(&mut self, at: Vector2) {
        if at.is_finite() {
            self.send_playing(ClientMsg::PingMap {
                at: Pos::new(at.x, at.y),
            });
        }
    }

    #[func]
    fn set_speed(&mut self, n: i64) {
        self.send_playing(ClientMsg::SetSpeed(n.clamp(0, i64::from(HALF_SPEED)) as u8));
    }

    #[func]
    fn answer_co_rule(&mut self, player: i64, accept: bool) {
        match player.try_into().map(PlayerId) {
            Ok(player) => self.send_playing(ClientMsg::AnswerCoRule { player, accept }),
            Err(_) => godot_error!("answer_co_rule: {player} is not a player id"),
        }
    }

    // What we know

    #[func]
    fn own(&self) -> VarDictionary {
        dict::own(&self.mirror.borrow().own)
    }

    #[func]
    fn civs(&self) -> Array<VarDictionary> {
        dict::dicts(self.mirror.borrow().civs.iter().map(dict::civ))
    }

    /// The story of the world as our realm knows it.
    #[func]
    fn chronicle(&self) -> VarDictionary {
        crate::life::chronicle(&self.mirror.borrow().chronicle)
    }

    /// Dangers, herds and legends, as our realm knows them.
    #[func]
    fn nature(&self) -> VarDictionary {
        crate::nature::nature(&self.mirror.borrow().nature)
    }

    /// Our heroes, relics and expeditions.
    #[func]
    fn heroes(&self) -> VarDictionary {
        crate::heroes::heroes(&self.mirror.borrow().heroes)
    }

    /// Everybody on the road that we can see, and where they are now.
    #[func]
    fn parties(&self) -> Array<VarDictionary> {
        let m = self.mirror.borrow();
        crate::heroes::parties(&m.parties, m.world.tick as f64)
    }

    /// What an expedition would cost in gold and food, given how many go and what they pack.
    #[func]
    fn trip_cost(&self, quest: GString, depth: i64, heroes: Array<i64>, kit: Array<GString>) -> VarDictionary {
        crate::heroes::cost(&self.mirror.borrow(), &quest.to_string(), depth, &heroes, &kit)
    }

    /// What our realm knows about its people without asking.
    #[func]
    fn folk(&self) -> VarDictionary {
        crate::folk::folk(&self.mirror.borrow().folk)
    }

    /// Asks how somebody is doing. The answer comes with `person_updated`.
    #[func]
    fn ask_person(&mut self, id: i64) {
        if let Ok(id) = u32::try_from(id) {
            self.send_playing(ClientMsg::Folk(FolkQuery::Person(PersonId(id))));
        }
    }

    /// The last answer about somebody. Empty if there is none yet, and `{id, gone: true}` if they are not to be found.
    #[func]
    fn person(&self, id: i64) -> VarDictionary {
        let mirror = self.mirror.borrow();
        match &mirror.person {
            Some((who, known)) if i64::from(who.0) == id => crate::folk::person(*who, known.as_ref()),
            _ => VarDictionary::new(),
        }
    }

    /// Asks who lives or works in a building. The answer comes with `person_updated(-1)`.
    #[func]
    fn ask_people(&mut self, building: i64) {
        if let Ok(id) = u32::try_from(building) {
            self.send_playing(ClientMsg::Folk(FolkQuery::Places(vec![BuildingId(id)])));
        }
    }

    /// Who lives or works in a building, as last heard. Empty if nobody has told us.
    #[func]
    fn people_at(&self, building: i64) -> Array<VarDictionary> {
        let mirror = self.mirror.borrow();
        let found = u32::try_from(building)
            .ok()
            .and_then(|id| mirror.casts.get(&BuildingId(id)));
        dict::dicts(found.into_iter().flatten().map(crate::folk::passer_by))
    }

    #[func]
    fn my_civ(&self) -> i64 {
        self.mirror.borrow().my_civ.map_or(-1, |c| c.0.into())
    }

    #[func]
    fn world(&self) -> VarDictionary {
        dict::world(&self.mirror.borrow().world)
    }

    #[func]
    fn market(&self) -> VarDictionary {
        dict::market(&self.prices, &self.price_history)
    }

    #[func]
    fn players(&self) -> Array<VarDictionary> {
        dict::dicts(self.players.iter().map(dict::player))
    }

    #[func]
    fn lobby(&self) -> VarDictionary {
        self.lobby.as_ref().map(dict::lobby).unwrap_or_default()
    }

    #[func]
    fn building(&self, id: i64) -> VarDictionary {
        let mirror = self.mirror.borrow();
        let found = u32::try_from(id)
            .ok()
            .and_then(|id| mirror.buildings.get(&BuildingId(id)));
        found.map(dict::building).unwrap_or_default()
    }

    #[func]
    fn unit(&self, id: i64) -> VarDictionary {
        let mirror = self.mirror.borrow();
        let found = u32::try_from(id).ok().and_then(|id| mirror.units.get(&UnitId(id)));
        found.map(|u| dict::unit(&u.view)).unwrap_or_default()
    }

    #[func]
    fn my_buildings(&self, kind_id: GString) -> PackedInt32Array {
        let Ok(kind) = filter("my_buildings", &kind_id, BuildingKind::from_id) else {
            return PackedInt32Array::new();
        };
        let mirror = self.mirror.borrow();
        let mine = mirror.buildings.values();
        let mine = mine.filter(|b| Some(b.owner) == mirror.my_civ && !is_planned(b.id));
        sorted(mine.filter(|b| kind.is_none_or(|k| b.kind == k)).map(|b| b.id.0))
    }

    #[func]
    fn my_units(&self, kind_id: GString) -> PackedInt32Array {
        let Ok(kind) = filter("my_units", &kind_id, UnitKind::from_id) else {
            return PackedInt32Array::new();
        };
        let mirror = self.mirror.borrow();
        let mine = mirror
            .units
            .values()
            .filter(|u| u.view.owner.is_some() && u.view.owner == mirror.my_civ);
        sorted(
            mine.filter(|u| kind.is_none_or(|k| u.view.kind == k))
                .map(|u| u.view.id.0),
        )
    }

    #[func]
    fn catalog(&mut self) -> VarDictionary {
        let spoken = &hm_words::in_use().code;
        if self.catalog.as_ref().is_some_and(|c| c.0 != *spoken) {
            self.catalog = None;
        }
        self.catalog
            .get_or_insert_with(|| (spoken.clone(), catalog::build().into_read_only()))
            .1
            .clone()
    }

    /// Whose icon stands in for a building or unit that a mod has added, or "".
    #[func]
    fn look_alike(&self, id: GString) -> GString {
        let id = id.to_string();
        let building = BuildingKind::from_id(&id).and_then(BuildingKind::spare_index);
        let unit = UnitKind::from_id(&id).and_then(UnitKind::spare_index);
        let akin = building.and_then(|i| self.looks.akin.get(i)).map(|k| k.id());
        let like = unit.and_then(|i| self.looks.units.get(i)).map(|k| k.id());
        let story = Dilemma::from_id(&id).and_then(Dilemma::spare_index);
        let told = story.and_then(|i| self.looks.stories.get(i)).map(|k| k.id());
        akin.or(like).or(told).unwrap_or_default().into()
    }

    /// The picture a mod has brought for a building, if it has.
    #[func]
    fn own_picture(&self, id: GString) -> Option<Gd<ImageTexture>> {
        let kind = BuildingKind::from_id(&id.to_string())?;
        let painted = self.looks.repainted.iter().find(|r| r.0 == kind).map(|r| &r.1);
        let added = || match self.looks.buildings.get(kind.spare_index()?)? {
            Look::Own(p) => Some(p),
            Look::Like(_) => None,
        };
        workshop::texture(painted.or_else(added)?)
    }

    #[func]
    fn can_afford(&self, cost: VarDictionary) -> bool {
        let mirror = self.mirror.borrow();
        cost.iter_shared().all(|(id, amount)| {
            let resource = id
                .try_to::<GString>()
                .ok()
                .and_then(|id| Resource::from_id(&id.to_string()));
            let (Some(resource), Ok(amount)) = (resource, amount.try_to_relaxed::<f64>()) else {
                godot_error!("can_afford: not a cost: {id}: {amount}");
                return false;
            };
            mirror.own.stock.get(resource.index()).copied().unwrap_or(0.0) as f64 >= amount
        })
    }

    /// Why this can never be placed right now, wherever and however rich we are.
    #[func]
    fn building_locked_reason(&self, kind_id: GString) -> GString {
        match BuildingKind::from_id(&kind_id.to_string()) {
            Some(kind) => shown(&locked_reason(&self.mirror.borrow(), kind)),
            None => {
                godot_error!("building_locked_reason: there is no building \"{kind_id}\"");
                shown(&say!("Unknown building"))
            }
        }
    }

    /// The technology that a building waits for, if nothing else is in its way before that. Otherwise empty.
    #[func]
    fn building_missing_tech(&self, kind_id: GString) -> GString {
        BuildingKind::from_id(&kind_id.to_string())
            .and_then(|kind| missing_tech(&self.mirror.borrow(), kind))
            .map_or_else(GString::new, |tech| GString::from(tech.id()))
    }
}

/// Why a building is out of the question, whatever one knows.
fn ruled_out(mirror: &Mirror, kind: BuildingKind) -> Option<String> {
    if kind == BuildingKind::TownCenter {
        return Some(say!("Send settlers to found a new town"));
    }
    let trial = mirror.own.trial.as_ref();
    if trial.is_some_and(|t| !t.over && t.scenario.def().banned.contains(&kind)) {
        return Some(CommandError::Sworn.word());
    }
    if kind.is_wild() && mirror.nature.wildness.is_none() {
        return Some(say!("There is nothing to keep out of this quiet valley"));
    }
    None
}

fn missing_tech(mirror: &Mirror, kind: BuildingKind) -> Option<Tech> {
    let unknown = kind.def().tech.filter(|t| !mirror.own.known.contains(t));
    unknown.filter(|_| ruled_out(mirror, kind).is_none())
}

fn locked_reason(mirror: &Mirror, kind: BuildingKind) -> String {
    if let Some(why) = ruled_out(mirror, kind) {
        return why;
    }
    let def = kind.def();
    if let Some(tech) = missing_tech(mirror, kind) {
        return say!("Needs: {what}", what = tech.word());
    }
    let mine = mirror
        .buildings
        .values()
        .filter(|b| b.kind == kind && Some(b.owner) == mirror.my_civ)
        .count();
    if def.limit > 0 && mine >= def.limit as usize {
        return CommandError::LimitReached.word();
    }
    // Not by the buildings we know: they may be out of sight, or long gone.
    if mirror.civs.iter().any(|c| c.wonders.contains(&kind)) {
        return CommandError::WonderTaken.word();
    }
    String::new()
}

/// Trims, and cuts to at most `max` characters.
fn clip(text: &str, max: usize) -> String {
    text.trim().chars().take(max).collect::<String>().trim_end().into()
}

/// "" asks for every kind.
fn filter<T>(method: &str, id: &GString, from_id: fn(&str) -> Option<T>) -> Result<Option<T>, ()> {
    if id.is_empty() {
        return Ok(None);
    }
    from_id(&id.to_string())
        .map(Some)
        .ok_or_else(|| godot_error!("{method}: there is no kind \"{id}\""))
}

fn sorted(ids: impl Iterator<Item = u32>) -> PackedInt32Array {
    let mut ids: Vec<i32> = ids.map(|i| i as i32).collect();
    ids.sort_unstable();
    ids.into()
}

pub(crate) fn user_path(path: &str) -> PathBuf {
    let path = ProjectSettings::singleton().globalize_path(&format!("user://{path}"));
    path.to_string().into()
}

fn saves_dir() -> PathBuf {
    user_path("saves")
}

fn new_seed() -> u64 {
    let mut bytes = [0; 8];
    // If this fails we get the same world as last time, which is no disaster.
    let _ = getrandom::fill(&mut bytes);
    u64::from_ne_bytes(bytes)
}

impl GameClient {
    fn solo_config(&self, name: &str, opts: &VarDictionary) -> Result<(ServerConfig, bool), String> {
        fn opt<T: FromGodot>(opts: &VarDictionary, key: &str) -> Result<Option<T>, String> {
            let value = opts.get(key).filter(|v| !v.is_nil());
            value
                .map(|v| v.try_to().map_err(|_| format!("\"{key}\" cannot be {v}")))
                .transpose()
        }
        let dir = saves_dir();
        std::fs::create_dir_all(&dir)
            .map_err(|e| say!("Could not make a place for saved games: {why}", why = e.to_string()))?;
        let defaults = SimConfig::default();
        let size = opt::<i64>(opts, "size")?.map_or(defaults.width, |s| s.clamp(96, MAX_MAP_SIDE.into()) as u16);
        let open = opt(opts, "open")?.unwrap_or(false);
        // A world from the editor is only for trying it out.
        let draft = opt::<bool>(opts, "draft")?.unwrap_or(false);
        let save_path = files::save_path(&dir, name);
        if !draft && opt(opts, "new")?.unwrap_or(false) && save_path.exists() {
            return Err(say!("That name is taken by another world"));
        }
        let sim = SimConfig {
            seed: opt::<i64>(opts, "seed")?.map_or_else(new_seed, |s| s as u64),
            width: size,
            height: size,
            ai_civs: opt::<i64>(opts, "ai_civs")?.map_or(defaults.ai_civs, |n| n.clamp(0, 15) as u16),
            raiders: opt(opts, "raiders")?.unwrap_or(defaults.raiders),
            ..defaults
        };
        let config = ServerConfig {
            // Friends get a second way in, see `open_to_friends`.
            bind: (Ipv4Addr::LOCALHOST, 0).into(),
            name: say!("{name}'s world", name = self.name),
            password: None,
            max_players: 1,
            save_path: (!draft).then_some(save_path),
            autosave_secs: AUTOSAVE_SECS,
            solo: true,
            sim: crate::trial::config(sim, opts)?,
            loadout: workshop::loadout(opts)?,
            library: workshop::root(),
            ..ServerConfig::default()
        };
        Ok((config, open))
    }

    fn open(&mut self, target: Target, password: Option<String>) {
        let token = match files::identity(&user_path("identity")) {
            Ok(token) => token,
            Err(e) => {
                return self.fail(say!(
                    "Could not read or create your player identity: {why}",
                    why = e.to_string()
                ));
            }
        };
        let token = match &target {
            Target::Remote(address) => files::identity_for(&token, address),
            Target::Solo { .. } => token,
            // Not before the world has said which one it is, and then it is a key.
            Target::Code(_) => [0; 32],
        };
        self.invitation = match &target {
            Target::Code(i) => Some(i.clone()),
            _ => None,
        };
        self.code_state = "";
        let hello = Hello {
            version: PROTOCOL_VERSION,
            token,
            name: self.name.clone(),
            culture: self.culture,
            password,
            signature: None,
            watchword: None,
        };
        let shelf = (!matches!(target, Target::Solo { .. })).then(|| user_path("received"));
        self.link = Some(Link::open(Session { target, hello, shelf }));
        self.set_state(State::Connecting);
    }

    fn set_state(&mut self, state: State) {
        if self.state != state {
            self.state = state;
            self.signals_out.push_back(Out::State(state));
        }
    }

    /// Back to the start, for this reason.
    fn fail(&mut self, reason: String) {
        self.link = None;
        self.reset(self.state);
        self.set_state(State::Offline);
        self.signals_out.push_back(Out::Failed(reason));
    }

    fn reset(&mut self, state: State) {
        self.state = state;
        self.mirror.borrow_mut().clear();
        self.host = false;
        self.door = None;
        self.open_at = None;
        // The server has stopped by now, and said goodbye.
        self.desk.world_closed();
        self.invitation = None;
        self.go_online = None;
        self.dropped.clear();
        self.lobby = None;
        self.players.clear();
        self.prices.clear();
        self.price_history.clear();
        self.known = Known::default();
        self.in_flight.clear();
        self.updates = Default::default();
        self.turn_to(packs::Cargo::default());
    }

    /// Plays by these rules from now on.
    fn turn_to(&mut self, cargo: packs::Cargo) {
        self.fetching = None;
        self.looks = Rc::new(cargo.looks);
        let before = book::fingerprint();
        book::turn_to(cargo.book);
        // Both, whatever the first says.
        if crate::say::bring(cargo.speech) | (book::fingerprint() != before) {
            self.catalog = None;
            self.signals_out.push_front(Out::Book);
        }
    }

    fn send(&self, msg: ClientMsg) {
        if let Some(link) = &self.link {
            link.send(msg);
        }
    }

    /// For messages that mean nothing outside the world and are not worth an error.
    fn send_playing(&self, msg: ClientMsg) {
        if self.state == State::Playing {
            self.send(msg);
        }
    }

    fn order(&mut self, command: Command) -> u32 {
        self.last_seq = self.last_seq.wrapping_add(1);
        let (seq, name) = (self.last_seq, order::name(&command));
        #[cfg(feature = "fixture")]
        if let Some(said) = crate::view::rule_fixture(&command) {
            if let Err(why) = said {
                self.signals_out.push_back(Out::CommandFailed(seq, name, why));
            }
            self.wild_show(0);
            return seq;
        }
        if self.state == State::Playing {
            self.in_flight.insert(seq, name);
            if let Command::Build { kind, at } = command {
                self.mirror.borrow_mut().plan(seq, kind, at);
            }
            self.send(ClientMsg::Command { seq, command });
        } else {
            let reason = match self.state {
                State::Connecting => say!("Not connected right now, one moment"),
                _ => say!("You are not in a world"),
            };
            self.signals_out
                .push_back(Out::CommandFailed(seq, name, reason.clone()));
        }
        seq
    }

    fn send_orders(&mut self) {
        let (orders, cursor) = {
            let mut mirror = self.mirror.borrow_mut();
            let asks = std::mem::take(&mut mirror.ask_out);
            asks.into_iter().for_each(|q| self.send_playing(ClientMsg::Folk(q)));
            (std::mem::take(&mut mirror.outbox), mirror.cursor_out.take())
        };
        for command in orders {
            self.order(command);
        }
        if let Some(at) = cursor
            && self.has_co_rulers()
            && self.cursor_sent.is_none_or(|t| t.elapsed() >= CURSOR_PERIOD)
        {
            self.cursor_sent = Some(Instant::now());
            self.send_playing(ClientMsg::Cursor { at });
        }
    }

    fn has_co_rulers(&self) -> bool {
        let my_civ = self.mirror.borrow().my_civ;
        my_civ.is_some() && self.players.iter().filter(|p| p.civ == my_civ).count() > 1
    }

    fn receive(&mut self) {
        let start = Instant::now();
        while self.signals_out.len() < FRAME_SIGNALS
            && start.elapsed() < FRAME_TIME
            && let Some(event) = self.link.as_ref().and_then(Link::poll)
        {
            match event {
                Event::Hosting(door, open_at) => {
                    self.door = Some(door);
                    self.open_at = open_at;
                    if let Some(hide_ip) = self.go_online.take() {
                        let trouble = self.host_online(hide_ip);
                        if !trouble.is_empty() {
                            self.warn(trouble.to_string());
                        }
                    }
                }
                Event::Msg(msg) => self.handle(msg),
                Event::Fetching(progress) => self.fetching = Some(progress),
                Event::Cargo(cargo) => self.turn_to(*cargo),
                Event::Reconnecting(reason) => {
                    self.dropped = reason;
                    // The answers are lost, but the server may have carried some of them out.
                    let mut lost: Vec<_> = self.in_flight.drain().collect();
                    lost.sort_unstable();
                    let reason = say!("The connection dropped, so your last orders may not have gone through");
                    self.signals_out.extend(
                        lost.into_iter()
                            .map(|(seq, name)| Out::CommandFailed(seq, name, reason.clone())),
                    );
                    self.mirror.borrow_mut().drop_plans();
                    self.set_state(State::Connecting);
                }
                Event::Ended(reason) => {
                    let been_in = matches!(self.state, State::Playing | State::Lobby) || !self.dropped.is_empty();
                    let code = self.invitation.as_ref();
                    let state = code.map_or("", |i| i.code_state(been_in, &reason));
                    self.fail(reason);
                    self.code_state = state;
                }
            }
        }
    }

    fn warn(&mut self, text: String) {
        self.signals_out.push_back(Out::Notice(Notice {
            kind: NoticeKind::Warning,
            text,
            at: None,
        }));
    }

    /// Tells a host what they would otherwise only see in the window about it.
    fn tell_online_news(&mut self) {
        match self.desk.news() {
            Some(News::Lost(e)) => self.warn(say!(
                "{trouble} Your game keeps trying by itself. Guests who are here can play on, but nobody new can come in for now.",
                trouble = online::said_while_trying(&e)
            )),
            Some(News::GivenUp(e)) => self.warn(say!(
                "{trouble} Your world is not online any more. You can host it online again from the pause menu.",
                trouble = online::said(&e)
            )),
            Some(News::Back) => self.signals_out.push_back(Out::Notice(Notice {
                kind: NoticeKind::Good,
                text: say!("Your world is online again, with the same code"),
                at: None,
            })),
            None => {}
        }
    }

    fn updated(&mut self, topic: Topic) {
        self.updates[topic as usize].pending = true;
    }

    pub(crate) fn handle(&mut self, msg: ServerMsg) {
        match msg {
            ServerMsg::Lobby(lobby) => {
                self.lobby = Some(lobby);
                // One sent before the server heard our choice must not undo it.
                if self.state != State::Joining {
                    self.set_state(State::Lobby);
                    self.signals_out.push_back(Out::Lobby);
                }
            }
            // The answer may never come, so other ways in stay open meanwhile.
            ServerMsg::CoRulePending { civ } => {
                self.set_state(State::Lobby);
                self.signals_out.push_back(Out::CoRulePending(civ));
            }
            ServerMsg::Welcome {
                civ,
                map_w,
                map_h,
                start,
                host,
                ..
            } => {
                let mut mirror = self.mirror.borrow_mut();
                if mirror.my_civ != Some(civ) {
                    self.known = Known::default();
                }
                mirror.begin(civ, map_w, map_h, start);
                drop(mirror);
                self.host = host;
                if self.state != State::Connecting {
                    self.set_state(State::Joining);
                }
            }
            ServerMsg::Tiles(tiles) => self.mirror.borrow_mut().apply_tiles(tiles),
            ServerMsg::Sight(packed) => self.mirror.borrow_mut().apply_sight(&packed),
            ServerMsg::Entities {
                buildings,
                buildings_gone,
                units,
                units_gone,
                pois,
                pois_gone,
                tick,
            } => {
                let mut mirror = self.mirror.borrow_mut();
                mirror.arrived(tick, Instant::now());
                mirror.apply_buildings(buildings, buildings_gone);
                mirror.apply_units(units, units_gone, Instant::now());
                mirror.apply_pois(pois, pois_gone);
                let too_much = mirror.is_overfull();
                drop(mirror);
                if too_much {
                    self.fail(known(TOO_MUCH, &[]));
                }
            }
            ServerMsg::Own(own) => {
                self.announce(&own);
                self.mirror.borrow_mut().own = *own;
                self.updated(Topic::Own);
                // Only now is there something to show.
                self.set_state(State::Playing);
            }
            ServerMsg::Civs(civs) => {
                let my_civ = self.mirror.borrow().my_civ;
                if let Some(me) = civs.iter().find(|c| Some(c.id) == my_civ) {
                    let old = self.known.age.replace(me.age);
                    if old.is_some_and(|old| me.age > old) {
                        self.signals_out.push_back(Out::Age(me.age));
                    }
                }
                self.mirror.borrow_mut().civs = civs;
                self.updated(Topic::Civs);
            }
            ServerMsg::Chronicle(chronicle) => {
                let old = self.known.era.replace(chronicle.era);
                if old.is_some_and(|old| chronicle.era > old) {
                    self.signals_out.push_back(Out::Era(chronicle.era));
                }
                self.mirror.borrow_mut().chronicle = *chronicle;
                self.updated(Topic::Chronicle);
            }
            ServerMsg::Folk(folk) => {
                self.mirror.borrow_mut().folk = *folk;
                self.updated(Topic::Folk);
            }
            ServerMsg::Places(places) => {
                let fits = self.mirror.borrow_mut().apply_places(places);
                if !fits {
                    return self.fail(known(TOO_MUCH, &[]));
                }
                self.signals_out.push_back(Out::Person(PersonId(u32::MAX)));
            }
            ServerMsg::Person { id, person } => {
                self.mirror.borrow_mut().person = Some((id, person.map(|p| *p)));
                self.signals_out.push_back(Out::Person(id));
            }
            ServerMsg::World(world) => {
                self.mirror.borrow_mut().world = world;
                self.updated(Topic::World);
            }
            ServerMsg::Heroes(heroes) => {
                self.mirror.borrow_mut().heroes = *heroes;
                self.updated(Topic::Heroes);
            }
            ServerMsg::Parties(parties) => {
                self.mirror.borrow_mut().parties = parties;
                self.updated(Topic::Parties);
            }
            ServerMsg::Nature(nature) => {
                self.mirror.borrow_mut().nature = *nature;
                self.updated(Topic::Nature);
            }
            ServerMsg::Market { prices, history } => {
                self.mirror.borrow_mut().confirm();
                (self.prices, self.price_history) = (prices, history);
                self.updated(Topic::Market);
            }
            ServerMsg::Notices(notices) => self.signals_out.extend(notices.into_iter().map(Out::Notice)),
            ServerMsg::Fx(fx) => {
                self.mirror.borrow_mut().push_fx(&fx);
                self.signals_out.extend(fx.into_iter().map(Out::Fx));
            }
            ServerMsg::CommandResult { seq, result } => {
                let name = self.in_flight.remove(&seq);
                self.mirror.borrow_mut().settle(seq, result.is_ok());
                if let (Some(name), Err(e)) = (name, result) {
                    self.signals_out.push_back(Out::CommandFailed(seq, name, e.word()));
                }
            }
            ServerMsg::Chat {
                from,
                color,
                channel,
                text,
            } => self.signals_out.push_back(Out::Chat(from, color, channel, text)),
            ServerMsg::MapPing { from, color, at } => self.signals_out.push_back(Out::MapPing(from, color, at)),
            ServerMsg::CoRuleRequest { player, name } => self.signals_out.push_back(Out::CoRuleRequest(player, name)),
            ServerMsg::Cursors(cursors) => self.mirror.borrow_mut().cursors = cursors,
            ServerMsg::PlayerList(players) => {
                self.players = players;
                self.updated(Topic::Players);
            }
            // Turned down in the lobby, where we can choose something else.
            ServerMsg::Refused { reason } => {
                self.set_state(State::Lobby);
                self.signals_out.extend([Out::Failed(reason), Out::Lobby]);
            }
            // The network thread deals with goodbyes, questions and mods.
            ServerMsg::Goodbye { .. }
            | ServerMsg::Pong { .. }
            | ServerMsg::PackPart { .. }
            | ServerMsg::Challenge { .. } => {}
        }
    }

    /// Lets the next news out at once. The benchmark runs faster than the clock that `*_updated` go by.
    #[cfg(feature = "fixture")]
    pub(crate) fn hurry(&mut self) {
        for update in &mut self.updates {
            update.sent = None;
        }
    }

    /// Queues signals for what is new in our realm.
    fn announce(&mut self, own: &OwnCiv) {
        if let Some(old) = &self.known.techs {
            let new = own.known.iter().filter(|t| !old.contains(t));
            self.signals_out.extend(new.map(|t| Out::Tech(*t)));
        }
        if self.known.techs.as_ref() != Some(&own.known) {
            self.known.techs = Some(own.known.clone());
        }
        let dilemma = own.dilemma.map(|d| d.dilemma);
        let old = self.known.dilemma.replace(dilemma);
        if let (Some(old), Some(new)) = (old, dilemma)
            && old != Some(new)
        {
            self.signals_out.push_back(Out::Dilemma(new));
        }
    }

    /// Handlers may call any method here, including `leave`, which empties the queue.
    fn emit_signals(&mut self) {
        Out::thin(&mut self.signals_out);
        while let Some(next) = self.signals_out.front() {
            if let Some(topic) = next.about() {
                self.emit_update(topic, Duration::ZERO);
            }
            if let Some(out) = self.signals_out.pop_front() {
                self.emit(out);
            }
        }
        for topic in [
            Topic::Own,
            Topic::Civs,
            Topic::World,
            Topic::Market,
            Topic::Players,
            Topic::Chronicle,
            Topic::Folk,
            Topic::Nature,
            Topic::Heroes,
            Topic::Parties,
        ] {
            self.emit_update(topic, UPDATE_PERIOD);
        }
    }

    /// Announces news on this topic, unless the last time was less than `period` ago.
    fn emit_update(&mut self, topic: Topic, period: Duration) {
        let now = Instant::now();
        let update = &mut self.updates[topic as usize];
        if !update.pending || update.sent.is_some_and(|t| now - t < period) {
            return;
        }
        *update = Update {
            pending: false,
            sent: Some(now),
        };
        match topic {
            Topic::Own => self.signals().own_updated().emit(),
            Topic::Civs => self.signals().civs_updated().emit(),
            Topic::World => self.signals().world_updated().emit(),
            Topic::Market => self.signals().market_updated().emit(),
            Topic::Players => self.signals().players_updated().emit(),
            Topic::Chronicle => self.signals().chronicle_updated().emit(),
            Topic::Folk => self.signals().folk_updated().emit(),
            Topic::Nature => self.signals().nature_updated().emit(),
            Topic::Heroes => self.signals().heroes_updated().emit(),
            Topic::Parties => self.signals().parties_updated().emit(),
        }
    }

    fn emit(&mut self, out: Out) {
        match out {
            Out::State(state) => self.signals().state_changed().emit(state.id()),
            Out::Failed(reason) => self.signals().connection_failed().emit(&shown(&reason)),
            Out::Lobby => {
                let lobby = self.lobby();
                self.signals().lobby_received().emit(&lobby);
            }
            Out::Book => self.signals().book_changed().emit(),
            Out::CoRulePending(civ) => self.signals().co_rule_pending().emit(i64::from(civ.0)),
            Out::Notice(n) => {
                let kind = match n.kind {
                    NoticeKind::Info => "info",
                    NoticeKind::Good => "good",
                    NoticeKind::Warning => "warning",
                    NoticeKind::Danger => "danger",
                    NoticeKind::Epic => "epic",
                };
                let tile = n.at.map_or(Vector2i::new(-1, -1), dict::tile);
                self.signals()
                    .notice()
                    .emit(kind, &shown(&n.text), tile, hm_words::which(&n.text));
            }
            Out::CommandFailed(seq, name, reason) => {
                self.signals()
                    .command_failed()
                    .emit(i64::from(seq), name, &shown(&reason));
            }
            Out::Chat(from, color, channel, text) => {
                let channel = match channel {
                    ChatChannel::World => "world",
                    ChatChannel::Allies => "allies",
                    ChatChannel::Civ => "civ",
                };
                self.signals()
                    .chat_received()
                    .emit(&from, i64::from(color), channel, &shown(&text));
            }
            Out::CoRuleRequest(player, name) => {
                self.signals().co_rule_request().emit(i64::from(player.0), &name);
            }
            Out::MapPing(from, color, at) => {
                self.signals().map_ping().emit(&from, i64::from(color), dict::pos(at));
            }
            Out::Fx(fx) => {
                let (name, at, data) = dict::fx(&fx);
                self.signals().fx().emit(name, at, &data);
            }
            Out::Dilemma(d) => self.signals().dilemma_received().emit(d.id()),
            Out::Age(a) => self.signals().age_reached().emit(a.id()),
            Out::Tech(t) => self.signals().tech_completed().emit(t.id()),
            Out::Era(era) => self.signals().era_began().emit(i64::from(era)),
            Out::Person(PersonId(u32::MAX)) => self.signals().person_updated().emit(-1),
            Out::Person(id) => self.signals().person_updated().emit(i64::from(id.0)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wonders_are_locked_by_word_of_them() {
        let kind = BuildingKind::ALL.iter().copied().find(|k| k.is_wonder()).unwrap();
        let realm = |id, wonders| CivPublic {
            id: CivId(id),
            name: String::new(),
            culture: Culture::Aldermoor,
            color: 0,
            ruler: Ruler::Ai,
            rulers: vec![],
            age: Age::Hearth,
            score: 0,
            population: 0,
            capital: None,
            relation: Relation::Neutral,
            trade_pact: false,
            opinion: 0,
            met: false,
            wonders,
            laurels: 0,
            feast: None,
            faith: None,
            stance: FaithStance::Tolerance,
        };
        let mut mirror = Mirror::default();
        mirror.begin(CivId(0), 1, 1, TilePos::default());
        mirror.own.known = Tech::ALL.to_vec();
        mirror.civs = vec![realm(0, vec![]), realm(1, vec![])];
        assert_eq!(locked_reason(&mirror, kind), "");
        // Our own building site is no other realm's doing.
        mirror.plan(1, kind, TilePos::default());
        assert_eq!(locked_reason(&mirror, kind), CommandError::LimitReached.word());
        mirror.drop_plans();
        // One we remember seeing abroad, but nobody holds any more.
        mirror.my_civ = Some(CivId(1));
        mirror.plan(2, kind, TilePos::default());
        mirror.my_civ = Some(CivId(0));
        assert_eq!(locked_reason(&mirror, kind), "");
        mirror.civs[1].wonders.push(kind);
        assert_eq!(locked_reason(&mirror, kind), CommandError::WonderTaken.word());
    }

    #[test]
    fn a_flood_of_news_is_thinned() {
        let chat = |i: usize| Out::Chat(String::new(), 0, ChatChannel::World, i.to_string());
        let mut all: VecDeque<Out> = (0..5000)
            .flat_map(|i| {
                [
                    chat(i),
                    Out::Era(i as u32),
                    Out::Failed(i.to_string()),
                    Out::Age(Age::Iron),
                    Out::Dilemma(Dilemma::ALL[0]),
                    Out::Tech(Tech::ALL[0]),
                ]
            })
            .collect();
        all.push_front(Out::Book);
        all.push_front(Out::State(State::Playing));
        Out::thin(&mut all);
        let chats = all.iter().filter_map(|o| match o {
            Out::Chat(.., text) => Some(text.clone()),
            _ => None,
        });
        let latest: Vec<String> = (5000 - FRAME_NEWS..5000).map(|i| i.to_string()).collect();
        assert_eq!(chats.collect::<Vec<_>>(), latest);
        // What the interface must not miss is all there, in its place.
        assert!(matches!(
            all.make_contiguous(),
            [Out::State(State::Playing), Out::Book, ..]
        ));
        // A window or a fanfare for each would freeze the game.
        assert!(all.iter().any(|o| matches!(o, Out::Era(4999))));
        assert!(all.iter().any(|o| matches!(o, Out::Failed(why) if why == "4999")));
        assert_eq!(all.len(), 2 + FRAME_NEWS + 4 + 4);
    }

    #[test]
    fn clipping() {
        assert_eq!(clip("  hi  ", 9), "hi");
        assert_eq!(clip("ééé", 2), "éé");
        assert_eq!(clip("ab cd", 3), "ab");
    }
}
