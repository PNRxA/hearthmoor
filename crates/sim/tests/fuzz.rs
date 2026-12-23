//! Players are not to be trusted: throws nonsense at every command and checks that the world stays sound.

use hm_content::*;
use hm_protocol::*;
use hm_sim::*;

struct Dice(u64);
impl Dice {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() >> 8) as usize % n.max(1)
    }
    fn pick<T: Copy>(&mut self, v: &[T]) -> T {
        v[self.below(v.len())]
    }
    fn flip(&mut self) -> bool {
        self.next() & 256 == 0
    }
    /// Mostly real ids, sometimes rubbish.
    fn id(&mut self, real: &[u32]) -> u32 {
        if real.is_empty() || self.below(12) == 0 {
            return self.pick(&[0, 1, u32::MAX, u32::MAX - 1, 77]);
        }
        self.pick(real)
    }
    fn tile(&mut self, near: TilePos) -> TilePos {
        match self.below(10) {
            0 => TilePos::new(u16::MAX, u16::MAX),
            1 => TilePos::new(0, 127),
            2 => TilePos::new(self.next() as u16, self.next() as u16),
            _ => TilePos::new(
                (near.x + self.below(24) as u16).saturating_sub(12),
                (near.y + self.below(24) as u16).saturating_sub(12),
            ),
        }
    }
    fn pos(&mut self, near: TilePos) -> Pos {
        let odd = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1e30, 1e30, -0.0, 128.0];
        match self.below(8) {
            0 => Pos::new(self.pick(&odd), self.pick(&odd)),
            _ => self.tile(near).center(),
        }
    }
    fn goods(&mut self) -> Vec<(Resource, u32)> {
        (0..self.below(4))
            .map(|_| (self.pick(Resource::ALL), self.pick(&[0, 1, 5, 40, 400, u32::MAX])))
            .collect()
    }
}

struct Known {
    home: TilePos,
    buildings: Vec<u32>,
    units: Vec<u32>,
    offers: Vec<u32>,
    routes: Vec<u32>,
    agents: Vec<u32>,
    heroes: Vec<u32>,
    sites: Vec<(Quest, u32)>,
    trips: Vec<u32>,
}

/// Orders about governors and towns.
fn court(d: &mut Dice, town: BuildingId) -> Command {
    if d.below(12) == 0 {
        return Command::Follow {
            person: PersonId(if d.below(9) == 0 { u32::MAX } else { d.below(400) as u32 }),
            on: d.below(3) > 0,
        };
    }
    let governor = if d.below(9) == 0 { u32::MAX } else { d.below(400) as u32 };
    match d.below(9) {
        0 | 1 => Command::HireGovernor {
            choice: d.pick(&[0, 1, 2, 3, 255]),
        },
        2 => Command::AssignGovernor {
            governor,
            town: if d.flip() { Some(town) } else { None },
        },
        3 => Command::DismissGovernor { governor },
        4 => Command::AnswerPlea {
            governor,
            grant: d.flip(),
        },
        5 => Command::SetFocus {
            town,
            focus: d.pick(Focus::ALL),
        },
        6 => Command::UpgradeHall { town },
        7 => Command::StartProject {
            town,
            project: d.pick(Project::ALL),
        },
        _ => Command::CancelProject { town },
    }
}

/// Orders about faiths and agents.
fn whisper(d: &mut Dice, k: &Known, town: BuildingId) -> Command {
    let agent = if d.below(9) == 0 { u32::MAX } else { d.id(&k.agents) };
    match d.below(9) {
        0 => Command::FoundFaith {
            faith: d.pick(Faith::ALL),
            tenets: [d.pick(Tenet::ALL), d.pick(Tenet::ALL)],
        },
        1 => Command::SetFaithStance {
            stance: d.pick(FaithStance::ALL),
        },
        2 => Command::HireAgent,
        3 => Command::RecallAgent { agent },
        4 => Command::RansomAgent { agent },
        5 => Command::FreeCaptive { agent },
        _ => Command::SendAgent {
            agent,
            town,
            mission: d.pick(Mission::ALL),
        },
    }
}

