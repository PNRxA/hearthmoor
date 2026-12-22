//! Plays the first half hour the way an attentive newcomer would: one order every few seconds, following the goals on
//! screen. Prints when each goal was reached, how often there was nothing to do, and what the realm looked like.
//!
//! `cargo run --release -p hm-sim --example newcomer -- [seeds] [minutes] [verbose seed] [join at minute] [idle: 1]`
//!
//! With a joining time, the newcomer drops into a world that has been running that long; when idle, without ever
//! giving an order.

use hm_content::{BuildingKind as B, Resource as R, *};
use hm_protocol::*;
use hm_sim::*;
use std::collections::{BTreeMap, BTreeSet};

const MINUTE: u64 = 60 * TICKS_PER_SECOND as u64;
/// Between two orders of an unhurried player.
const PACE: u64 = 6 * TICKS_PER_SECOND as u64;

const STUDIES: &[Tech] = &[
    Tech::Agriculture,
    Tech::Carpentry,
    Tech::Pottery,
    Tech::Mining,
    Tech::Wayfinding,
    Tech::Storytelling,
    Tech::Writing,
    Tech::Trade,
    Tech::Brewing,
    Tech::BronzeWorking,
    Tech::Masonry,
    Tech::Herbalism,
    Tech::AnimalHusbandry,
    Tech::Kilns,
    Tech::Weaving,
    Tech::Archery,
    Tech::HorsebackRiding,
    Tech::Theology,
    Tech::Milling,
    Tech::Currency,
];

struct Newcomer {
    sim: Sim,
    me: CivId,
    hall: TilePos,
    /// Sites that were refused.
    bad: Vec<(B, TilePos)>,
    /// Foreign places seen so far; they stay on the map.
    places: BTreeSet<BuildingId>,
    /// Those a caravan has been sent to.
    tried: BTreeSet<BuildingId>,
    /// Places the settlers have looked at.
    tries: u32,
}

impl Newcomer {
    fn new(seed: u64, join: u64) -> Self {
        let mut sim = Sim::new(SimConfig {
            seed,
            ..Default::default()
        });
        for _ in 0..join * MINUTE {
            sim.step();
            sim.drain_events();
        }
        let culture = Culture::ALL[seed as usize % Culture::COUNT];
        let me = sim
            .spawn_civ(CivSpec {
                name: "Newcomer".into(),
                culture,
                controller: Controller::Human,
            })
            .expect("room for one more");
        let hall = sim.capital(me).expect("a town hall");
        Self {
            sim,
            me,
            hall,
            bad: Vec::new(),
            places: BTreeSet::new(),
            tried: BTreeSet::new(),
            tries: 0,
        }
    }

    fn mine(&self) -> Vec<BuildingView> {
        let mut v = self.sim.buildings_for(self.me);
        v.retain(|b| b.owner == self.me);
        v
    }

    /// How good a spot looks on screen, or `None` where nothing can be built.
    fn worth(&self, kind: B, at: TilePos, homes: &[Pos]) -> Option<f32> {
        // The preview is judged without looking at the purse.
        match self.sim.check_build(self.me, kind, at) {
            Ok(()) | Err(CommandError::NotEnough(_)) => {}
            Err(_) => return None,
        }
        let def = kind.def();
        let half = def.size as f32 / 2.0;
        let mid = Pos::new(f32::from(at.x) + half, f32::from(at.y) + half);
        let around = |features: &[Feature], r: f32| {
            let n = r as i32 + 1;
            let mut found = 0;
            for dy in -n..=n {
                for dx in -n..=n {
                    let p = Pos::new(mid.x + dx as f32, mid.y + dy as f32);
                    if p.x >= 0.0 && p.y >= 0.0 && p.dist(mid) <= r {
                        found += u32::from(features.contains(&self.sim.tile(p.tile()).feature));
                    }
                }
            }
            found as f32
        };
        let site = match def.site {
            Site::Near {
                features,
                radius,
                ideal,
            } => (around(features, radius as f32 + half) / ideal as f32).min(1.0) * 40.0,
            Site::Fertile => {
                let t = self.sim.tile(mid.tile()).terrain;
                t.fertility() * 40.0
            }
            _ => 0.0,
        };
        let reach = if def.services.is_empty() {
            0.0
        } else {
            homes.iter().filter(|h| h.dist(mid) <= def.radius).count() as f32 * 4.0
        };
        Some(site + reach - mid.dist(self.hall.center()))
    }

