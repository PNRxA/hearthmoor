//! The game loop: owns the world, who is in it, and what they are told.

use crate::{
    ServerConfig, Shared, Visitor,
    away::Away,
    kept::{Kept, in_words},
    locked,
    net::{self, ConnId, Greeting, Outbox, Peer, ToGame, subnet},
    proof::WorldKey,
    save::{Clock, Sessions, Store, TokenHash},
    text::{Bucket, clean, in_english, player_name},
    view::{CivView, PlayerSync},
};
use anyhow::{Context, Result};
use hm_content::{Culture, TICKS_PER_SECOND, book};
use hm_mods::{Library, Loadout};
use hm_protocol::*;
use hm_sim::{Audience, CivSpec, Controller, Sim, SimEvent};
use hm_words::{english, known, mark, say, words};
use std::{
    collections::{BTreeMap, HashMap, HashSet, VecDeque},
    net::IpAddr,
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{
        Arc,
        atomic::{AtomicU16, Ordering::Relaxed},
    },
    time::Duration,
};
use tokio::{
    sync::mpsc,
    task::JoinHandle,
    time::{Instant, sleep_until, timeout},
};
use tokio_tungstenite::tungstenite::Bytes;
use tokio_util::sync::CancellationToken;

const UPDATE_EVERY: Duration = Duration::from_millis(200);
const LOBBY_EVERY: Duration = Duration::from_secs(2);
const PINGS_EVERY: Duration = Duration::from_secs(5);
const MARKET_EVERY: Duration = Duration::from_secs(3);
const CLAIMS_WINDOW: Duration = Duration::from_secs(600);
/// Further behind schedule than this and the lost time is written off instead of caught up.
const MAX_LAG: Duration = Duration::from_millis(500);
/// How long the end may take for those who have not heard our goodbye yet.
const FAREWELL: Duration = Duration::from_millis(1500);
/// Messages handled between two looks at the clock.
const MESSAGES_PER_TURN: u32 = 256;
/// The same in time, so that costly orders cannot hold up the world.
const MESSAGE_TIME: Duration = Duration::from_millis(20);
/// The world is beyond repair when this many steps in a row fail.
const MAX_FAILED_STEPS: u32 = 20;
const SERVER_FULL: &str = mark!("The server is full");
const CODE_FULL: &str = mark!("All places for players who join with a code are taken");
/// Realms that all who come with a code may found or take over in [`CLAIMS_WINDOW`], and seats that newcomers among them may share.
/// Whoever joins again is somebody else to us, so limits for each of them stop nobody who means it. Half their seats if that is more.
const CLAIMS_BY_CODE: usize = 8;
/// So many of them may be by one guest, or the first to come could have them all.
const CLAIMS_OF_GUEST: usize = 2;
/// Questions to the same rulers from everybody with a code, in the time in which one of them may ask once.
const ASKED_BY_CODE: usize = 3;
/// How long to believe that the world has no room for another realm. Looking for some takes a while.
const NO_ROOM: Duration = Duration::from_secs(10);
/// How long guests are remembered at least after they have gone. Longer than the host can still remove them, see [`crate::online`].
const REMEMBERED: Duration = Duration::from_secs(1200);
/// How many keys one guest may show, and how many guests are remembered before old ones are forgotten.
const KEYS_OF_GUEST: usize = 32;
const GUESTS_KNOWN: usize = 512;

/// Someone who has said hello, whether in the lobby or in the game.
struct Conn {
    hello: Greeting,
    player: PlayerId,
    stage: Stage,
    joins: Bucket,
    chat: Bucket,
    map_pings: Bucket,
    /// Questions about people.
    glances: Bucket,
    packs: Bucket,
}

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Lobby,
    /// Waiting for the rulers of a civ to let them in.
    Asking(CivId, Instant),
    Playing,
}

/// A ruler. Outlives the connection by a grace period.
struct Player {
    name: String,
    civ: CivId,
    link: Link,
    sync: PlayerSync,
    cursor: Option<Pos>,
    cursors_sent: usize,
    /// Came with a code.
    guest: bool,
    from: IpAddr,
    due: Due,
    /// Their last question about places and about a person, if they are behind and have not been answered yet.
    curious: [Option<FolkQuery>; 2],
}

/// What is known of somebody who came with a code, by their stand-in address. Kept when they lose their connection to the game, so
/// that a new one gets them neither fresh allowances nor out of a removal.
struct Known {
    keys: Vec<TokenHash>,
    /// When they last came or went.
    at: Instant,
    joins: Bucket,
    packs: Bucket,
}

impl Known {
    fn new() -> Self {
        Self {
            keys: Vec::new(),
            at: Instant::now(),
            joins: joins(),
            packs: packs(),
        }
    }
}

fn joins() -> Bucket {
    Bucket::new(0.5, 4.0)
}

/// Bytes. Enough for all of them, and once more.
fn packs() -> Bucket {
    Bucket::new(PACK_PART as f32, 2.0 * MAX_PACKS as f32)
}

struct Asked {
    at: Instant,
    /// By somebody who came with a code.
    guest: bool,
}

/// News that only counts in its newest form. Somebody who is behind gets it once they have caught up.
#[derive(Clone, Copy, Default)]
struct Due {
    world: bool,
    market: bool,
    players: bool,
}

enum Link {
    Up {
        conn: ConnId,
        out: Outbox,
        ping_ms: Arc<AtomicU16>,
        local: bool,
    },
    Down {
        since: Instant,
    },
}

impl Player {
    fn out(&self) -> Option<&Outbox> {
        match &self.link {
            Link::Up { out, .. } => Some(out),
            Link::Down { .. } => None,
        }
    }
}

/// How somebody came to rule.
#[derive(Clone, Copy, PartialEq)]
enum Entry {
    Returned,
    Founded,
    TookOver,
    /// Took over because there was no room for a new realm.
    Assigned,
    CoRules,
}

#[derive(Default)]
struct Pending {
    notices: Vec<Notice>,
    fx: Vec<Fx>,
}

pub struct Game {
    cfg: ServerConfig,
    shared: Arc<Shared>,
    sim: Sim,
    store: Option<Arc<Store>>,
    sessions: Sessions,
    clock: Clock,
    conns: HashMap<ConnId, Conn>,
    players: BTreeMap<PlayerId, Player>,
    ids: HashMap<TokenHash, PlayerId>,
    last_id: u32,
    views: HashMap<CivId, CivView>,
    events: HashMap<CivId, Pending>,
    /// Recent foundings and takeovers by address.
    claims: HashMap<IpAddr, VecDeque<Instant>>,
    /// Recent requests to co-rule. Kept here because reconnecting must not reset it.
    asked: HashMap<(IpAddr, CivId), Asked>,
    /// The same as `claims` for everybody who came with a code, and whose they were.
    claims_by_code: VecDeque<(Instant, IpAddr)>,
    /// When a guest last found that there is no room for another realm.
    no_room: Option<Instant>,
    seen: HashMap<IpAddr, Known>,
    /// Where guests came from whom the host has removed. Their keys are in [`Shared::banished`].
    banished_from: HashSet<IpAddr>,
    /// As chosen by the player; see [`Game::speed`].
    chosen_speed: u8,
    /// What everybody who joins has to have.
    packs: Vec<(PackInfo, Vec<u8>)>,
    world: WorldInfo,
    market: Market,
    players_changed: bool,
    civs_due: bool,
    market_due: bool,
    updates: u64,
    next_lobby: Instant,
    next_pings: Instant,
    next_market: Instant,
    next_save: Instant,
    saving: Option<JoinHandle<()>>,
    failed_steps: u32,
}

type Market = (Vec<f32>, Vec<Vec<f32>>);

/// Guests have one for all their connections, for as long as they are here. Everybody else has one for each.
fn allowance<'a>(
    c: &'a mut Conn,
    seen: &'a mut HashMap<IpAddr, Known>,
    own: fn(&mut Conn) -> &mut Bucket,
    shared: fn(&mut Known) -> &mut Bucket,
) -> &'a mut Bucket {
    match seen.get_mut(&subnet(c.hello.peer.ip)).filter(|_| c.hello.peer.guest) {
        Some(known) => shared(known),
        None => own(c),
    }
}

fn folk(sim: &Sim, civ: CivId, query: FolkQuery) -> ServerMsg {
    match query {
        FolkQuery::Places(places) => ServerMsg::Places(sim.folk_places(civ, &places)),
        FolkQuery::Person(id) => ServerMsg::Person {
            id,
            person: sim.person(civ, id).map(Box::new),
        },
    }
}