/// Orders about heroes, relics and expeditions.
fn quest(d: &mut Dice, k: &Known, building: BuildingId, unit: UnitId, to: CivId) -> Command {
    let hero = PersonId(d.id(&k.heroes));
    let heroes: Vec<PersonId> = match d.below(12) {
        0 => vec![hero; 9_000],
        1 => Vec::new(),
        n => (0..n.min(4)).map(|_| PersonId(d.id(&k.heroes))).collect(),
    };
    let relic = d.pick(Relic::ALL);
    let trip = d.id(&k.trips);
    match d.below(15) {
        0 | 1 => Command::HireHero,
        2 if d.below(4) == 0 => Command::TurnAwayHero,
        2 if d.below(4) == 0 => Command::RetireHero { hero },
        2 | 3 => Command::LearnKnack { hero, second: d.flip() },
        4 => Command::CarryRelic {
            relic,
            hero: if d.flip() { Some(hero) } else { None },
        },
        5 => Command::ShowRelic { relic, building },
        6 => Command::GiveRelic { relic, to },
        7 => Command::LeadSquad {
            hero,
            unit: if d.below(3) > 0 { Some(unit) } else { None },
        },
        8 if d.below(5) == 0 => Command::RecallExpedition { trip },
        8 | 9 => Command::JoinExpedition { trip, heroes },
        10 | 11 => Command::DecideExpedition {
            trip,
            step: d.next() as u8 % 5,
            choice: d.next() as u8 % 5,
        },
        _ => {
            let real = d.below(6) > 0 && !k.sites.is_empty();
            let (quest, site) = if real {
                let (q, s) = d.pick(&k.sites);
                (q, Some(s))
            } else {
                (d.pick(Quest::ALL), if d.flip() { Some(d.id(&[])) } else { None })
            };
            let kit = (0..d.below(5)).map(|_| d.pick(Kit::ALL)).collect();
            let open = d.flip();
            Command::SendExpedition {
                quest,
                site,
                heroes,
                kit,
                open,
            }
        }
    }
}

fn random_command(d: &mut Dice, k: &Known, civs: usize) -> Command {
    let building = BuildingId(d.id(&k.buildings));
    let other = BuildingId(d.id(&k.buildings));
    let unit = UnitId(d.id(&k.units));
    let to = CivId(d.pick(&[0, 1, 2, 3, civs as u16, u16::MAX]));
    let units: Vec<UnitId> = match d.below(12) {
        0 => vec![unit; 20_000],
        1 => Vec::new(),
        n => (0..n).map(|_| UnitId(d.id(&k.units))).collect(),
    };
    let tiles: Vec<TilePos> = match d.below(10) {
        0 => vec![d.tile(k.home); 15_000],
        n => (0..n * 3).map(|_| d.tile(k.home)).collect(),
    };
    let at = d.pos(k.home);
    match d.below(41) {
        0..=3 => Command::Build {
            kind: d.pick(BuildingKind::ALL),
            at: d.tile(k.home),
        },
        4 => Command::BuildRoad { tiles },
        5 => Command::RemoveRoad { tiles },
        6 => Command::BuildWall { tiles },
        7 if d.below(4) == 0 => Command::Demolish { building },
        7 | 8 => Command::SetPaused {
            building,
            paused: d.flip(),
        },
        9 => Command::SetWorkers {
            building,
            workers: d.pick(&[None, Some(0), Some(2), Some(255)]),
        },
        10 => Command::SetPriority {
            building,
            priority: d.next() as u8 % 5,
        },
        11 => Command::Repair { building },
        12 | 13 => Command::Train {
            building,
            unit: d.pick(UnitKind::ALL),
        },
        14 => Command::CancelTrain {
            building,
            index: d.pick(&[0, 1, 255]),
        },
        15 => Command::SetRally {
            building,
            at: if d.flip() { Some(at) } else { None },
        },
        16 | 17 => Command::Move {
            units,
            to: at,
            attack: d.flip(),
        },
        18 => Command::AttackUnit { units, target: unit },
        19 => Command::AttackBuilding {
            units,
            target: building,
        },
        20 => Command::Stop { units },
        21 => Command::SetStance {
            units,
            stance: d.pick(&[Stance::Aggressive, Stance::Defensive, Stance::HoldGround]),
        },
        22 => Command::AutoExplore { units, on: d.flip() },
        23 => match d.below(3) {
            0 => Command::FoundTown { unit },
            1 => Command::Embark { units, ship: unit },
            _ => Command::Disembark {
                ships: units,
                at,
                only: if d.flip() { Some(unit) } else { None },
            },
        },
        24 if d.below(6) == 0 => Command::Disband { units },
        24 => Command::Research {
            tech: d.pick(Tech::ALL),
        },
        25 => Command::QueueResearch {
            techs: (0..d.below(60)).map(|_| d.pick(Tech::ALL)).collect(),
        },
        26 => Command::SetPolicy {
            slot: d.next() as u8 % 7,
            policy: if d.flip() { Some(d.pick(Policy::ALL)) } else { None },
        },
        27 => match d.below(5) {
            4 => Command::AnswerDilemma {
                dilemma: d.pick(Dilemma::ALL),
                option: d.next() as u8 % 5,
            },
            0 => Command::HoldFestival,
            1 => Command::SetTaxes {
                rate: d.pick(TaxRate::ALL),
            },
            2 => Command::RenameTown {
                town: building,
                name: "\u{0}x\u{1F600}".repeat(3000),
            },
            _ => court(d, building),
        },
        28 => Command::MarketTrade {
            resource: d.pick(Resource::ALL),
            amount: d.pick(&[i32::MIN, i32::MAX, -1, 0, 1, 50, -50, 9999]),
        },
        29 => Command::CreateRoute {
            caravan: unit,
            from: building,
            to: other,
        },
        30 => Command::CancelRoute {
            route: RouteId(d.id(&k.routes)),
        },
        31 => {
            let deal = match d.below(6) {
                5 => Deal::Relic {
                    relic: d.pick(Relic::ALL),
                    gold: d.pick(&[0, 30, 200, u32::MAX]),
                },
                0 => Deal::Peace,
                1 => Deal::NonAggression,
                2 => Deal::TradePact,
                3 => Deal::Alliance,
                _ => Deal::Exchange {
                    give: d.goods(),
                    take: d.goods(),
                },
            };
            Command::Propose { to, deal }
        }
        32 => Command::Respond {
            offer: OfferId(d.id(&k.offers)),
            accept: d.below(3) > 0,
        },
        33 if d.flip() => Command::DeclareWar { on: to },
        33 => Command::BreakPact { with: to },
        34 if d.flip() => Command::SendAid {
            hazard: d.below(12) as u32,
            to,
        },
        34 | 35 => whisper(d, k, building),
        37..=40 => quest(d, k, building, unit, to),
        _ => Command::SendGift {
            to,
            resource: d.pick(Resource::ALL),
            amount: d.pick(&[0, 1, 30, u32::MAX]),
        },
    }
}

