//! What a client believes of a server, which may be a stranger's.
//!
//! [`bound`] goes over every message as soon as it is decoded and cuts whatever is longer than our own server would ever send it, so
//! nothing behind it has to be prepared for a name like a book or for a million of anything. Nobody with an honest server notices.
//!
//! Everything is taken apart by name, without `..` and without a wildcard: whoever adds a message or a field cannot forget it here.
//! What is a number, or one of a few kinds, has `_`.

use crate::*;
use hm_content::*;

/// Living realms in one world.
pub const MAX_CIVS: usize = 16;
/// Realms there have ever been, for a client. If there are more, those are left out that fell first.
const REALMS: usize = 512;
/// Events in a chronicle, and measurements of each realm.
pub const MAX_EVENTS: usize = 400;
pub const MAX_POINTS: usize = 160;
/// Effects for a realm in one update, more would only be noise. Then tiles and entities of a kind in one message.
pub const FX_PER_FRAME: usize = 128;
pub const TILES_PER_FRAME: usize = 4096;
pub const ENTITIES_PER_FRAME: usize = 256;
/// People in one world, as `--max-players` has it.
pub const MAX_PLAYERS: usize = 1000;
/// Lists that have no limit in the simulation, but never come near these.
const FEW: usize = 8;
const DOZENS: usize = 64;
/// As many quarrels and friendships as a realm can have, and as many graves: those of its own people and of every realm whose land it
/// has taken.
const BONDS: usize = 24;
const GRAVES: usize = MAX_CIVS * STONES_MOST;
const SOME: usize = 128;
const MANY: usize = 512;
/// Stones of realms that have fallen stay.
const STONES: usize = 4 * MAX_CIVS * STONES_MOST;
/// Ids are only looked up.
const IDS: usize = 65_536;

/// Bytes of what is a name or a few words, of a remark in a list, of a line or two, and of what may be a story. A text of a mod has up to
/// 700 letters, which can take four bytes each.
const WORDS: usize = 256;
const REMARK: usize = 400;
const LINE: usize = 1024;
const STORY: usize = 4 * 1024;
/// Bytes that the chronicle may have in texts beyond a few words.
const LONG_STORIES: usize = 32 * 1024;
const TEXT: usize = 8 * 1024;

/// Cuts what is beyond all bounds.
pub fn bound(msg: &mut ServerMsg) {
    match msg {
        ServerMsg::Refused { reason } => text(reason),
        ServerMsg::Lobby(lobby) => lobby.bound(),
        // One more than there may be, so that whoever counts them still sees that it is wrong.
        ServerMsg::PackPart {
            pack: _,
            part: _,
            bytes,
        } => few(bytes, PACK_PART + 1),
        ServerMsg::CoRulePending { civ: _ } => {}
        ServerMsg::Welcome {
            player: _,
            civ: _,
            map_w: _,
            map_h: _,
            start: _,
            host: _,
            resumed: _,
        } => {}
        ServerMsg::Tiles(tiles) => few(tiles, TILES_PER_FRAME),
        // At worst a byte for each tile.
        ServerMsg::Sight(packed) => few(packed, usize::from(MAX_MAP_SIDE).pow(2)),
        ServerMsg::Entities {
            tick: _,
            buildings,
            buildings_gone,
            units,
            units_gone,
            pois,
            pois_gone,
        } => {
            all(buildings, ENTITIES_PER_FRAME);
            few(buildings_gone, IDS);
            all(units, ENTITIES_PER_FRAME);
            few(units_gone, IDS);
            few(pois, ENTITIES_PER_FRAME);
            few(pois_gone, IDS);
        }
        ServerMsg::Own(own) => own.bound(),
        ServerMsg::Civs(civs) => {
            let mut over = civs.len().saturating_sub(REALMS);
            civs.retain(|c| {
                let out = over > 0 && c.ruler == Ruler::Fallen;
                over -= usize::from(out);
                !out
            });
            all(civs, REALMS);
            rulers(civs.iter_mut().map(|c| &mut c.rulers));
        }
        ServerMsg::Chronicle(chronicle) => chronicle.bound(),
        ServerMsg::World(WorldInfo {
            tick: _,
            season: _,
            year: _,
            time_of_day: _,
            weather: _,
            speed: _,
        }) => {}
        ServerMsg::Nature(nature) => nature.bound(),
        ServerMsg::Folk(folk) => folk.bound(),
        ServerMsg::Heroes(heroes) => heroes.bound(),
        ServerMsg::Parties(parties) => all(parties, MANY),
        ServerMsg::Places(places) => all(places, MAX_PLACES),
        ServerMsg::Person { id: _, person } => {
            if let Some(p) = person {
                p.bound();
            }
        }
        ServerMsg::Market { prices, history } => {
            few(prices, Resource::COUNT);
            few(history, Resource::COUNT);
            history.iter_mut().for_each(|h| few(h, SOME));
        }
        ServerMsg::Notices(notices) => {
            all(notices, SOME);
        }
        ServerMsg::Fx(fx) => few(fx, FX_PER_FRAME),
        ServerMsg::CommandResult { seq: _, result: _ } => {}
        ServerMsg::Chat {
            from,
            color: _,
            channel: _,
            text,
        } => {
            player(from);
            written(text, MAX_CHAT_LEN);
        }
        ServerMsg::MapPing { from, color: _, at: _ } => player(from),
        ServerMsg::CoRuleRequest { player: _, name } => player(name),
        ServerMsg::Cursors(cursors) => {
            few(cursors, SOME);
            cursors.iter_mut().for_each(|(_, name, _)| player(name));
        }
        ServerMsg::PlayerList(players) => all(players, MAX_PLAYERS),
        ServerMsg::Pong { nonce: _ } => {}
        ServerMsg::Goodbye { reason, back_soon: _ } => text(reason),
        ServerMsg::Challenge {
            world: _,
            nonce: _,
            deed,
            lasting: _,
        } => few(deed, SOME),
    }
}