impl Game {
    pub fn new(cfg: &ServerConfig, shared: Arc<Shared>) -> Result<Self> {
        let store = cfg.save_path.clone().map(Store::open).transpose()?;
        let saved = store.as_ref().map(Store::load).transpose()?.flatten();
        // This thread keeps the book of this world open for as long as it runs. See "Made by players" in docs/ARCHITECTURE.md.
        let open = |l: &Loadout| -> Result<()> {
            book::turn_to(l.book().map_err(|p| anyhow::anyhow!(in_words(&p)))?);
            Ok(())
        };
        let (sim, sessions, loadout) = match saved {
            Some((mut sessions, world)) => {
                if let Some(t) = &cfg.trouble {
                    tracing::warn!(
                        "the settings ask for something that cannot be used. This world was made before and goes on without it: {}",
                        english(t)
                    );
                }
                let loadout = sessions.kept.find(&Library::new(&cfg.library))?;
                open(&loadout)?;
                let mut sim = Sim::load(&world)
                    .with_context(|| say!("the save was left untouched, but its world cannot be loaded"))?;
                // Nobody is connected yet, whatever the save remembers.
                for c in sim.lobby().iter().filter(|c| c.ruler == Ruler::Human) {
                    sim.set_controller(c.id, Controller::Steward);
                    if let Some(away) = Away::new(&sim, c.id) {
                        // Saved while their ruler was out of touch: that is when the absence began.
                        sessions.away.entry(c.id).or_insert(away);
                    }
                }
                tracing::info!(
                    "continuing year {} with {} realms",
                    sim.world_info().year,
                    sim.lobby().len()
                );
                (sim, sessions, Arc::new(loadout))
            }
            None => {
                if let Some(t) = &cfg.trouble {
                    anyhow::bail!(say!("this world cannot be made: {why}", why = t.as_str()));
                }
                open(&cfg.loadout)?;
                let world = cfg.loadout.config(cfg.sim.clone());
                let mut sim = cfg.loadout.world(world);
                sim.set_world_id(world_id());
                tracing::info!("generated a new world with seed {}", cfg.sim.seed);
                let sessions = Sessions {
                    kept: Kept::of(&cfg.loadout),
                    ..Sessions::default()
                };
                (sim, sessions, cfg.loadout.clone())
            }
        };
        for m in loadout.mods() {
            tracing::info!(
                "playing with the mod {} ({}), version {}",
                m.info.name,
                m.info.id,
                m.info.version
            );
        }
        let now = Instant::now();
        let mut sessions = sessions;
        let seed = match sessions.world {
            Some(seed) => seed,
            None => net::random().context("the system has no random numbers to give")?,
        };
        sessions.world = Some(seed);
        let _ = shared.world.set(WorldKey::new(&seed));
        shared.guesses.know(sessions.accounts.keys().copied());
        let mut game = Self {
            packs: pack_up(&loadout),
            world: sim.world_info(),
            market: sim.market(),
            sim,
            store: store.map(Arc::new),
            clock: Clock::start(sessions.saved_at),
            sessions,
            conns: HashMap::new(),
            players: BTreeMap::new(),
            ids: HashMap::new(),
            last_id: 0,
            views: HashMap::new(),
            events: HashMap::new(),
            claims: HashMap::new(),
            asked: HashMap::new(),
            claims_by_code: VecDeque::new(),
            no_room: None,
            seen: HashMap::new(),
            banished_from: HashSet::new(),
            chosen_speed: 1,
            players_changed: false,
            civs_due: true,
            market_due: false,
            updates: 0,
            next_lobby: now,
            next_pings: now,
            next_market: now,
            next_save: now + Duration::from_secs(cfg.autosave_secs.into()),
            saving: None,
            failed_steps: 0,
            cfg: cfg.clone(),
            shared,
        };
        game.world.speed = game.speed();
        game.publish_stats();
        // Prove that the save location works now rather than minutes into the game.
        if let Some(store) = &game.store {
            store
                .write(&game.pack_sessions()?, &game.sim.save())
                .with_context(|| say!("the world cannot be saved"))?;
        }
        Ok(game)
    }

    pub async fn run(mut self, mut inbox: mpsc::Receiver<ToGame>, stop: CancellationToken) {
        let mut next_step = Instant::now();
        let mut next_update = Instant::now();
        let mut allowance = MESSAGES_PER_TURN;
        let mut spent = Duration::ZERO;
        while self.failed_steps < MAX_FAILED_STEPS {
            let speed = self.speed();
            let wake = if speed > 0 {
                next_step.min(next_update)
            } else {
                next_update
            };
            tokio::select! {
                biased;
                () = stop.cancelled() => break,
                Some(msg) = inbox.recv(), if allowance > 0 && spent < MESSAGE_TIME => {
                    allowance -= 1;
                    let start = Instant::now();
                    self.handle(msg);
                    spent += start.elapsed();
                    continue;
                }
                () = sleep_until(wake) => (allowance, spent) = (MESSAGES_PER_TURN, Duration::ZERO),
            }
            let now = Instant::now();
            let lapse = self.shared.tuning.time_lapse.max(1) as f32;
            let period = Duration::from_secs(1).div_f32(TICKS_PER_SECOND as f32 * pace_of(speed.max(1)) * lapse);
            if speed == 0 {
                next_step = now + period;
            } else if now >= next_step {
                self.step();
                next_step += period;
                if now.saturating_duration_since(next_step) > MAX_LAG {
                    let lost = (now - next_step).as_nanos() / period.as_nanos();
                    self.shared.stats.skipped_ticks.fetch_add(lost as u64, Relaxed);
                    next_step = now;
                }
            }
            if now >= next_update {
                self.update();
                next_update = (next_update + UPDATE_EVERY).max(Instant::now());
            }
        }
        self.shut_down().await;
    }

    /// Solo worlds stand still while nobody is there; shared ones only until somebody begins their scenario.
    fn speed(&self) -> u8 {
        if self.cfg.solo && self.online().next().is_none() || self.sim.waiting() {
            0
        } else {
            self.chosen_speed
        }
    }

    fn max_players(&self) -> u32 {
        self.shared.max_players.load(Relaxed)
    }

    fn step(&mut self) {
        let start = Instant::now();
        let ok = catch_unwind(AssertUnwindSafe(|| self.sim.step())).is_ok();
        self.failed_steps = if ok { 0 } else { self.failed_steps + 1 };
        let us = start.elapsed().as_micros() as u64;
        let stats = &self.shared.stats;
        stats.ticks.fetch_add(1, Relaxed);
        stats.step_us.fetch_add(us, Relaxed);
        stats.step_max_us.fetch_max(us, Relaxed);
        self.collect_events();
    }

    fn collect_events(&mut self) {
        let events = self.sim.drain_events();
        self.pass_on(events);
    }

    fn pass_on(&mut self, events: Vec<SimEvent>) {
        for event in events {
            let audience = match &event {
                SimEvent::Notice(a, _) | SimEvent::Fx(a, _) => a,
            };
            if let SimEvent::Notice(Audience::Civ(civ), notice) = &event
                && let Some(away) = self.sessions.away.get_mut(civ)
            {
                away.hear(notice);
            }
            for &civ in self.views.keys() {
                let hears = match audience {
                    Audience::All => true,
                    Audience::Civ(c) => *c == civ,
                    Audience::Seen(p) => self.sim.can_see(civ, p.tile()),
                };
                if !hears {
                    continue;
                }
                let pending = self.events.entry(civ).or_default();
                match &event {
                    SimEvent::Notice(_, n) => pending.notices.push(n.clone()),
                    SimEvent::Fx(_, f) if pending.fx.len() < FX_PER_FRAME => pending.fx.push(*f),
                    SimEvent::Fx(..) => {}
                }
            }
        }
    }

    // ---- replication ----

    fn update(&mut self) {
        let start = Instant::now();
        self.updates += 1;
        self.expire(start);
        if self.updates.is_multiple_of(5) {
            self.give_up_abandoned();
        }
        self.collect_events();

        self.forget_unwatched_views();
        let civs_due = std::mem::take(&mut self.civs_due) || self.updates.is_multiple_of(5);
        let civs: Vec<CivId> = self.views.keys().copied().collect();
        for civ in civs {
            self.refresh_view(civ, civs_due);
        }
        for (civ, pending) in std::mem::take(&mut self.events) {
            if !pending.notices.is_empty() {
                self.tell_civ(civ, &ServerMsg::Notices(pending.notices));
            }
            if !pending.fx.is_empty() {
                let bytes: Bytes = encode(&ServerMsg::Fx(pending.fx)).into();
                for out in self.outs_of(civ).filter(|o| !o.congested()) {
                    out.send_bytes(bytes.clone());
                }
            }
        }
        self.see_to_world(start);
        if std::mem::take(&mut self.players_changed) || start >= self.next_pings {
            self.next_pings = start + PINGS_EVERY;
            self.players.values_mut().for_each(|p| p.due.players = true);
        }
        self.send_due();
        let tick = self.sim.tick();
        for p in self.players.values_mut() {
            if let (Link::Up { out, .. }, Some(view)) = (&p.link, self.views.get(&p.civ))
                && !out.congested()
            {
                for query in p.curious.iter_mut().filter_map(Option::take) {
                    out.send(&folk(&self.sim, p.civ, query));
                }
                p.sync.send(view, tick, out);
                out.told();
            }
        }
        self.send_cursors();
        if start >= self.next_lobby {
            self.next_lobby = start + LOBBY_EVERY;
            let lobby = self.lobby();
            for c in self
                .conns
                .values()
                .filter(|c| c.stage == Stage::Lobby && !c.hello.out.congested())
            {
                self.send_lobby(&lobby, c);
                c.hello.out.told();
            }
        }
        if start >= self.next_save {
            self.autosave();
        }
        self.publish_stats();
        self.publish_guests();
        let us = start.elapsed().as_micros() as u64;
        self.shared.stats.updates.fetch_add(1, Relaxed);
        self.shared.stats.update_us.fetch_add(us, Relaxed);
        self.shared.stats.update_max_us.fetch_max(us, Relaxed);
    }

    /// Views of realms without a connected ruler are put away; what they remember is kept.
    fn forget_unwatched_views(&mut self) {
        let Self {
            views,
            players,
            sessions,
            ..
        } = self;
        views.retain(|civ, view| {
            let watched = players.values().any(|p| p.civ == *civ && p.out().is_some());
            if !watched {
                remember(sessions, *civ, view);
            }
            watched
        });
    }