    fn build(&mut self, kind: B) -> bool {
        let homes: Vec<Pos> = (self.mine().iter())
            .filter(|b| b.kind == B::House)
            .map(|b| b.at.center())
            .collect();
        let mut best: Option<(f32, TilePos)> = None;
        for y in self.hall.y.saturating_sub(12)..self.hall.y + 12 {
            for x in self.hall.x.saturating_sub(12)..self.hall.x + 12 {
                let at = TilePos::new(x, y);
                // Leave streets between things.
                if (x + y) % 3 != 0 || self.bad.contains(&(kind, at)) {
                    continue;
                }
                if let Some(w) = self.worth(kind, at, &homes)
                    && best.is_none_or(|b| w > b.0)
                {
                    best = Some((w, at));
                }
            }
        }
        let Some((_, at)) = best else { return false };
        let ok = self.sim.command(self.me, &Command::Build { kind, at }).is_ok();
        if !ok {
            self.bad.push((kind, at));
        }
        ok
    }

    /// What this player would like next, most urgent first.
    fn wishes(&self, own: &OwnCiv) -> Vec<B> {
        let mine = self.mine();
        let n = |k: B| mine.iter().filter(|b| b.kind == k).count();
        let sites = mine
            .iter()
            .filter(|b| matches!(b.state, BuildingState::Constructing(_)))
            .count();
        let knows = |t: Tech| own.known.contains(&t);
        let pop = own.population;
        let mut out = Vec::new();
        if sites >= 3 {
            return out;
        }
        let mut want = |k: B, when: bool| {
            if when && k.def().tech.is_none_or(knows) {
                out.push(k);
            }
        };
        want(B::LumberCamp, n(B::LumberCamp) == 0);
        let gatherers = n(B::Forager) + n(B::Fishery) + 2 * n(B::Farm);
        let short = own.rates[R::Food.index()] < 0.0 && own.stock[R::Food.index()] < 220.0;
        want(B::Forager, n(B::Forager) == 0);
        want(B::House, own.housing < pop + 4);
        want(B::Farm, short || n(B::Farm) == 0);
        want(B::Forager, short && gatherers < 4);
        want(B::Well, n(B::Well) == 0);
        want(B::Quarry, n(B::Quarry) == 0);
        want(B::Shrine, n(B::Shrine) == 0);
        want(B::Sawmill, n(B::Sawmill) == 0);
        want(B::LumberCamp, n(B::LumberCamp) < 2);
        want(B::Market, n(B::Market) == 0);
        want(B::Library, n(B::Library) == 0);
        want(B::Tavern, n(B::Tavern) == 0);
        want(B::Healer, n(B::Healer) == 0);
        want(B::ClayPit, n(B::ClayPit) == 0);
        want(B::Mine, n(B::Mine) == 0);
        want(B::Smelter, n(B::Mine) > 0 && n(B::Smelter) == 0);
        want(B::Toolsmith, n(B::Smelter) > 0 && n(B::Toolsmith) == 0);
        want(B::Brickworks, n(B::ClayPit) > 0 && n(B::Brickworks) == 0);
        want(B::Pasture, n(B::Pasture) == 0);
        want(B::Weaver, n(B::Pasture) > 0 && n(B::Weaver) == 0);
        want(B::Barracks, n(B::Barracks) == 0 && pop > 35);
        want(B::Storehouse, own.stock[R::Wood.index()] > own.storage * 0.9);
        let wood = own.stock[R::Wood.index()] < 60.0 && own.rates[R::Wood.index()] < 15.0;
        want(B::LumberCamp, wood && n(B::LumberCamp) < 5);
        want(B::Well, n(B::Well) < 1 + n(B::House) / 8);
        want(B::Shrine, n(B::Shrine) < 1 + n(B::House) / 8);
        want(B::Brewery, n(B::Brewery) == 0);
        want(B::Windmill, n(B::Windmill) == 0 && n(B::Farm) > 1);
        want(B::Temple, n(B::Temple) == 0);
        want(B::Garden, n(B::Garden) < 2);
        want(B::Monument, n(B::Monument) == 0);
        want(B::ArcheryRange, n(B::ArcheryRange) == 0 && pop > 60);
        want(B::Storehouse, n(B::Storehouse) < 2);
        want(B::Bathhouse, n(B::Bathhouse) == 0);
        want(B::Mint, n(B::Mint) == 0);
        want(B::House, own.housing < pop + 12);
        out
    }