fn check(sim: &Sim, civ: CivId) {
    let own = sim.own(civ);
    assert!(own.stock.iter().all(|s| s.is_finite() && *s >= 0.0), "{:?}", own.stock);
    assert!(own.happiness.is_finite() && (0.0..=100.0).contains(&own.happiness));
    assert!(own.population < 100_000);
    let (w, h) = sim.size();
    for u in sim.units_for(civ) {
        assert!(u.pos.x.is_finite() && u.pos.y.is_finite());
        assert!(u.pos.tile().x < w && u.pos.tile().y < h);
    }
    let mut seen = std::collections::HashSet::new();
    for b in sim.buildings_for(civ) {
        for y in 0..b.kind.def().size as u16 {
            for x in 0..b.kind.def().size as u16 {
                assert!(seen.insert((b.at.x + x, b.at.y + y)), "buildings overlap at {:?}", b.at);
            }
        }
        assert_eq!(b.detail.is_some(), b.owner == civ);
    }
    assert!(sim.market().0.iter().all(|p| p.is_finite() && *p > 0.0));
}

fn mayhem(seed: u64) {
    let mut sim = Sim::new(SimConfig {
        seed,
        width: 128,
        height: 128,
        ai_civs: 2,
        raiders: true,
        protection_ticks: 600,
        ..Default::default()
    });
    for name in ["Chaos", "Chaos"] {
        sim.spawn_civ(CivSpec {
            name: name.into(),
            culture: Culture::Ironhold,
            controller: Controller::Human,
        })
        .expect("room");
    }
    let mut d = Dice(seed * 77 + 1);
    let mut accepted = std::collections::BTreeMap::new();
    for round in 0..900 {
        for c in [2u16, 3] {
            let civ = CivId(c);
            let own = sim.own(civ);
            let road = sim.heroes_for(civ);
            let known = Known {
                heroes: road.heroes.iter().map(|h| h.id.0).collect(),
                sites: road.sites.iter().map(|s| (s.quest, s.id)).collect(),
                trips: (road.trips.iter().map(|t| t.id))
                    .chain(road.invites.iter().map(|i| i.id))
                    .collect(),
                home: sim.capital(civ).unwrap_or(TilePos::new(60, 60)),
                buildings: sim.buildings_for(civ).iter().map(|b| b.id.0).collect(),
                units: sim.units_for(civ).iter().map(|u| u.id.0).collect(),
                offers: own.offers.iter().map(|o| o.id.0).collect(),
                routes: own.routes.iter().map(|r| r.id.0).collect(),
                agents: (own.agents.agents.iter().map(|a| a.id))
                    .chain(own.agents.captives.iter().map(|a| a.agent))
                    .collect(),
            };
            for _ in 0..6 {
                let cmd = random_command(&mut d, &known, 4);
                if sim.command(civ, &cmd).is_ok() {
                    let name = format!("{cmd:?}");
                    let name = name.split([' ', '{']).next().unwrap_or_default().to_string();
                    *accepted.entry(name).or_insert(0) += 1;
                }
            }
            check(&sim, civ);
        }
        for _ in 0..10 {
            sim.step();
        }
        sim.drain_events();
        if round % 300 == 299 {
            let saved = sim.save();
            assert!(Sim::load(&saved).expect("loads").save() == saved);
        }
    }
    assert!(
        accepted.len() > 12,
        "too few commands got through to prove anything: {accepted:?}"
    );
    // Orders from nobody, and to nobody.
    assert!(sim.command(CivId(u16::MAX), &Command::HoldFestival).is_err());
    sim.set_controller(CivId(999), Controller::Ai);
    assert!(sim.sight(CivId(999)).is_empty() && !sim.can_see(CivId(999), TilePos::new(1, 1)));
    assert!(sim.own(CivId(999)).stock.is_empty() && sim.civs_for(CivId(999)).is_empty());
    assert_eq!(sim.tile(TilePos::new(9999, 9999)).terrain, Terrain::DeepWater);
}

#[test]
fn nonsense_is_survived() {
    for seed in 1..=4 {
        mayhem(seed);
    }
}