    fn refresh_view(&mut self, civ: CivId, with_civs: bool) {
        let memory = || self.sessions.memories.iter().find(|m| m.0 == civ).map(|m| &m.1);
        let view = self
            .views
            .entry(civ)
            .or_insert_with(|| CivView::new(civ, self.sim.size(), memory()));
        view.refresh(&self.sim);
        if with_civs || view.civs.is_empty() {
            let mut civs = self.sim.civs_for(civ);
            for c in civs.iter_mut().filter(|c| c.met || c.id == civ) {
                c.rulers = rulers(&self.players, c.id);
            }
            view.set_civs(civs);
        }
    }

    /// Whether there is anything new to say about the weather, the time and the market.
    fn see_to_world(&mut self, now: Instant) {
        let world = WorldInfo {
            speed: self.speed(),
            ..self.sim.world_info()
        };
        let old = self.world;
        let changed =
            (old.speed, old.weather, old.season, old.year) != (world.speed, world.weather, world.season, world.year);
        // Clients run their own clock in between.
        if changed || world.tick.abs_diff(old.tick) >= (TICKS_PER_SECOND as f32 * world.pace().max(0.5)) as u64 {
            self.world = world;
            self.players.values_mut().for_each(|p| p.due.world = true);
        }
        if std::mem::take(&mut self.market_due) || now >= self.next_market {
            self.next_market = now + MARKET_EVERY;
            let market = self.sim.market();
            let moved = |(a, b): (&f32, &f32)| (a - b).abs() > 0.005;
            if market.1 != self.market.1 || market.0.iter().zip(&self.market.0).any(moved) {
                self.market = market;
                self.players.values_mut().for_each(|p| p.due.market = true);
            }
        }
    }

    fn send_due(&mut self) {
        let mut ready = Vec::new();
        for p in self.players.values_mut() {
            if let Link::Up { out, .. } = &p.link
                && !out.congested()
            {
                ready.push((out.clone(), std::mem::take(&mut p.due)));
            }
        }
        let send = |wanted: fn(&Due) -> bool, msg: &dyn Fn() -> ServerMsg| {
            let mut bytes = None::<Bytes>;
            for (out, _) in ready.iter().filter(|(_, due)| wanted(due)) {
                out.send_bytes(bytes.get_or_insert_with(|| encode(&msg()).into()).clone());
            }
        };
        send(|d| d.world, &|| ServerMsg::World(self.world));
        send(|d| d.market, &|| self.market_msg());
        send(|d| d.players, &|| ServerMsg::PlayerList(self.player_list()));
    }

    fn market_msg(&self) -> ServerMsg {
        let (prices, history) = self.market.clone();
        ServerMsg::Market { prices, history }
    }

    fn send_cursors(&mut self) {
        let mut by_civ: HashMap<CivId, Vec<(PlayerId, String, Pos)>> = HashMap::new();
        for (id, p) in &self.players {
            if let (Some(at), Some(_)) = (p.cursor, p.out()) {
                by_civ.entry(p.civ).or_default().push((*id, p.name.clone(), at));
            }
        }
        for (id, p) in &mut self.players {
            let mut cursors = by_civ.get(&p.civ).cloned().unwrap_or_default();
            cursors.retain(|c| c.0 != *id);
            let Link::Up { out, .. } = &p.link else { continue };
            // One empty list tells the client that the last co-ruler is gone.
            if (cursors.len(), p.cursors_sent) != (0, 0) && !out.congested() {
                p.cursors_sent = cursors.len();
                out.send(&ServerMsg::Cursors(cursors));
            }
        }
    }

    fn player_list(&self) -> Vec<PlayerInfo> {
        let host = self.host();
        let info = |(id, p): (&PlayerId, &Player)| match &p.link {
            Link::Up { ping_ms, .. } => Some(PlayerInfo {
                id: *id,
                name: p.name.clone(),
                civ: Some(p.civ),
                ping_ms: ping_ms.load(Relaxed),
                host: host == Some(*id),
            }),
            Link::Down { .. } => None,
        };
        self.players.iter().filter_map(info).collect()
    }

    fn lobby(&self) -> Lobby {
        let info = self.sim.world_info();
        let mut civs = self.sim.lobby();
        for c in &mut civs {
            c.rulers = rulers(&self.players, c.id);
        }
        Lobby {
            server_name: self.cfg.name.clone(),
            players: self.online().count() as u32,
            max_players: self.max_players(),
            year: info.year,
            season: info.season,
            civs,
            yours: None,
            scenario: self.sim.scenario().zip(self.sim.stage()),
            map: self.sessions.kept.map.clone(),
            packs: self.packs.iter().map(|p| p.0.clone()).collect(),
        }
    }

    fn send_lobby(&self, lobby: &Lobby, conn: &Conn) {
        let home = self.sessions.accounts.get(&conn.hello.token).and_then(|a| a.civ);
        let yours = home.filter(|civ| lobby.civs.iter().any(|c| c.id == *civ && c.ruler != Ruler::Fallen));
        conn.hello.out.send(&ServerMsg::Lobby(Lobby { yours, ..lobby.clone() }));
    }

    fn publish_stats(&self) {
        self.shared.stats.players.store(self.online().count() as u32, Relaxed);
        self.shared.stats.year.store(self.sim.world_info().year, Relaxed);
    }

    /// So that the host can see whom they would remove.
    fn publish_guests(&self) {
        let playing = |c: &Conn| self.players.get(&c.player).filter(|_| c.stage == Stage::Playing);
        let mut taken = names(&self.players);
        let mut at_door: Vec<_> = self
            .conns
            .iter()
            .filter(|(_, c)| c.hello.peer.guest && playing(c).is_none())
            .collect();
        at_door.sort_by_key(|(id, _)| **id);
        let mut guests: Vec<_> = self
            .conns
            .values()
            .filter(|c| c.hello.peer.guest)
            .filter_map(|c| {
                let p = playing(c)?;
                Some(Visitor {
                    ip: c.hello.peer.ip,
                    name: p.name.clone(),
                    who: c.hello.token,
                    realm: Some(self.civ_name(p.civ)),
                    away: false,
                    asking: false,
                })
            })
            .collect();
        let key = |player: PlayerId| self.ids.iter().find(|(_, id)| **id == player).map(|(key, _)| *key);
        let gone =
            |id: &PlayerId, p: &Player| p.guest && p.out().is_none() && !self.conns.values().any(|c| c.player == *id);
        guests.extend(self.players.iter().filter(|(id, p)| gone(id, p)).filter_map(|(id, p)| {
            Some(Visitor {
                ip: p.from,
                name: p.name.clone(),
                who: key(*id)?,
                realm: Some(self.civ_name(p.civ)),
                away: true,
                asking: false,
            })
        }));
        for (_, c) in at_door {
            // Nobody at the door goes by the name of somebody who plays, unless it is their own seat that waits for them.
            let own = self.players.get(&c.player).map(|p| p.name.clone());
            let name = own.unwrap_or_else(|| player_name(&c.hello.name, &taken));
            taken.push(name.to_lowercase());
            guests.push(Visitor {
                ip: c.hello.peer.ip,
                name,
                who: c.hello.token,
                realm: None,
                away: false,
                asking: matches!(c.stage, Stage::Asking(..)),
            });
        }
        guests.sort();
        *locked(&self.shared.guests) = guests;
    }

    // ---- who is who ----

    fn online(&self) -> impl Iterator<Item = (PlayerId, &Player)> {
        self.players
            .iter()
            .filter(|(_, p)| p.out().is_some())
            .map(|(id, p)| (*id, p))
    }

    fn outs_of(&self, civ: CivId) -> impl Iterator<Item = &Outbox> {
        self.players
            .values()
            .filter(move |p| p.civ == civ)
            .filter_map(Player::out)
    }

    /// First connected player on this very machine.
    fn host(&self) -> Option<PlayerId> {
        self.players
            .iter()
            .find(|(_, p)| matches!(p.link, Link::Up { local: true, .. }))
            .map(|(id, _)| *id)
    }

    fn tell_all(&self, msg: &ServerMsg) {
        let bytes: Bytes = encode(msg).into();
        self.players
            .values()
            .filter_map(Player::out)
            .for_each(|o| o.send_bytes(bytes.clone()));
    }

    fn tell_civ(&self, civ: CivId, msg: &ServerMsg) {
        let bytes: Bytes = encode(msg).into();
        self.outs_of(civ).for_each(|o| o.send_bytes(bytes.clone()));
    }

    fn announce(&self, except: PlayerId, text: String) {
        tracing::info!("{}", english(&text));
        let notice = Notice {
            kind: NoticeKind::Info,
            text,
            at: None,
        };
        let bytes: Bytes = encode(&ServerMsg::Notices(vec![notice])).into();
        for (_, p) in self.online().filter(|(id, _)| *id != except) {
            p.out().into_iter().for_each(|o| o.send_bytes(bytes.clone()));
        }
    }

    fn civ_info(&self, civ: CivId) -> Option<LobbyCiv> {
        self.sim.realm(civ)
    }

    fn civ_name(&self, civ: CivId) -> String {
        // translators: stands where the name of a realm would
        self.civ_info(civ).map_or_else(|| say!("a lost realm"), |c| c.name)
    }

    // ---- messages ----