    /// One order. Returns what was done.
    fn act(&mut self) -> Option<String> {
        let own = self.sim.own(self.me);
        if let Some(d) = own.dilemma {
            for option in 0..3 {
                let c = Command::AnswerDilemma {
                    dilemma: d.dilemma,
                    option,
                };
                if self.sim.command(self.me, &c).is_ok() {
                    return Some(format!("answered {:?} with {option}", d.dilemma));
                }
            }
        }
        if own.researching.is_none() {
            for t in STUDIES.iter().chain(Tech::ALL) {
                if self.sim.command(self.me, &Command::Research { tech: *t }).is_ok() {
                    return Some(format!("studies {t:?}"));
                }
            }
        }
        if own.policies.contains(&None) {
            for policy in [Policy::OpenGranaries, Policy::FreeMarkets, Policy::Meritocracy] {
                let slot = own.policies.iter().position(Option::is_none).unwrap_or(0) as u8;
                let c = Command::SetPolicy {
                    slot,
                    policy: Some(policy),
                };
                if !own.policies.contains(&Some(policy)) && self.sim.command(self.me, &c).is_ok() {
                    return Some(format!("passes {policy:?}"));
                }
            }
        }
        if let Some(done) = self.court(&own) {
            return Some(done);
        }
        for u in self.sim.units_for(self.me) {
            if u.owner == Some(self.me) && u.kind == UnitKind::Scout && u.activity == UnitActivity::Idle {
                let units = vec![u.id];
                if (self.sim.command(self.me, &Command::AutoExplore { units, on: true })).is_ok() {
                    return Some("sends the scouts out".into());
                }
            }
        }
        for b in self.sim.buildings_for(self.me) {
            if b.owner != self.me && matches!(b.kind, B::TownCenter | B::Market) {
                self.places.insert(b.id);
            }
        }
        if own.known.len() >= 5 && self.muster() {
            return Some("trains militia".into());
        }
        if own.known.len() >= 7 && self.settle() {
            return Some("sees to the settlers".into());
        }
        if let Some(done) = self.trade(&own) {
            return Some(done);
        }
        for kind in self.wishes(&own) {
            if self.sim.check_build(self.me, kind, self.hall) == Err(CommandError::LimitReached) {
                continue;
            }
            let afford = kind.def().cost.iter().all(|(r, a)| own.stock[r.index()] >= *a);
            if !afford {
                // Saves up for the first thing on the list, and does something with the rest meanwhile.
                let cost = kind.def().cost;
                return self.town_works(&own, cost).or_else(|| self.buy(&own, cost));
            }
            if self.build(kind) {
                return Some(format!("builds {}", kind.name()));
            }
        }
        self.town_works(&own, &[])
    }

    /// Governors: takes the first who offers, gives them what they ask for.
    fn court(&mut self, own: &OwnCiv) -> Option<String> {
        for g in &own.life.governors {
            let grant = Command::AnswerPlea {
                governor: g.id,
                grant: true,
            };
            if g.plea.is_some() && self.sim.command(self.me, &grant).is_ok() {
                return Some(format!("hears out {}", g.name));
            }
        }
        let spare = own.stock[R::Gold.index()] > own.life.fee as f32 * 1.5;
        if !own.life.candidates.is_empty() && spare {
            let hired = self.sim.command(self.me, &Command::HireGovernor { choice: 0 });
            return hired.is_ok().then(|| "takes a governor".into());
        }
        None
    }

    /// Something for a town hall to do that needs nothing of what is being saved for.
    fn town_works(&mut self, own: &OwnCiv, saving: &[Amount]) -> Option<String> {
        let spare = |cost: &[Amount]| {
            (cost.iter()).all(|(r, a)| {
                let kept = saving.iter().find(|s| s.0 == *r).map_or(0.0, |s| s.1);
                own.stock[r.index()] >= a + kept
            })
        };
        for t in &own.life.towns {
            if t.focus.is_none() && own.population >= 25 {
                let focus = [Focus::Farming, Focus::Crafts][usize::from(t.town != own.life.towns[0].town)];
                let c = Command::SetFocus { town: t.town, focus };
                return self
                    .sim
                    .command(self.me, &c)
                    .is_ok()
                    .then(|| "settles on a focus".into());
            }
            if t.work.is_some() {
                continue;
            }
            let up = HALLS.get(usize::from(t.hall)).filter(|h| spare(h.cost));
            if up.is_some()
                && self
                    .sim
                    .command(self.me, &Command::UpgradeHall { town: t.town })
                    .is_ok()
            {
                return Some("raises a better hall".into());
            }
            let mut works: Vec<&Project> = Project::ALL.iter().filter(|p| spare(p.def().cost)).collect();
            works.sort_by_key(|p| p.def().again.is_some());
            for p in works {
                let c = Command::StartProject {
                    town: t.town,
                    project: *p,
                };
                if self.sim.command(self.me, &c).is_ok() {
                    return Some(format!("starts a {}", p.name()));
                }
            }
        }
        None
    }