fn cut(s: &mut String, most: usize) {
    s.truncate(s.floor_char_boundary(most));
}
fn letters(s: &mut String, most: usize) {
    if let Some((end, _)) = s.char_indices().nth(most) {
        s.truncate(end);
    }
}
/// What people write themselves, which is never a message in the sense of `hm_words`: those could say a lot in a few letters.
fn written(s: &mut String, most: usize) {
    letters(s, most);
    s.retain(|c| !c.is_control());
}
fn player(name: &mut String) {
    written(name, MAX_NAME_LEN);
}
fn words(s: &mut String) {
    cut(s, WORDS);
}
fn remark(s: &mut String) {
    cut(s, REMARK);
}
fn line(s: &mut String) {
    cut(s, LINE);
}
fn story(s: &mut String) {
    cut(s, STORY);
}
fn text(s: &mut String) {
    cut(s, TEXT);
}

/// Something with texts or lists in it.
trait Bound {
    fn bound(&mut self);
}

/// Room for a million must not stay where only a few are left: the message may have to wait.
fn few<T>(list: &mut Vec<T>, most: usize) {
    if list.len() > most {
        list.truncate(most);
        list.shrink_to_fit();
    }
}

fn all<T: Bound>(list: &mut Vec<T>, most: usize) {
    few(list, most);
    list.iter_mut().for_each(Bound::bound);
}
/// The same for lists with the oldest first.
fn latest<T: Bound>(list: &mut Vec<T>, most: usize) {
    list.drain(..list.len().saturating_sub(most));
    list.shrink_to_fit();
    all(list, most);
}
fn lines(list: &mut Vec<String>, most: usize) {
    few(list, most);
    list.iter_mut().for_each(line);
}
fn factors<T>(list: &mut Vec<(String, T)>) {
    // All of them stand in one window, and none has more than a few words.
    let mut left = STORY;
    few(list, DOZENS);
    for (what, _) in list {
        words(what);
        cut(what, left);
        left -= what.len();
    }
}
/// Everybody rules one realm only.
fn rulers<'a>(realms: impl Iterator<Item = &'a mut Vec<String>>) {
    let mut left = MAX_PLAYERS;
    for names in realms {
        few(names, left);
        left -= names.len();
        names.iter_mut().for_each(player);
    }
}