    fn handle(&mut self, msg: ToGame) {
        match msg {
            ToGame::Hello { conn, hello } => {
                if hello.peer.guest && !self.let_in(&hello) {
                    return;
                }
                let player = *self.ids.entry(hello.token).or_insert_with(|| {
                    self.last_id += 1;
                    PlayerId(self.last_id)
                });
                let c = Conn {
                    hello,
                    player,
                    stage: Stage::Lobby,
                    joins: joins(),
                    chat: Bucket::new(0.7, 5.0),
                    map_pings: Bucket::new(1.0, 4.0),
                    glances: Bucket::new(6.0, 24.0),
                    packs: packs(),
                };
                self.send_lobby(&self.lobby(), &c);
                self.conns.insert(conn, c);
            }
            ToGame::Msg(conn, msg) => self.client_msg(conn, msg),
            ToGame::Gone(conn) => self.disconnected(conn),
            ToGame::Banish(ip) => self.banish(ip),
            ToGame::ShowOut(ip) => {
                let theirs = |c: &&Conn| c.hello.peer.guest && c.hello.peer.ip == ip && c.stage != Stage::Playing;
                for c in self.conns.values().filter(theirs) {
                    c.hello.out.goodbye(&known(CROWDED, &[]));
                }
            }
            ToGame::Dismiss(reason) => {
                for c in self.conns.values().filter(|c| c.hello.peer.guest) {
                    c.hello.out.goodbye(&reason);
                }
            }
        }
    }

    fn client_msg(&mut self, conn: ConnId, msg: ClientMsg) {
        // Unknown when replaced by a newer connection of the same player.
        let Some(c) = self.conns.get_mut(&conn) else { return };
        let id = c.player;
        match msg {
            ClientMsg::Join(mode) => return self.join(conn, mode),
            ClientMsg::Leave => return self.leave(conn),
            ClientMsg::WantPack { pack, part } => {
                let bytes = self
                    .packs
                    .get(usize::from(pack))
                    .and_then(|p| p.1.chunks(PACK_PART).nth(part.into()));
                let allowed = allowance(c, &mut self.seen, |c| &mut c.packs, |k| &mut k.packs);
                if let Some(bytes) = bytes.filter(|b| allowed.take(b.len() as f32)) {
                    let bytes = bytes.to_vec();
                    c.hello.out.send(&ServerMsg::PackPart { pack, part, bytes });
                }
                return;
            }
            _ if c.stage != Stage::Playing => return,
            _ => {}
        }
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        let civ = player.civ;
        match msg {
            ClientMsg::Command { seq, command } => {
                let command = match command {
                    Command::RenameTown { town, name } => Command::RenameTown {
                        town,
                        name: clean(&name, MAX_NAME_LEN),
                    },
                    other => other,
                };
                let result = catch_unwind(AssertUnwindSafe(|| self.sim.command(civ, &command))).unwrap_or_else(|_| {
                    tracing::error!("order crashed the simulation: {command:?}");
                    Err(CommandError::Invalid)
                });
                self.market_due |= result.is_ok() && matches!(command, Command::MarketTrade { .. });
                self.civs_due |= result.is_ok() && is_diplomacy(&command);
                c.hello.out.send(&ServerMsg::CommandResult { seq, result });
            }
            ClientMsg::Chat { channel, text } => {
                let text = clean(&text, MAX_CHAT_LEN);
                if text.is_empty() {
                    return;
                }
                if !c.chat.take(1.0) {
                    let text = say!("You are talking too fast for the heralds");
                    let notice = Notice {
                        kind: NoticeKind::Warning,
                        text,
                        at: None,
                    };
                    return c.hello.out.send(&ServerMsg::Notices(vec![notice]));
                }
                let from = player.name.clone();
                let msg = ServerMsg::Chat {
                    from,
                    color: self.color(civ),
                    channel,
                    text,
                };
                match channel {
                    ChatChannel::World => self.tell_all(&msg),
                    ChatChannel::Allies => self.tell_allies(civ, &msg),
                    ChatChannel::Civ => self.tell_civ(civ, &msg),
                }
            }
            ClientMsg::PingMap { at } => {
                if let (Some(at), true) = (on_map(&self.sim, at), c.map_pings.take(1.0)) {
                    let from = player.name.clone();
                    self.tell_allies(
                        civ,
                        &ServerMsg::MapPing {
                            from,
                            color: self.color(civ),
                            at,
                        },
                    );
                }
            }
            ClientMsg::Folk(query) => {
                // Clients ask again by themselves, so whoever asks too often is simply not answered.
                if !c.glances.take(1.0) {
                    return;
                }
                if c.hello.out.congested() {
                    let kind = matches!(query, FolkQuery::Person(_)) as usize;
                    player.curious[kind] = Some(query);
                } else {
                    c.hello.out.send(&folk(&self.sim, civ, query));
                }
            }
            ClientMsg::Cursor { at } => player.cursor = on_map(&self.sim, at),
            ClientMsg::AnswerCoRule { player: asker, accept } => {
                let asks = |c: &Conn| c.player == asker && matches!(c.stage, Stage::Asking(to, _) if to == civ);
                let Some((&asking, _)) = self.conns.iter().find(|(_, c)| asks(c)) else {
                    // A co-ruler may have been quicker to let them in.
                    if accept && self.players.get(&asker).is_none_or(|p| p.civ != civ) {
                        let text = say!("They are no longer waiting to share your throne");
                        let notice = Notice {
                            kind: NoticeKind::Info,
                            text,
                            at: None,
                        };
                        self.conns[&conn].hello.out.send(&ServerMsg::Notices(vec![notice]));
                    }
                    return;
                };
                let peer = self.conns[&asking].hello.peer;
                if accept {
                    // Others may have taken the free seats since they asked.
                    let room = self.room_for(asker, peer.guest);
                    match room.and_then(|()| self.share(asking)) {
                        Ok(()) => self.admit(asking, civ, Entry::CoRules),
                        Err(reason) => self.refuse_join(asking, &reason),
                    }
                } else {
                    self.refuse_join(asking, &say!("Your request to share the throne was declined"));
                }
            }
            ClientMsg::SetSpeed(speed @ 0..=HALF_SPEED) => {
                // A guest may be alone too, while the host's own connection is down.
                let alone = self.online().count() == 1;
                if alone && self.host() == Some(id) {
                    self.chosen_speed = speed;
                }
            }
            ClientMsg::SetSpeed(_) => {}
            // Answered by the connection task, or handled above.
            ClientMsg::Ping { .. } | ClientMsg::Join(_) | ClientMsg::WantPack { .. } | ClientMsg::Leave => {}
            ClientMsg::Hello(_) => {}
        }
    }

    fn color(&self, civ: CivId) -> u8 {
        self.civ_info(civ).map_or(0, |c| c.color)
    }

    fn tell_allies(&self, civ: CivId, msg: &ServerMsg) {
        let bytes: Bytes = encode(msg).into();
        for p in self.players.values() {
            if let Some(out) = p.out()
                && (p.civ == civ || self.views.get(&civ).is_some_and(|v| v.is_allied(p.civ)))
            {
                out.send_bytes(bytes.clone());
            }
        }
    }

    // ---- coming and going ----

    /// Whether this guest may come to the lobby. Remembers who it is, or tells them why not.
    fn let_in(&mut self, hello: &Greeting) -> bool {
        let ip = subnet(hello.peer.ip);
        if self.seen.len() >= GUESTS_KNOWN {
            let here: HashSet<IpAddr> = self.conns.values().map(|c| subnet(c.hello.peer.ip)).collect();
            self.seen
                .retain(|ip, k| here.contains(ip) || k.at.elapsed() < REMEMBERED);
        }
        let known = self.seen.entry(ip).or_insert_with(Known::new);
        known.at = Instant::now();
        let new = !known.keys.contains(&hello.token);
        // Nobody plays under a key that a removal would not know of.
        let too_many = new && known.keys.len() >= KEYS_OF_GUEST;
        if new && !too_many {
            known.keys.push(hello.token);
        }
        if self.banished_from.contains(&ip) {
            // Removed before they had said who they are, or under another key. This one gets in no more either.
            self.banish(ip);
            self.show_out(hello);
            return false;
        }
        if locked(&self.shared.banished).contains(&hello.token) {
            self.show_out(hello);
            return false;
        }
        if too_many {
            hello.out.goodbye(&say!(
                "Too many different players have come from your computer. Join with the code again."
            ));
        }
        !too_many
    }

    fn show_out(&self, hello: &Greeting) {
        hello.out.goodbye(&known(REMOVED, &[]));
        locked(&self.shared.unwelcome).push((hello.peer.ip, Instant::now().into_std()));
    }

    /// The host has removed this guest. Holds for every key they have shown, wherever else it turns up.
    fn banish(&mut self, ip: IpAddr) {
        let ip = subnet(ip);
        self.banished_from.insert(ip);
        for key in self.seen.remove(&ip).map(|k| k.keys).unwrap_or_default() {
            locked(&self.shared.banished).insert(key);
            let theirs = |c: &Conn| c.hello.peer.guest && c.hello.token == key;
            let conns: Vec<ConnId> = self
                .conns
                .iter()
                .filter(|(_, c)| theirs(c))
                .map(|(id, _)| *id)
                .collect();
            for conn in conns {
                if let Some(c) = self.conns.remove(&conn) {
                    self.show_out(&c.hello);
                }
            }
            self.take_back(&key);
            if !self.sessions.accounts.contains_key(&key) {
                self.ids.remove(&key);
            }
        }
        // What guests have used up of what they all share counts no longer, unless they are still here: whoever used it up on
        // purpose has joined several times to do so.
        let here: HashSet<IpAddr> = self.conns.values().map(|c| subnet(c.hello.peer.ip)).collect();
        self.claims_by_code.retain(|(_, by)| here.contains(by));
        self.asked.retain(|(by, _), a| !a.guest || here.contains(by));
    }