    /// Buys a little of what is missing for the next building, if there is gold for it.
    fn buy(&mut self, own: &OwnCiv, cost: &[Amount]) -> Option<String> {
        let (resource, need) = (cost.iter())
            .map(|(r, a)| (*r, a - own.stock[r.index()]))
            .find(|(r, n)| *n > 0.0 && *r != R::Gold)?;
        let amount = need.ceil().max(20.0);
        let spare = own.stock[R::Gold.index()] - cost.iter().find(|c| c.0 == R::Gold).map_or(0.0, |c| c.1);
        if spare < 150.0 + amount * resource.base_price() * 1.6 {
            return None;
        }
        let c = Command::MarketTrade {
            resource,
            amount: amount as i32,
        };
        let ok = self.sim.command(self.me, &c).is_ok();
        ok.then(|| format!("buys {amount} {}", resource.name()))
    }

    /// Two squads for when the truce ends.
    fn muster(&mut self) -> bool {
        let army = (self.sim.units_for(self.me).iter())
            .filter(|u| u.owner == Some(self.me) && u.kind.is_military())
            .count();
        let Some(hall) = self.mine().into_iter().find(|b| b.kind == B::TownCenter) else {
            return false;
        };
        let queued = hall.detail.map_or(0, |d| d.queue.len());
        let (building, unit) = (hall.id, UnitKind::Militia);
        army + queued < 2 && self.sim.command(self.me, &Command::Train { building, unit }).is_ok()
    }

    /// A second town, once there are people to spare.
    fn settle(&mut self) -> bool {
        let halls: Vec<BuildingView> = self.mine().into_iter().filter(|b| b.kind == B::TownCenter).collect();
        let Some(hall) = halls.first().filter(|_| halls.len() < 2) else {
            return false;
        };
        let settlers =
            (self.sim.units_for(self.me).into_iter()).find(|u| u.owner == Some(self.me) && u.kind == UnitKind::Settler);
        let Some(u) = settlers else {
            let busy = hall.detail.as_ref().is_some_and(|d| !d.queue.is_empty());
            let (building, unit) = (hall.id, UnitKind::Settler);
            return !busy && self.sim.command(self.me, &Command::Train { building, unit }).is_ok();
        };
        if u.activity != UnitActivity::Idle {
            return false;
        }
        if self.sim.command(self.me, &Command::FoundTown { unit: u.id }).is_ok() {
            return true;
        }
        // Tries one direction after another until a place will do.
        self.tries += 1;
        let a = self.tries as f32 * 1.3;
        let far = 27.0 + (self.tries % 5) as f32 * 2.0;
        let home = self.hall.center();
        let to = Pos::new((home.x + a.cos() * far).max(3.0), (home.y + a.sin() * far).max(3.0));
        (self.sim.command(
            self.me,
            &Command::Move {
                units: vec![u.id],
                to,
                attack: false,
            },
        ))
        .is_ok()
    }

    fn trade(&mut self, own: &OwnCiv) -> Option<String> {
        if !own.known.contains(&Tech::Trade) || !own.routes.is_empty() {
            return None;
        }
        let hall = self.mine().iter().find(|b| b.kind == B::TownCenter)?.id;
        let caravan = (self.sim.units_for(self.me).iter())
            .find(|u| u.owner == Some(self.me) && u.kind == UnitKind::Caravan)
            .map(|u| u.id);
        let Some(caravan) = caravan else {
            let busy = self
                .mine()
                .iter()
                .any(|b| b.detail.as_ref().is_some_and(|d| !d.queue.is_empty()));
            let unit = UnitKind::Caravan;
            let ok = !busy
                && self
                    .sim
                    .command(self.me, &Command::Train { building: hall, unit })
                    .is_ok();
            return ok.then(|| "trains a caravan".into());
        };
        for to in self.places.clone() {
            let from = hall;
            // Once is enough to learn that there is no way there.
            if !self.tried.insert(to) {
                continue;
            }
            if (self.sim.command(self.me, &Command::CreateRoute { caravan, from, to })).is_ok() {
                return Some("opens a trade route".into());
            }
        }
        None
    }
}