/// `bound!(Type { fields }: what to do)`, for all fields there are.
macro_rules! bound {
    ($($name:ident { $($field:tt)* } $body:block)+) => {$(
        impl Bound for $name {
            fn bound(&mut self) {
                let $name { $($field)* } = self;
                $body
            }
        }
    )+};
}

bound! {
    Lobby { server_name, players: _, max_players: _, year: _, season: _, civs, yours: _, scenario: _, map, packs } {
        words(server_name);
        all(civs, MAX_CIVS);
        rulers(civs.iter_mut().map(|c| &mut c.rulers));
        map.iter_mut().for_each(words);
        // One more than there may be, as above.
        all(packs, MAX_PACK_COUNT + 1);
    }
    LobbyCiv { id: _, name, culture: _, color: _, ruler: _, rulers: _, age: _, score: _, population: _ } {
        words(name);
    }
    PackInfo { name, version, scenario: _, size: _, hash: _ } {
        words(name);
        words(version);
    }
    PlayerInfo { id: _, name, civ: _, ping_ms: _, host: _ } {
        player(name);
    }
    Notice { kind: _, text: said, at: _ } {
        text(said);
    }

    BuildingView {
        id: _, kind: _, owner: _, at: _, tier: _, hp: _, max_hp: _, state: _, name, focus: _, faith: _, detail
    } {
        name.iter_mut().for_each(words);
        detail.iter_mut().for_each(Bound::bound);
    }
    BuildingDetail {
        workers: _, workers_wanted: _, priority: _, efficiency: _, progress: _, flows, residents: _, capacity: _, services, missing,
        queue, train_progress: _, rally: _, trouble: _
    } {
        few(flows, Resource::COUNT);
        few(services, Service::COUNT);
        few(missing, Service::COUNT);
        few(queue, DOZENS);
    }
    UnitView {
        id: _, kind: _, owner: _, pos: _, hp: _, max_hp: _, activity: _, target: _, stance: _, rank: _, cargo
    } {
        few(cargo, DOZENS);
    }

    OwnCiv {
        stock, rates, storage: _, population: _, housing: _, employed: _, jobs: _, builders: _, happiness: _, happiness_factors, health: _,
        health_factors, growth: _, knowledge_rate: _, culture: _, culture_rate: _, researching: _, research_points: _, research_queue,
        known, policies, taxes: _, festival_ticks: _, festival_cooldown: _, upkeep: _, score: _, routes, offers, dilemma: _, objectives,
        protected_ticks: _, modifiers, life, faith, agents, trial
    } {
        few(stock, Resource::COUNT);
        few(rates, Resource::COUNT);
        factors(happiness_factors);
        factors(health_factors);
        few(research_queue, Tech::COUNT);
        few(known, Tech::COUNT);
        few(policies, Policy::COUNT);
        all(routes, DOZENS);
        all(offers, DOZENS);
        all(objectives, FEW);
        factors(modifiers);
        life.bound();
        faith.bound();
        agents.bound();
        trial.iter_mut().for_each(Bound::bound);
    }
    RouteView { id: _, caravan: _, from: _, to: _, label, gold_per_minute: _, by_sea: _ } {
        words(label);
    }
    OfferView { id: _, from: _, to: _, deal, ticks_left: _ } {
        match deal {
            Deal::Peace | Deal::NonAggression | Deal::TradePact | Deal::Alliance => {}
            Deal::Exchange { give, take } => {
                few(give, Resource::COUNT);
                few(take, Resource::COUNT);
            }
            Deal::Relic { relic: _, gold: _ } => {}
        }
    }
    ObjectiveView { id, title, hint, progress: _, goal: _, reward } {
        words(id);
        line(title);
        story(hint);
        line(reward);
    }
    TrialView {
        scenario: _, world: _, elapsed: _, value: _, medal: _, over: _, waves: _, next_wave: _, other, beaten: _
    } {
        other.iter_mut().for_each(|(name, _)| words(name));
    }
    CivPublic {
        id: _, name, culture: _, color: _, ruler: _, rulers: _, age: _, score: _, population: _, capital: _, relation: _,
        trade_pact: _, opinion: _, met: _, wonders, laurels: _, feast: _, faith: _, stance: _
    } {
        words(name);
        few(wonders, BuildingKind::COUNT);
    }

    LifeView { governors, candidates, candidates_ticks: _, seats: _, fee: _, towns, saga: _, saga_progress: _, deeds, about } {
        all(governors, DOZENS / 2);
        all(candidates, FEW);
        all(towns, SOME);
        few(deeds, Deed::COUNT);
        words(about);
    }
    GovernorView {
        id: _, name, face: _, character: _, quirk, level: _, progress: _, town: _, loyalty: _, plea: _, days_served: _
    } {
        words(name);
        words(quirk);
    }
    TownView { town: _, focus: _, rank, renown: _, weight: _, hall, done, work: _, share: _ } {
        // Looked up in tables, as are the levels of heroes.
        *rank = (*rank).min(FOCUS_RANKS as u8);
        *hall = (*hall).clamp(1, HALLS.len() as u8);
        few(done, Project::COUNT);
    }

    ChronicleView { era: _, past, every: _, lines, events } {
        latest(past, MANY);
        latest(lines, REALMS);
        latest(events, MAX_EVENTS);
        // Most say a few words. Only a mod has more to tell now and then, and the latest of that counts.
        let mut left = LONG_STORIES;
        for e in events.iter_mut().rev() {
            let more = e.text.len().saturating_sub(WORDS).min(left);
            cut(&mut e.text, WORDS + more);
            left -= more;
        }
    }
    EraView { era: _, winner: _, winner_name, ended: _ } {
        words(winner_name);
    }
    ChronicleLine { civ: _, skip: _, points } {
        few(points, MAX_POINTS);
    }
    ChronicleEvent { tick: _, civ: _, kind: _, text: said } {
        story(said);
    }

    FaithView {
        creeds, towns, ours: _, founded: _, stance: _, stance_wait: _, need_culture: _, fee: _, refusal: _, abroad: _, letters: _
    } {
        all(creeds, Faith::COUNT);
        all(towns, MANY);
    }
    CreedView { faith: _, tenets: _, founder: _, keeper: _, cradle, towns: _, followers: _ } {
        words(cradle);
    }
    FlockView { town: _, keeps: _, shares, voices } {
        few(shares, Faith::COUNT);
        few(voices, Faith::COUNT);
    }
    AgentsView { agents, captives, targets, most: _, fee: _, refusal: _, peace: _ } {
        all(agents, FEW);
        all(captives, DOZENS);
        all(targets, SOME);
    }
    AgentView {
        id: _, name, face: _, quirk, level: _, done: _, lessons: _, state: _, ticks_left: _, mission: _, town: _, place
    } {
        words(name);
        words(quirk);
        words(place);
    }
    CaptiveView { agent: _, name, face: _, from: _, ransom: _, ticks_left: _ } {
        words(name);
    }
    TargetView {
        town: _, name, owner: _, odds, risk, factors: why, refusal: _, harm_refusal: _, fresh: _, wait: _
    } {
        words(name);
        few(odds, Mission::COUNT);
        few(risk, Mission::COUNT);
        factors(why);
    }

    NatureView { wildness: _, wind: _, hazards, herds, legends, weathered: _, helped: _ } {
        all(hazards, DOZENS);
        few(herds, MANY);
        all(legends, Legend::COUNT);
    }
    HazardView {
        id: _, kind: _, at: _, radius: _, stage: _, ticks_left: _, force: _, exposed: _, ready: _, ours: _, aid
    } {
        all(aid, MAX_CIVS);
    }
    AidView { to: _, cost, sent: _ } {
        few(cost, Resource::COUNT);
    }
    LegendView { legend: _, fate: _, by: _, seen: _, last: _, walk: _, trail } {
        few(trail, SOME);
    }

    FolkView { notables, pins, stones, bonds, gazettes, children: _, elders: _, couples: _, away: _ } {
        all(notables, FAMOUS_MOST);
        all(pins, PINS_MOST);
        all(stones, STONES);
        // Those in our land are all listed in a window.
        let mut ours = 0;
        stones.retain(|s| {
            ours += usize::from(s.ours);
            !s.ours || ours <= GRAVES
        });
        all(bonds, BONDS);
        all(gazettes, FEW);
    }
    NotableView { id: _, name, look: _, age: _, fame, helps, at: _, unit: _, latest, pinned: _ } {
        words(name);
        few(fame, Fame::COUNT);
        few(helps, Fame::COUNT);
        remark(latest);
    }
    StoneView { id: _, at: _, statue: _, name, look: _, title, words: said, age: _, tick: _, ours: _ } {
        words(name);
        words(title);
        remark(said);
    }
    BondView { feud: _, families, heads: _, cause, since: _ } {
        // Honest ones are a fifth of that. All of it stands in one line.
        families.iter_mut().for_each(|f| cut(f, WORDS / 2));
        words(cause);
    }
    GazetteView { issue: _, tick: _, name, motto, stories, small, register, letter, ads, weather } {
        words(name);
        line(motto);
        few(stories, FEW);
        for (title, story) in stories {
            line(title);
            line(story);
        }
        lines(small, FEW);
        lines(register, FEW);
        line(letter);
        lines(ads, FEW);
        line(weather);
    }
    PlaceView { place: _, people } {
        all(people, SOME);
    }
    PasserBy { id: _, name, look: _, age: _, work: _, home: _ } {
        words(name);
    }
    PersonView { id: _, civ: _, name, look: _, age: _, detail } {
        words(name);
        detail.iter_mut().for_each(|d| d.bound());
    }
    PersonDetail {
        nature: _, job, work: _, address, home: _, unit: _, faith: _, thought, kin, bonds, tale, fame, helps, pinned: _
    } {
        words(job);
        words(address);
        line(thought);
        all(kin, DOZENS);
        all(bonds, DOZENS);
        latest(tale, DOZENS / 2);
        few(fame, Fame::COUNT);
        few(helps, Fame::COUNT);
    }
    KinView { id: _, name, look: _, age: _, tie: _ } {
        words(name);
    }
    PageView { tick: _, text: said } {
        remark(said);
    }

    HeroesView {
        on: _, most: _, heroes, asking, relics, shelves, sites, ways, trips, invites, pieces: _, past, fire, done: _
    } {
        all(heroes, FEW);
        asking.iter_mut().for_each(Bound::bound);
        few(relics, SOME);
        few(shelves, MANY);
        all(sites, DOZENS);
        all(ways, DOZENS);
        all(trips, FEW);
        all(invites, FEW);
        latest(past, FEW);
        words(fire);
    }
    HeroView {
        id: _, name, look: _, age: _, calling: _, level, xp: _, next: _, crafts: _, knacks, offer: _, gear: _, post: _, hurt_until: _,
        story, trips: _, since: _
    } {
        words(name);
        *level = (*level).min(HERO_LEVELS as u8);
        few(knacks, Knack::COUNT);
        line(story);
    }
    AskingView { person: _, name, look: _, age: _, calling: _, story, fee: _, until: _ } {
        words(name);
        line(story);
    }
    SiteView { id: _, quest: _, at: _, depth: _, spent: _, way: _, needs } {
        words(needs);
    }
    WayView { quest: _, depth: _, way: _, needs, rests_until: _ } {
        words(needs);
    }
    TripView {
        id: _, civ: _, ally: _, quest: _, depth: _, party, kit, stage: _, since: _, until: _, step: _, steps: _, scene: _, other, odds,
        advice: _, pages, haul
    } {
        all(party, FEW);
        few(kit, FEW);
        words(other);
        all(odds, FEW);
        latest(pages, 2 * FEW);
        line(haul);
    }
    OddsView { chance: _, who, why } {
        words(who);
        few(why, 2 * FEW);
        why.iter_mut().for_each(words);
    }
    TripPage { scene: _, choice: _, won: _, text: said, finds } {
        line(said);
        line(finds);
    }
    TripMember { civ: _, id: _, name, look: _, age: _, calling: _, level: _, hurt: _ } {
        words(name);
    }
    InviteView { id: _, civ: _, quest: _, depth: _, party, until: _ } {
        all(party, FEW);
    }
    PastTrip { id: _, quest: _, tick: _, names, haul, pages, lost: _ } {
        line(names);
        line(haul);
        latest(pages, 2 * FEW);
    }
    PartyView { id: _, civ: _, walk: _, looks } {
        few(looks, FEW);
    }
}