    /// Ends their rule at once. What others rule as well they lose for good. Realms of their own go to the computer, also those that
    /// they have left before, so that somebody else can have them: they have no way back for now, and in a solo game nobody would ever
    /// be given them.
    fn take_back(&mut self, key: &TokenHash) {
        let home = self.sessions.accounts.get(key).and_then(|a| a.civ);
        let others = |civ: CivId| {
            let accounts = self.sessions.accounts.iter().filter(|(k, _)| *k != key);
            accounts
                .into_iter()
                .any(|(_, a)| a.civ == Some(civ) || a.ruled.contains(&civ))
        };
        let ruled = self
            .sessions
            .accounts
            .get(key)
            .map(|a| a.ruled.clone())
            .unwrap_or_default();
        let (shared, own): (Vec<CivId>, Vec<CivId>) = ruled.into_iter().chain(home).partition(|civ| others(*civ));
        if let Some(account) = self.sessions.accounts.get_mut(key) {
            account.ruled.retain(|civ| !shared.contains(civ));
            account.civ = account.civ.filter(|civ| !shared.contains(civ));
        }
        if let Some(id) = self.ids.get(key).copied().filter(|id| self.players.contains_key(id)) {
            self.dethrone(id);
            self.after_departure();
        }
        for civ in own {
            // The second time, if it is in there twice, no steward has it any more.
            if let Some(c) = self.civ_info(civ).filter(|c| c.ruler == Ruler::Steward) {
                self.abandon(c);
            }
        }
    }

    /// The connection stays in the lobby, so the player can choose something else.
    fn refuse_join(&mut self, conn: ConnId, reason: &str) {
        if let Some(c) = self.conns.get_mut(&conn) {
            if c.stage != Stage::Playing {
                c.stage = Stage::Lobby;
            }
            c.hello.out.send(&ServerMsg::Refused { reason: reason.into() });
        }
    }

    fn join(&mut self, conn: ConnId, mode: JoinMode) {
        let Some(c) = self.conns.get_mut(&conn) else { return };
        // Asked twice, as impatient clients do: they are where they want to be.
        if mode == JoinMode::Auto && c.stage == Stage::Playing {
            let ruled = self.players.get(&c.player).and_then(|p| self.civ_info(p.civ));
            if ruled.is_some_and(|r| r.ruler != Ruler::Fallen) {
                return;
            }
        }
        let Some(c) = self.conns.get_mut(&conn) else { return };
        if !allowance(c, &mut self.seen, |c| &mut c.joins, |k| &mut k.joins).take(1.0) {
            return self.refuse_join(conn, &say!("One moment, please try again shortly"));
        }
        if let Err(reason) = self.try_join(conn, mode) {
            self.refuse_join(conn, &reason);
        }
    }

    fn try_join(&mut self, conn: ConnId, mode: JoinMode) -> Result<(), String> {
        let c = &self.conns[&conn];
        let (me, peer, culture) = (c.player, c.hello.peer, c.hello.culture);
        self.room_for(me, peer.guest)?;
        let account = self.sessions.accounts.get(&c.hello.token).cloned().unwrap_or_default();
        let living = |civ: CivId| {
            let info = self.civ_info(civ).ok_or_else(|| say!("That realm does not exist"))?;
            if info.ruler == Ruler::Fallen {
                Err(say!("That realm has fallen"))
            } else {
                Ok(info)
            }
        };
        let (civ, entry) = match mode {
            JoinMode::Auto => match account.civ.filter(|c| living(*c).is_ok()) {
                Some(civ) => (civ, Entry::Returned),
                None if self.sim.open_seat().is_some() => (self.take_seat(peer)?, Entry::TookOver),
                None => match self.found(peer, culture)? {
                    Some(civ) => (civ, Entry::Founded),
                    // On the throne of a neighbour they would sit in a world that stands still.
                    None if self.sim.waiting() => {
                        return Err(say!(
                            "This scenario leaves no room for a realm of your own, so it cannot begin"
                        ));
                    }
                    None => {
                        let civ = self.vacant_realm().ok_or_else(|| say!("The world is full and every realm has a ruler. Ask one of them to let you rule alongside them"))?;
                        self.claim(peer)?;
                        (civ, Entry::Assigned)
                    }
                },
            },
            JoinMode::NewCiv if self.sim.open_seat().is_some() => (self.take_seat(peer)?, Entry::TookOver),
            JoinMode::NewCiv => {
                let full = || {
                    say!(
                        "There is no room left for another realm. You can still take one over or rule alongside someone"
                    )
                };
                (self.found(peer, culture)?.ok_or_else(full)?, Entry::Founded)
            }
            // Its clock starts with a founder. On any other throne they would sit in a world that stands still.
            JoinMode::TakeOver(_) if self.sim.waiting() => {
                return Err(say!(
                    "This scenario has not begun yet. Found a realm of your own to start it"
                ));
            }
            JoinMode::TakeOver(civ) => match living(civ)?.ruler {
                // Theirs once, abandoned since, and still free.
                Ruler::Ai if account.ruled.contains(&civ) => (civ, Entry::Returned),
                Ruler::Ai => {
                    self.claim(peer)?;
                    (civ, Entry::TookOver)
                }
                Ruler::Human if account.civ != Some(civ) => {
                    return Err(say!("That realm has a ruler. You can ask to rule alongside them"));
                }
                Ruler::Steward if !account.ruled.contains(&civ) => {
                    return Err(say!("That realm is waiting for its ruler to return"));
                }
                _ => (civ, Entry::Returned),
            },
            JoinMode::CoRule(civ) => {
                let info = living(civ)?;
                let anyone_home = self.online().any(|(id, p)| p.civ == civ && id != me);
                if account.civ == Some(civ) || !anyone_home && account.ruled.contains(&civ) {
                    (civ, Entry::Returned)
                } else if anyone_home {
                    return self.ask_to_co_rule(conn, civ);
                } else if info.ruler == Ruler::Ai {
                    return Err(say!("Nobody rules there yet. You can take it over"));
                } else {
                    return Err(say!("None of its rulers are here to let you in"));
                }
            }
        };
        let fallen = account
            .civ
            .and_then(|c| self.civ_info(c))
            .filter(|c| c.ruler == Ruler::Fallen);
        self.admit(conn, civ, entry);
        // Only those who did not choose need to be told what happened.
        let mut news = Vec::new();
        if let (JoinMode::Auto, Some(old)) = (&mode, fallen) {
            news.push(say!("{name} has fallen, so you start afresh.", name = old.name));
        }
        if let (JoinMode::Auto, Some(lost)) = (&mode, account.lost) {
            news.push(say!(
                "{lost} was given to a new ruler while you were away, so you start afresh.",
                lost
            ));
        }
        if entry == Entry::Assigned {
            news.push(say!(
                "The world is full, so you now rule {realm}.",
                realm = self.civ_name(civ)
            ));
        }
        if let (false, Some(c)) = (news.is_empty(), self.conns.get(&conn)) {
            let at = self.sim.capital(civ);
            let notice = |text| Notice {
                kind: NoticeKind::Info,
                text,
                at,
            };
            c.hello
                .out
                .send(&ServerMsg::Notices(news.into_iter().map(notice).collect()));
        }
        Ok(())
    }

    /// Rulers in their grace period still count: their seat is waiting for them.
    fn room_for(&self, id: PlayerId, guest: bool) -> Result<(), String> {
        let others = || self.players.iter().filter(|(other, _)| **other != id);
        if others().count() >= self.max_players() as usize {
            Err(known(SERVER_FULL, &[]))
        } else if guest && others().filter(|(_, p)| p.guest).count() >= self.guest_seats() {
            Err(known(CODE_FULL, &[]))
        } else {
            Ok(())
        }
    }

    fn guest_seats(&self) -> usize {
        self.shared.guest_seats.load(Relaxed) as usize
    }

    /// The AI realm that suits a newcomer best.
    fn vacant_realm(&self) -> Option<CivId> {
        let at_war = |civ| {
            let others = self.sim.civs_for(civ);
            others
                .iter()
                .any(|o| o.id != civ && o.ruler != Ruler::Fallen && o.relation == Relation::War)
        };
        pick_vacant(&self.sim.lobby(), at_war)
    }

    /// Counts a founding or takeover against the address, so that one visitor cannot use up the world.
    fn claim(&mut self, peer: Peer) -> Result<(), String> {
        if peer.local {
            return Ok(());
        }
        let now = Instant::now();
        let recent = |t: &Instant| now.duration_since(*t) < CLAIMS_WINDOW;
        self.claims.retain(|_, times| times.iter().any(recent));
        let times = self.claims.entry(subnet(peer.ip)).or_default();
        times.retain(recent);
        let limit = self.shared.tuning.claims_per_ip;
        if times.len() >= if peer.guest { limit.min(CLAIMS_OF_GUEST) } else { limit } {
            return Err(say!("You have claimed several realms already. Take a short rest first"));
        }
        if peer.guest {
            self.claim_by_code(peer.ip)?;
        }
        self.claims.entry(subnet(peer.ip)).or_default().push_back(now);
        Ok(())
    }

    /// Counts against everybody who has come with a code.
    fn claim_by_code(&mut self, ip: IpAddr) -> Result<(), String> {
        let limit = CLAIMS_BY_CODE.max(self.guest_seats() / 2);
        let limit = limit.max(self.shared.tuning.claims_per_ip);
        self.claims_by_code.retain(|(t, _)| t.elapsed() < CLAIMS_WINDOW);
        if self.claims_by_code.len() >= limit {
            return Err(say!(
                "Many new players have come with the code just now. Try again in a few minutes"
            ));
        }
        self.claims_by_code.push_back((Instant::now(), subnet(ip)));
        Ok(())
    }