fn main() {
    let arg = |n: usize, d: u64| std::env::args().nth(n).and_then(|a| a.parse().ok()).unwrap_or(d);
    let (seeds, minutes, talk) = (arg(1, 8), arg(2, 35), arg(3, 0));
    let (join, idle) = (arg(4, 0), arg(5, 0) == 1);
    let mut table: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for seed in 1..=seeds {
        let mut p = Newcomer::new(seed, join);
        let me = p.me;
        let mut seen: Vec<String> = Vec::new();
        let mut last_deed = 0;
        let (mut lull, mut lull_at, mut deeds, mut news) = (0, 0, 0u32, 0u32);
        let (mut long, mut waited) = (0u32, 0);
        let mut lows = (100.0f32, 0);
        for t in 1..=minutes * MINUTE {
            p.sim.step();
            let min = t as f64 / MINUTE as f64;
            let mut mark = |what: String| {
                if !seen.contains(&what) {
                    if talk == seed {
                        println!("{min:>5.1}  * {what}");
                    }
                    table.entry(what.clone()).or_default().push(min);
                    seen.push(what);
                }
            };
            for e in p.sim.drain_events() {
                if let SimEvent::Notice(who, n) = e
                    && (who == Audience::Civ(me) || who == Audience::All)
                {
                    news += 1;
                    if talk == seed {
                        println!("{min:>5.1}    {}", n.text);
                    }
                    if let Some(g) = n.text.strip_prefix("Goal reached: ") {
                        mark(format!("goal  {}", g.split(". ").next().unwrap_or(g)));
                    }
                }
            }
            if !idle
                && t % PACE == 0
                && let Some(deed) = p.act()
            {
                if talk == seed {
                    println!("{min:>5.1}  > {deed}");
                }
                // Walking settlers from one unfit place to the next is waiting, not deciding.
                if deed.contains("settlers") {
                    continue;
                }
                deeds += 1;
                if t - last_deed > 3 * MINUTE / 2 {
                    if talk > 0 {
                        let o = p.sim.own(me);
                        let have =
                            [R::Gold, R::Wood, R::Stone, R::Planks, R::Bricks].map(|r| o.stock[r.index()] as u32);
                        let from = last_deed as f64 / MINUTE as f64;
                        println!(
                            "seed {seed} lull {from:.1} to {min:.1}, ended by {deed}; gold, wood, stone, planks, bricks {have:?}, wants {:?}",
                            p.wishes(&o).first()
                        );
                    }
                    long += 1;
                    waited += t - last_deed;
                }
                if t - last_deed > lull {
                    (lull, lull_at) = (t - last_deed, last_deed / MINUTE);
                }
                last_deed = t;
            }
            if t % 50 == 0 {
                let own = p.sim.own(me);
                for a in Age::ALL.iter().skip(1) {
                    if own.known.len() as u32 >= a.techs_needed() {
                        mark(format!("age   {}", a.name()));
                    }
                }
                for n in [20, 30, 50, 80, 120] {
                    if own.population >= n {
                        mark(format!("pop   {n:>3}"));
                    }
                }
                if p.mine().iter().any(|b| b.kind == B::House && b.tier > 1) {
                    mark("house Cottage".into());
                }
                if own.happiness < lows.0 {
                    lows = (own.happiness, t / MINUTE);
                }
                if own.happiness >= 60.0 {
                    mark("mood  Content".into());
                }
            }
            if t % (5 * MINUTE) == 0 {
                let o = p.sim.own(me);
                let s = |r: R| format!("{:.0}{:+.0}", o.stock[r.index()], o.rates[r.index()]);
                println!(
                    "seed {seed} {min:>3.0} min: pop {}/{} mood {:.0} health {:.0} tech {} | gold {} food {} wood {} stone {}",
                    o.population,
                    o.housing,
                    o.happiness,
                    o.health,
                    o.known.len(),
                    s(R::Gold),
                    s(R::Food),
                    s(R::Wood),
                    s(R::Stone)
                );
            }
        }
        println!(
            "seed {seed}: {deeds} orders, longest lull {:.1} min from {lull_at}, {long} over 90 s ({:.1} min in all), {:.1} messages a minute, lowest mood {:.0} at {} min\n",
            lull as f64 / MINUTE as f64,
            waited as f64 / MINUTE as f64,
            f64::from(news) / minutes as f64,
            lows.0,
            lows.1
        );
    }
    println!("minutes until          reached  earliest  median  latest");
    let mut rows: Vec<_> = table.into_iter().collect();
    for (_, v) in &mut rows {
        v.sort_by(f64::total_cmp);
    }
    rows.sort_by(|a, b| a.1[a.1.len() / 2].total_cmp(&b.1[b.1.len() / 2]));
    for (what, v) in rows {
        println!(
            "{what:<26} {:>2}/{seeds} {:>7.1} {:>7.1} {:>7.1}",
            v.len(),
            v[0],
            v[v.len() / 2],
            v[v.len() - 1]
        );
    }
}