    /// Somebody lets a guest rule with them. Newcomers count like those who claim a realm, or one stranger who lets themselves in
    /// again and again would soon have all the seats.
    fn share(&mut self, conn: ConnId) -> Result<(), String> {
        let new = self.conns.get(&conn).filter(|c| {
            let account = self.sessions.accounts.get(&c.hello.token);
            c.hello.peer.guest && account.is_none_or(|a| a.ruled.is_empty())
        });
        new.map(|c| c.hello.peer).map_or(Ok(()), |peer| self.claim(peer))
    }

    /// The realm that a scenario keeps for the next one to come.
    fn take_seat(&mut self, peer: Peer) -> Result<CivId, String> {
        let seat = self.sim.open_seat().ok_or_else(|| say!("Somebody else was quicker"))?;
        self.claim(peer)?;
        Ok(seat)
    }

    /// `None` if the world is full, which does not count as a claim.
    fn found(&mut self, peer: Peer, culture: Culture) -> Result<Option<CivId>, String> {
        if peer.guest && self.no_room.is_some_and(|at| at.elapsed() < NO_ROOM) {
            return Ok(None);
        }
        self.claim(peer)?;
        let taken = self.sim.names_in_use();
        let names = culture.def().town_names.iter().map(|n| n.to_string());
        let more = (2..).flat_map(|n| culture.def().town_names.iter().map(move |t| format!("{t} {n}")));
        let name = names.chain(more).find(|n| !taken.contains(n)).unwrap_or_default();
        let spec = CivSpec {
            name,
            culture,
            controller: Controller::Human,
        };
        self.collect_events();
        let civ = self.sim.spawn_civ(spec);
        // We announce newcomers ourselves, by the name of their ruler.
        let mut events = self.sim.drain_events();
        events.retain(|e| !matches!(e, SimEvent::Notice(Audience::All, _)));
        if let Some(civ) = civ {
            // Only realms with a view hear anything, and the first words are for the newcomer.
            self.refresh_view(civ, false);
        }
        self.pass_on(events);
        if let (None, Some(times)) = (civ, self.claims.get_mut(&subnet(peer.ip))) {
            times.pop_back();
            if peer.guest {
                self.no_room = Some(Instant::now());
                self.claims_by_code.pop_back();
            }
        }
        Ok(civ)
    }

    fn ask_to_co_rule(&mut self, conn: ConnId, civ: CivId) -> Result<(), String> {
        let Some(c) = self.conns.get_mut(&conn) else {
            return Ok(());
        };
        if matches!(c.stage, Stage::Asking(to, _) if to == civ) {
            return Ok(());
        }
        if c.stage == Stage::Playing {
            // Asking means letting go of the old throne first would be a trap; keep it and send them to the lobby.
            return Err(say!("Leave your realm before asking to share another"));
        }
        if !c.hello.peer.local {
            let now = Instant::now();
            let cooldown = self.shared.tuning.co_rule_cooldown;
            self.asked.retain(|_, a| now.duration_since(a.at) < cooldown);
            let Peer { ip, guest, .. } = c.hello.peer;
            let key = (subnet(ip), civ);
            // Whoever joins with the code again has another address.
            let by_code = self.asked.iter().filter(|(k, a)| k.1 == civ && a.guest).count();
            if self.asked.contains_key(&key) || guest && by_code >= ASKED_BY_CODE {
                return Err(say!("They were asked only a moment ago. Give them a little time"));
            }
            self.asked.insert(key, Asked { at: now, guest });
        }
        let taken = names(&self.players);
        c.stage = Stage::Asking(civ, Instant::now());
        c.hello.out.send(&ServerMsg::CoRulePending { civ });
        let request = ServerMsg::CoRuleRequest {
            player: c.player,
            name: player_name(&c.hello.name, &taken),
        };
        self.tell_civ(civ, &request);
        Ok(())
    }

    /// Puts a player on a throne and starts streaming.
    fn admit(&mut self, conn: ConnId, civ: CivId, entry: Entry) {
        let Some(c) = self.conns.get_mut(&conn) else { return };
        c.stage = Stage::Playing;
        let (id, token, out, raw_name) = (c.player, c.hello.token, c.hello.out.clone(), c.hello.name.clone());
        let (ping_ms, Peer { local, guest, ip: from }) = (c.hello.ping_ms.clone(), c.hello.peer);

        // Reconnecting within the grace period is nobody else's business.
        let mut seamless = false;
        if let Some(old) = self.players.get(&id) {
            if let Link::Up { conn: stale, out, .. } = &old.link
                && *stale != conn
            {
                out.goodbye(&say!("You joined from somewhere else"));
                self.conns.remove(stale);
            }
            seamless = old.civ == civ;
            if !seamless {
                self.dethrone(id);
            }
            self.players.remove(&id);
        }

        let name = player_name(&raw_name, &names(&self.players));
        let others = rulers(&self.players, civ);
        if matches!(entry, Entry::TookOver | Entry::Assigned) {
            self.revoke_claims(civ);
        }
        self.sessions.last_ruled.insert(civ, self.clock.now());
        let account = self.sessions.accounts.entry(token).or_default();
        account.civ = Some(civ);
        account.lost = None;
        if !account.ruled.contains(&civ) {
            account.ruled.push(civ);
        }
        self.sim.set_controller(civ, Controller::Human);

        let start = self
            .sim
            .capital(civ)
            .unwrap_or(TilePos::new(self.sim.size().0 / 2, self.sim.size().1 / 2));
        let link = Link::Up {
            conn,
            out: out.clone(),
            ping_ms,
            local,
        };
        let player = Player {
            name: name.clone(),
            civ,
            link,
            sync: PlayerSync::new(start),
            cursor: None,
            cursors_sent: 0,
            guest,
            from,
            due: Due::default(),
            curious: [None, None],
        };
        self.players.insert(id, player);
        // A solo game opened to friends is shared from the moment one shows up.
        if self.online().count() > 1 {
            self.chosen_speed = 1;
        }

        let (map_w, map_h) = self.sim.size();
        let host = self.host() == Some(id);
        let resumed = entry == Entry::Returned;
        out.send(&ServerMsg::Welcome {
            player: id,
            civ,
            map_w,
            map_h,
            start,
            host,
            resumed,
        });
        // To everyone, because arriving can change the speed, and later changes are told relative to this.
        self.world = WorldInfo {
            speed: self.speed(),
            ..self.sim.world_info()
        };
        self.tell_all(&ServerMsg::World(self.world));
        self.civs_due = true;
        self.players_changed = true;
        // Do not wait for the next update: the first look at the world should be immediate.
        self.refresh_view(civ, true);
        if let (Some(p), Some(view)) = (self.players.get_mut(&id), self.views.get(&civ)) {
            p.sync.send(view, self.sim.tick(), &out);
        }
        // Always last of the first look: clients take it as the sign that they have seen everything.
        out.send(&self.market_msg());
        let away = self.sessions.away.remove(&civ).filter(|_| entry == Entry::Returned);
        let news = away.map(|a| a.report(&self.sim, civ)).unwrap_or_default();
        if !news.is_empty() {
            out.send(&ServerMsg::Notices(news));
        }
        let taken = names(&self.players);
        for c in self
            .conns
            .values()
            .filter(|c| matches!(c.stage, Stage::Asking(to, _) if to == civ))
        {
            out.send(&ServerMsg::CoRuleRequest {
                player: c.player,
                name: player_name(&c.hello.name, &taken),
            });
        }

        let realm = self.civ_name(civ);
        if seamless {
            tracing::info!("{name} is back in {realm}");
            return;
        }
        self.announce(
            id,
            match entry {
                Entry::Returned => say!("{name} has returned to {realm}", name, realm),
                Entry::Founded => say!("{name} has founded {realm}", name, realm),
                Entry::TookOver | Entry::Assigned => say!("{name} now rules {realm}", name, realm),
                Entry::CoRules => say!(
                    "{name} now rules {realm} alongside {others}",
                    name,
                    realm,
                    others = words(&others)
                ),
            },
        );
    }

    /// However they go, they are remembered from now on for [`REMEMBERED`], so that they can still be removed.
    fn part_with(&mut self, conn: ConnId) -> Option<Conn> {
        let c = self.conns.remove(&conn)?;
        if let Some(known) = self.seen.get_mut(&subnet(c.hello.peer.ip)) {
            known.at = Instant::now();
        }
        Some(c)
    }

    fn leave(&mut self, conn: ConnId) {
        let Some(c) = self.part_with(conn) else { return };
        c.hello.out.close();
        if c.stage == Stage::Playing {
            self.dethrone(c.player);
            self.after_departure();
        }
        self.forget_stranger(&c);
    }

    /// Ids are kept only for people who have ruled something.
    fn forget_stranger(&mut self, c: &Conn) {
        let token = &c.hello.token;
        if !self.sessions.accounts.contains_key(token) && !self.conns.values().any(|o| o.player == c.player) {
            self.ids.remove(token);
        }
    }

    /// Lost without a word; keep the seat warm for a while.
    fn disconnected(&mut self, conn: ConnId) {
        let Some(c) = self.part_with(conn) else { return };
        if let Some(p) = self.players.get_mut(&c.player)
            && matches!(p.link, Link::Up { conn: current, .. } if current == conn)
        {
            tracing::info!("{} lost connection", p.name);
            p.link = Link::Down { since: Instant::now() };
            p.cursor = None;
            let civ = p.civ;
            self.note_absence(civ);
            self.after_departure();
        }
        self.forget_stranger(&c);
    }

    fn after_departure(&mut self) {
        self.players_changed = true;
        self.civs_due = true;
        if !self.cfg.solo && self.online().next().is_none() {
            self.chosen_speed = 1;
        }
    }

    /// From when no ruler is connected, bad news is kept for their return.
    fn note_absence(&mut self, civ: CivId) {
        if self.outs_of(civ).next().is_none()
            && !self.sessions.away.contains_key(&civ)
            && let Some(away) = Away::new(&self.sim, civ)
        {
            self.sessions.away.insert(civ, away);
        }
    }

    /// Ends a player's rule. The realm goes to a steward unless others still rule it.
    fn dethrone(&mut self, id: PlayerId) {
        let Some(p) = self.players.remove(&id) else { return };
        self.note_absence(p.civ);
        let realm = self.civ_name(p.civ);
        if self.civ_info(p.civ).is_none_or(|c| c.ruler == Ruler::Fallen) {
            self.announce(id, say!("{name} has left the ruins of {realm}", name = p.name, realm));
        } else if self.players.values().any(|o| o.civ == p.civ) {
            self.announce(id, say!("{name} has left {realm}", name = p.name, realm));
        } else {
            self.sim.set_controller(p.civ, Controller::Steward);
            self.announce(
                id,
                say!(
                    "{name} has left {realm} in the hands of a steward",
                    name = p.name,
                    realm
                ),
            );
        }
    }

    /// Whoever ruled this realm before it was abandoned has no right to it any more.
    fn revoke_claims(&mut self, civ: CivId) {
        let realm = self.civ_name(civ);
        for account in self.sessions.accounts.values_mut() {
            account.ruled.retain(|c| *c != civ);
            if account.civ == Some(civ) {
                account.civ = None;
                account.lost = Some(realm.clone());
            }
        }
    }

    /// Gives realms whose rulers have not been seen for long to the AI. They can still return until someone takes over.
    fn give_up_abandoned(&mut self) {
        let limit = self.cfg.abandon_after.as_millis() as u64;
        if self.cfg.solo || limit == 0 {
            return;
        }
        let now = self.clock.now();
        for civ in self.online().map(|(_, p)| p.civ).collect::<Vec<_>>() {
            self.sessions.last_ruled.insert(civ, now);
        }
        for c in self.sim.lobby().into_iter().filter(|c| c.ruler == Ruler::Steward) {
            let seen = *self.sessions.last_ruled.entry(c.id).or_insert(now);
            if now.saturating_sub(seen) >= limit {
                self.abandon(c);
            }
        }
    }

    fn abandon(&mut self, realm: LobbyCiv) {
        self.sim.set_controller(realm.id, Controller::Ai);
        self.civs_due = true;
        let text = say!("{realm} has been abandoned and awaits a new ruler", realm = realm.name);
        tracing::info!("{}", english(&text));
        let notice = Notice {
            kind: NoticeKind::Info,
            text,
            at: None,
        };
        self.tell_all(&ServerMsg::Notices(vec![notice]));
    }

    fn expire(&mut self, now: Instant) {
        let tuning = &self.shared.tuning;
        let expired = |p: &Player| matches!(p.link, Link::Down { since } if now - since >= tuning.grace);
        let gone: Vec<PlayerId> = self
            .players
            .iter()
            .filter(|(_, p)| expired(p))
            .map(|(id, _)| *id)
            .collect();
        let asked_out = |c: &Conn| match c.stage {
            Stage::Asking(civ, since) => now - since >= tuning.co_rule_timeout || self.outs_of(civ).next().is_none(),
            _ => false,
        };
        let unanswered: Vec<ConnId> = self
            .conns
            .iter()
            .filter(|(_, c)| asked_out(c))
            .map(|(id, _)| *id)
            .collect();
        for id in gone {
            self.dethrone(id);
            self.after_departure();
        }
        for conn in unanswered {
            self.refuse_join(conn, &say!("Nobody answered your request to share the throne"));
        }
    }

    // ---- saving ----

    fn pack_sessions(&self) -> Result<Vec<u8>> {
        let mut sessions = self.sessions.clone();
        sessions.saved_at = self.clock.now();
        for (civ, view) in &self.views {
            remember(&mut sessions, *civ, view);
        }
        sessions.pack()
    }

    /// Serialises here, writes elsewhere.
    fn autosave(&mut self) {
        let now = Instant::now();
        self.next_save = now + Duration::from_secs(self.cfg.autosave_secs.max(1).into());
        let Some(store) = self.store.clone() else { return };
        if self.saving.as_ref().is_some_and(|s| !s.is_finished()) {
            tracing::warn!("the previous save is still being written, skipping this one");
            return;
        }
        if self.failed_steps > 0 {
            return;
        }
        let Some((sessions, sim)) = self.snapshot() else { return };
        tracing::debug!("serialised {} kB in {:?}", sim.len() / 1024, now.elapsed());
        self.saving = Some(tokio::task::spawn_blocking(move || {
            match store.write(&sessions, &sim) {
                Ok(()) => tracing::debug!("saved"),
                Err(e) => tracing::error!("saving failed: {}", in_english(&e)),
            }
        }));
    }

    fn snapshot(&self) -> Option<(Vec<u8>, Vec<u8>)> {
        let sim = catch_unwind(AssertUnwindSafe(|| self.sim.save()));
        match (self.pack_sessions(), sim) {
            (Ok(sessions), Ok(sim)) => Some((sessions, sim)),
            _ => {
                tracing::error!("saving failed: the world could not be serialised");
                None
            }
        }
    }

    async fn shut_down(mut self) {
        let broken = self.failed_steps >= MAX_FAILED_STEPS;
        // A dedicated server that stops is usually being restarted or updated; a player who quits is not coming back
        // in a minute.
        let (reason, back_soon) = match (broken, self.cfg.solo) {
            (true, solo) => (say!("The server ran into a problem"), !solo),
            (false, true) => (
                say!("The host has closed this world. It is saved, so you can return when they open it again."),
                false,
            ),
            (false, false) => (say!("The server is shutting down"), true),
        };
        for c in self.conns.values() {
            c.hello.out.hang_up(&reason, back_soon);
        }
        if let Some(saving) = self.saving.take() {
            let _ = saving.await;
        }
        if broken {
            tracing::error!("the simulation keeps failing; stopping without saving over the last good state");
        } else if let Some(store) = &self.store
            && let Some((sessions, sim)) = self.snapshot()
        {
            match store.write(&sessions, &sim) {
                Ok(()) => tracing::info!("world saved"),
                Err(e) => tracing::error!("saving failed: {}", in_english(&e)),
            }
        }
        // Everybody who hears it hangs up at once, so only somebody who is behind takes any of this time.
        let _ = timeout(FAREWELL, async {
            for c in self.conns.values() {
                c.hello.out.closed().await;
            }
        })
        .await;
    }
}

/// Lowercase names of everyone in the game.
fn names(players: &BTreeMap<PlayerId, Player>) -> Vec<String> {
    players.values().map(|p| p.name.to_lowercase()).collect()
}

fn rulers(players: &BTreeMap<PlayerId, Player>, civ: CivId) -> Vec<String> {
    players
        .values()
        .filter(|p| p.civ == civ && p.out().is_some())
        .map(|p| p.name.clone())
        .collect()
}

fn remember(sessions: &mut Sessions, civ: CivId, view: &CivView) {
    sessions.memories.retain(|m| m.0 != civ);
    sessions.memories.push((civ, view.save()));
}

/// Prefers AI realms at peace, then those closest to the median score: neither doomed nor a gift.
fn pick_vacant(civs: &[LobbyCiv], at_war: impl Fn(CivId) -> bool) -> Option<CivId> {
    let mut scores: Vec<u32> = civs
        .iter()
        .filter(|c| c.ruler != Ruler::Fallen)
        .map(|c| c.score)
        .collect();
    scores.sort_unstable();
    let median = *scores.get(scores.len() / 2)?;
    civs.iter()
        .filter(|c| c.ruler == Ruler::Ai)
        .min_by_key(|c| (at_war(c.id), c.score.abs_diff(median)))
        .map(|c| c.id)
}

/// Different for every world, even when two of them grow from the same seed.
fn world_id() -> u64 {
    use std::hash::{BuildHasher, RandomState};
    RandomState::new().hash_one(std::time::SystemTime::now())
}

/// The packs of a world as they are sent, with what the lobby says about them.
fn pack_up(l: &Loadout) -> Vec<(PackInfo, Vec<u8>)> {
    let info = |r: hm_mods::Ref| PackInfo {
        name: r.name,
        version: r.version,
        scenario: r.kind == hm_mods::Kind::Scenario,
        size: r.size,
        hash: r.hash.0,
    };
    l.packs().into_iter().map(|(r, bytes)| (info(r), bytes)).collect()
}

fn on_map(sim: &Sim, at: Pos) -> Option<Pos> {
    let (w, h) = sim.size();
    (at.x.is_finite() && at.y.is_finite()).then(|| Pos::new(at.x.clamp(0.0, w as f32), at.y.clamp(0.0, h as f32)))
}

fn is_diplomacy(cmd: &Command) -> bool {
    matches!(
        cmd,
        Command::Respond { .. } | Command::DeclareWar { .. } | Command::BreakPact { .. } | Command::SendGift { .. }
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Tuning, net::IpCounts};
    use hm_content::Age;
    use tokio_tungstenite::tungstenite::Message;

    /// A game without sockets, driven by hand.
    fn game(max_players: u32) -> Game {
        let cfg = ServerConfig {
            max_players,
            sim: hm_sim::SimConfig {
                width: 128,
                height: 128,
                ai_civs: 0,
                raiders: false,
                ..Default::default()
            },
            ..ServerConfig::default()
        };
        let shared = Shared {
            password: None,
            guesses: Default::default(),
            solo: cfg.solo,
            max_players: max_players.into(),
            tuning: Tuning::default(),
            ips: IpCounts::default(),
            last_conn: Default::default(),
            stats: Arc::default(),
            world: Default::default(),
            guest_seats: 4.into(),
            guests: Default::default(),
            unwelcome: Default::default(),
            banished: Default::default(),
        };
        Game::new(&cfg, Arc::new(shared)).unwrap()
    }

    struct Seat {
        conn: ConnId,
        queue: mpsc::Receiver<Message>,
    }

    impl Seat {
        /// Player `n` says hello over a new connection, from an address of their own.
        fn new(game: &mut Game, conn: ConnId, n: u8) -> Self {
            let (out, queue) = Outbox::new();
            let hello = Greeting {
                token: [n; 32],
                name: format!("P{n}"),
                culture: Culture::Aldermoor,
                peer: Peer {
                    ip: [10, 0, 0, n].into(),
                    local: false,
                    guest: false,
                },
                out,
                ping_ms: Arc::default(),
            };
            game.handle(ToGame::Hello { conn, hello });
            Self { conn, queue }
        }

        fn send(&self, game: &mut Game, msg: ClientMsg) {
            game.handle(ToGame::Msg(self.conn, msg));
        }

        fn join(&mut self, game: &mut Game, mode: JoinMode) -> CivId {
            self.send(game, ClientMsg::Join(mode));
            let civ = |m| match m {
                ServerMsg::Welcome { civ, .. } => Some(civ),
                _ => None,
            };
            self.heard().into_iter().find_map(civ).expect("welcome")
        }

        fn heard(&mut self) -> Vec<ServerMsg> {
            std::iter::from_fn(|| self.queue.try_recv().ok())
                .filter_map(|m| {
                    let bytes = m.into_data();
                    let mut msg = decode(&bytes).ok()?;
                    bound(&mut msg);
                    assert!(encode(&msg)[..] == bytes[..], "clients would cut this: {msg:?}");
                    Some(msg)
                })
                .collect()
        }

        /// Notices and refusals since the last look.
        fn told(&mut self) -> Vec<String> {
            let texts = |m| match m {
                ServerMsg::Notices(n) => n.into_iter().map(|n| n.text).collect(),
                ServerMsg::Refused { reason } => vec![reason],
                _ => vec![],
            };
            self.heard().into_iter().flat_map(texts).map(|t| english(&t)).collect()
        }
    }

    /// However long they have been here, and however they have gone.
    #[tokio::test]
    async fn guests_are_remembered_from_when_they_go() {
        for politely in [true, false] {
            let mut g = game(9);
            let ip = |n: usize| IpAddr::from([10, 1, (n / 200) as u8, (n % 200) as u8]);
            let hello = |g: &mut Game, conn: usize, key: usize| {
                let (out, _) = Outbox::new();
                let mut token = [0; 32];
                token[..8].copy_from_slice(&key.to_le_bytes());
                let hello = Greeting {
                    token,
                    name: "Eve".into(),
                    culture: Culture::Aldermoor,
                    peer: Peer {
                        ip: ip(conn),
                        local: false,
                        guest: true,
                    },
                    out,
                    ping_ms: Arc::default(),
                };
                let conn = conn as ConnId;
                g.handle(ToGame::Hello { conn, hello });
                g.conns.contains_key(&conn)
            };
            assert!(hello(&mut g, 0, 1));
            // Not every system can count back to before it was started.
            let Some(long_ago) = Instant::now().checked_sub(REMEMBERED) else {
                return;
            };
            g.seen.values_mut().for_each(|k| k.at = long_ago);
            if politely {
                g.handle(ToGame::Msg(0, ClientMsg::Leave));
            }
            g.handle(ToGame::Gone(0));
            for n in 1..=GUESTS_KNOWN {
                assert!(hello(&mut g, n, n + 1));
                g.handle(ToGame::Gone(n as ConnId));
            }
            g.banish(ip(0));
            assert!(!hello(&mut g, GUESTS_KNOWN + 1, 1), "politely: {politely}");
        }
    }

    #[tokio::test]
    async fn heirs_of_a_fallen_realm_are_told() {
        let mut g = game(9);
        let mut ana = Seat::new(&mut g, 1, 1);
        let mut bob = Seat::new(&mut g, 2, 2);
        bob.join(&mut g, JoinMode::Auto);
        let old = ana.join(&mut g, JoinMode::Auto);
        let name = g.civ_name(old);
        g.handle(ToGame::Gone(1));
        g.sim.fall(old);
        g.update();
        bob.told();

        let mut ana = Seat::new(&mut g, 3, 1);
        ana.send(&mut g, ClientMsg::Join(JoinMode::TakeOver(old)));
        assert_eq!(ana.told(), ["That realm has fallen"]);
        ana.send(&mut g, ClientMsg::Join(JoinMode::Auto));
        let told = ana.told();
        assert!(
            told.contains(&format!("{name} has fallen, so you start afresh.")),
            "{told:?}"
        );
        let told = bob.told();
        assert!(told.contains(&format!("P1 has left the ruins of {name}")), "{told:?}");
    }

    #[tokio::test]
    async fn being_let_in_needs_a_free_seat() {
        let mut g = game(2);
        let mut ana = Seat::new(&mut g, 1, 1);
        let civ = ana.join(&mut g, JoinMode::Auto);
        let mut asking: Vec<_> = (2..=4).map(|n| Seat::new(&mut g, n.into(), n)).collect();
        for s in &asking {
            s.send(&mut g, ClientMsg::Join(JoinMode::CoRule(civ)));
        }
        for m in ana.heard() {
            if let ServerMsg::CoRuleRequest { player, .. } = m {
                ana.send(&mut g, ClientMsg::AnswerCoRule { player, accept: true });
            }
        }
        assert_eq!(g.players.len(), 2);
        assert!(!asking[0].told().contains(&SERVER_FULL.into()));
        assert_eq!(asking[1].told(), [SERVER_FULL]);
        assert_eq!(asking[2].told(), [SERVER_FULL]);
    }

    #[tokio::test]
    async fn rulers_are_not_pestered() {
        let mut g = game(9);
        let mut ana = Seat::new(&mut g, 1, 1);
        let civ = ana.join(&mut g, JoinMode::Auto);
        let mut asker = PlayerId(0);
        for conn in 2..6 {
            let mut eve = Seat::new(&mut g, conn, 2);
            eve.send(&mut g, ClientMsg::Join(JoinMode::CoRule(civ)));
            assert_eq!(
                eve.told().len(),
                usize::from(conn > 2),
                "refused from the second time on"
            );
            asker = g.conns[&conn].player;
            g.handle(ToGame::Gone(conn));
        }
        let requests = |m: &ServerMsg| matches!(m, ServerMsg::CoRuleRequest { .. });
        assert_eq!(ana.heard().iter().filter(|m| requests(m)).count(), 1);
        // Eve has left meanwhile.
        let player = asker;
        ana.send(&mut g, ClientMsg::AnswerCoRule { player, accept: true });
        assert_eq!(ana.told(), ["They are no longer waiting to share your throne"]);
    }

    #[tokio::test]
    async fn trouble_while_out_of_touch_is_remembered() {
        let mut g = game(9);
        let mut ana = Seat::new(&mut g, 1, 1);
        let civ = ana.join(&mut g, JoinMode::Auto);
        g.handle(ToGame::Gone(1));
        g.update();
        let raid = Notice {
            kind: NoticeKind::Danger,
            text: "Raiders!".into(),
            at: None,
        };
        g.pass_on(vec![SimEvent::Notice(Audience::Civ(civ), raid)]);
        // Still within the grace period.
        assert_eq!(g.players.len(), 1);
        let mut ana = Seat::new(&mut g, 2, 1);
        ana.send(&mut g, ClientMsg::Join(JoinMode::Auto));
        let told = ana.told();
        assert!(
            told.iter().any(|t| t == "Trouble while you were away: Raiders!"),
            "{told:?}"
        );
    }

    #[test]
    fn newcomers_get_a_middling_realm_at_peace() {
        let civ = |id, ruler, score| LobbyCiv {
            id: CivId(id),
            name: String::new(),
            culture: Culture::Aldermoor,
            color: 0,
            ruler,
            rulers: vec![],
            age: Age::Hearth,
            score,
            population: 0,
        };
        use Ruler::*;
        let civs = [
            civ(0, Ai, 900),
            civ(1, Ai, 100),
            civ(2, Human, 95),
            civ(3, Ai, 80),
            civ(4, Ai, 5),
            civ(5, Fallen, 0),
        ];
        assert_eq!(pick_vacant(&civs, |_| false), Some(CivId(1)));
        assert_eq!(pick_vacant(&civs, |c| c.0 == 1), Some(CivId(3)));
        assert_eq!(pick_vacant(&civs, |_| true), Some(CivId(1)));
        assert_eq!(pick_vacant(&civs[2..3], |_| false), None);
        assert_eq!(pick_vacant(&[], |_| false), None);
    }
}
