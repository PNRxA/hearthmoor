use super::*;
use BuildingKind as B;
use CommandError as Er;

const A: CivId = CivId(0);
const Z: CivId = CivId(1);

/// Two human realms on a small map, past their protection, with a wild side.
fn valley(seed: u64, wildness: Option<Wildness>) -> Sim {
    let mut sim = Sim::new(SimConfig {
        seed,
        width: 128,
        height: 128,
        ai_civs: 0,
        raiders: false,
        protection_ticks: 0,
        rules: Rules {
            wildness,
            ..Rules::default()
        },
    });
    for (name, culture) in [("Ash", Culture::Aldermoor), ("Zinc", Culture::Ironhold)] {
        sim.spawn_civ(CivSpec {
            name: name.into(),
            culture,
            controller: Controller::Human,
        })
        .expect("room for two");
    }
    sim.introduce(A, Z);
    for c in 0..2 {
        sim.civs[c].stock = [2000.0; Resource::COUNT];
        sim.civs[c].next_dilemma = u64::MAX;
        // Fate waits until a test calls for it.
        sim.fate(c).next = u64::MAX;
    }
    sim
}

fn run(sim: &mut Sim, secs: u32) {
    for _ in 0..secs * TICKS_PER_SECOND {
        sim.step();
    }
}

fn put(sim: &mut Sim, civ: CivId, kind: B, at: TilePos) -> BuildingId {
    let id = sim.place(civ, kind, at);
    sim.finish(id, true);
    id
}

fn count(sim: &Sim, f: impl Fn(&Tile) -> bool) -> usize {
    sim.land.tiles.iter().filter(|t| f(t)).count()
}

/// Turns the land around a place into open grass, so that a test knows what it finds there.
fn meadow(sim: &mut Sim, at: Pos, r: f32) {
    for p in sim.land.disc(at, r).collect::<Vec<_>>() {
        if sim.land.building_at(p).is_none() {
            let i = sim.land.idx(p);
            sim.land.tiles[i].terrain = Terrain::Grass;
            sim.land.tiles[i].feature = Feature::None;
        }
    }
    sim.land.refresh_regions();
}

fn wood(sim: &mut Sim, at: Pos, r: f32) {
    for p in sim.land.disc(at, r).collect::<Vec<_>>() {
        if sim.land.building_at(p).is_none() {
            sim.land.set_feature(p, Feature::Forest);
        }
    }
}

#[test]
fn a_calm_world_stays_as_it_is() {
    let mut sim = valley(11, None);
    assert_eq!(sim.nature_for(A), NatureView::default());
    let at = sim.capital(A).unwrap().center();
    let trees = sim
        .land
        .count(at, 30.0, &[Feature::Forest, Feature::Pine, Feature::Palm]);
    let camp = (sim.land.disc(at, 12.0))
        .find(|p| sim.check_build(A, B::LumberCamp, *p).is_ok())
        .expect("woods");
    assert_eq!(
        sim.check_build(A, B::Levee, camp),
        Err(Er::NotNow),
        "nothing to keep out"
    );
    put(&mut sim, A, B::LumberCamp, camp);
    let trees_after_building = sim
        .land
        .count(at, 30.0, &[Feature::Forest, Feature::Pine, Feature::Palm]);
    run(&mut sim, 900);
    assert!(trees_after_building + 4 >= trees);
    let now = sim
        .land
        .count(at, 30.0, &[Feature::Forest, Feature::Pine, Feature::Palm]);
    assert_eq!(now, trees_after_building, "woods never run out");
    assert_eq!(count(&sim, |t| t.cover != Cover::None || t.feature.is_regrowing()), 0);
    assert_eq!(sim.weathered(0), 0);
}

#[test]
fn a_flood_is_announced_rises_and_leaves_silt() {
    let mut sim = valley(11, Some(Wildness::Normal));
    let home = sim.capital(A).unwrap();
    let c = home.center();
    meadow(&mut sim, c, 14.0);
    // A stream past the town.
    let x = home.x + 6;
    for y in home.y - 9..=home.y + 9 {
        let i = sim.land.idx(TilePos::new(x, y));
        sim.land.tiles[i].terrain = Terrain::Water;
        sim.nature.fresh.push(i as u32);
    }
    sim.nature.fresh.sort();
    sim.land.refresh_regions();
    let farm = put(&mut sim, A, B::Farm, TilePos::new(x + 1, home.y - 4));
    let house = put(&mut sim, A, B::House, TilePos::new(x + 1, home.y + 4));
    let before = sim.buildings.get(farm.0).unwrap().site;
    sim.drain_events();
    sim.foretell(Hazard::Flood, TilePos::new(x, home.y), 1.0);
    let said = sim.drain_events();
    assert!(said.iter().any(
        |e| matches!(e, SimEvent::Notice(Audience::Civ(A), n) if n.kind == NoticeKind::Warning && n.at.is_some())
    ));
    let h = sim.nature_for(A).hazards[0].clone();
    assert_eq!((h.stage, h.exposed, h.ready), (HazardStage::Omen, 2, 0));
    // One levee between the house and the stream.
    let (at, saved) = sim.levee_spot(A).expect("a place for a levee");
    assert!(saved >= 1);
    let spot = TilePos::new(x + 1, home.y + 3);
    assert!(sim.check_ground(B::Levee, at, |o| o == Some(A), Some(A)).is_ok());
    put(&mut sim, A, B::Levee, spot);
    run(&mut sim, 60);
    assert_eq!(count(&sim, |t| t.cover == Cover::Flood), 0, "not before its time");
    assert_eq!(sim.nature_for(A).hazards[0].ready, 1);
    run(&mut sim, 75);
    let wet = count(&sim, |t| t.cover == Cover::Flood);
    assert!((20..200).contains(&wet), "{wet}");
    let b = |sim: &Sim, id: BuildingId| sim.buildings.get(id.0).unwrap().clone();
    assert_eq!(b(&sim, farm).trouble, Some(Trouble::Flooded));
    assert!(b(&sim, farm).hp < 0.95 && b(&sim, farm).hp > 0.5);
    assert_eq!(
        (b(&sim, house).trouble, b(&sim, house).hp),
        (None, 1.0),
        "the levee holds"
    );
    run(&mut sim, 80);
    assert_eq!(count(&sim, |t| t.cover == Cover::Flood), 0);
    assert!(count(&sim, |t| t.cover == Cover::Silt) > wet / 2);
    assert!(b(&sim, farm).site > before * 1.1, "good mud");
    assert!(b(&sim, farm).trouble.is_none() && b(&sim, farm).strain == 1.0);
    assert_eq!(sim.weathered(0), 1);
}

#[test]
fn a_fire_burns_woods_that_come_back() {
    let mut sim = valley(11, Some(Wildness::Normal));
    let home = sim.capital(A).unwrap().center();
    meadow(&mut sim, home, 26.0);
    let at = Pos::new(home.x + 14.0, home.y);
    let at = if sim.on_map(Pos::new(at.x + 8.0, at.y)).is_some() {
        at
    } else {
        Pos::new(home.x - 14.0, home.y)
    };
    wood(&mut sim, at, 7.0);
    let trees = count(&sim, |t| t.feature == Feature::Forest);
    sim.foretell(Hazard::Wildfire, at.tile(), 1.0);
    let mut lit = 0;
    for _ in 0..240 {
        run(&mut sim, 1);
        lit = lit.max(count(&sim, |t| t.cover == Cover::Fire));
    }
    let burnt = count(&sim, |t| t.feature == Feature::Charred);
    assert!(lit > 5, "{lit} at once");
    assert!((15..=105).contains(&burnt), "{burnt} of {trees}");
    assert_eq!(count(&sim, |t| t.cover == Cover::Fire), 0, "it goes out");
    assert!(count(&sim, |t| t.cover == Cover::Ash) > burnt / 2);
    run(&mut sim, 11 * 60);
    assert_eq!(count(&sim, |t| t.feature.is_regrowing()), 0);
    assert!(count(&sim, |t| t.feature.is_tree()) >= trees, "all of it grows back");
}

#[test]
fn a_fire_watch_holds_the_line() {
    let mut burnt = Vec::new();
    for watched in [false, true] {
        let mut sim = valley(11, Some(Wildness::Harsh));
        let home = sim.capital(A).unwrap().center();
        meadow(&mut sim, home, 20.0);
        wood(&mut sim, Pos::new(home.x, home.y + 8.0), 5.0);
        let hut = put(&mut sim, A, B::House, TilePos::new(home.x as u16, home.y as u16 + 8));
        if watched {
            put(
                &mut sim,
                A,
                B::FireWatch,
                TilePos::new(home.x as u16 + 4, home.y as u16 + 3),
            );
        }
        sim.foretell(Hazard::Wildfire, TilePos::new(home.x as u16, home.y as u16 + 11), 1.4);
        run(&mut sim, 200);
        burnt.push(count(&sim, |t| t.feature == Feature::Charred));
        let hp = sim.buildings.get(hut.0).expect("still there").hp;
        assert!(hp >= 0.3 && (!watched || hp == 1.0), "{hp}");
    }
    assert!(burnt[1] * 2 < burnt[0], "{burnt:?}");
}

#[test]
fn lumberjacks_never_run_out_of_woods() {
    let mut sim = valley(11, Some(Wildness::Harsh));
    let home = sim.capital(A).unwrap().center();
    meadow(&mut sim, home, 14.0);
    let grove = Pos::new(home.x + 8.0, home.y);
    // Just enough for a full crew, and not a tree more.
    wood(&mut sim, grove, 2.6);
    let camp = put(
        &mut sim,
        A,
        B::LumberCamp,
        TilePos::new(home.x as u16 + 7, home.y as u16 + 3),
    );
    sim.civs[0].pop = 10;
    let mut worst = 1.0f32;
    let mut felled = false;
    for _ in 0..90 {
        run(&mut sim, 30);
        sim.civs[0].stock[Resource::Wood.index()] = 100.0;
        sim.civs[0].stock[Resource::Food.index()] = 900.0;
        worst = worst.min(sim.buildings.get(camp.0).unwrap().site);
        felled |= count(&sim, |t| t.feature == Feature::Stumps) > 0;
    }
    assert!(felled && worst >= 0.6, "{worst}");
    // A forester next door, and there is more wood than before.
    let before = sim.land.count(grove, 9.0, &[Feature::Forest]);
    put(
        &mut sim,
        A,
        B::ForesterLodge,
        TilePos::new(home.x as u16 + 10, home.y as u16 + 3),
    );
    for _ in 0..40 {
        run(&mut sim, 30);
        sim.civs[0].stock[Resource::Food.index()] = 900.0;
    }
    let after = sim.land.count(grove, 9.0, &[Feature::Forest]);
    assert!(after > before + 5, "{before} then {after}");
}

#[test]
fn help_is_remembered() {
    let mut sim = valley(11, Some(Wildness::Normal));
    sim.civs[1].controller = Controller::Ai;
    let there = sim.capital(Z).unwrap();
    meadow(&mut sim, there.center(), 9.0);
    for k in 0..3 {
        put(&mut sim, Z, B::Farm, TilePos::new(there.x + 3, there.y - 5 + k * 3));
    }
    let id = sim.foretell(Hazard::Drought, there, 1.0);
    let aid = Command::SendAid { hazard: id, to: Z };
    assert_eq!(sim.command(A, &aid), Err(Er::NotNow), "nothing has happened yet");
    // Only time, not thought: the neighbour must not spend anything meanwhile.
    sim.civs[1].controller = Controller::Human;
    run(&mut sim, 95);
    let view = sim.nature_for(A);
    let h = view.hazards.iter().find(|h| h.id == id).expect("word gets around");
    assert!(!h.ours && h.aid.len() == 1 && !h.aid[0].sent);
    let (mine, theirs) = (sim.civs[0].has(Resource::Food), sim.opinion(Z, A));
    sim.command(A, &aid).unwrap();
    assert!(sim.civs[0].has(Resource::Food) < mine - 80.0 && sim.opinion(Z, A) > theirs + 12.0);
    assert!(sim.civs[1].temp(TempKind::HelpCame).is_some());
    assert_eq!(sim.command(A, &aid), Err(Er::NotNow), "once is enough");
    assert_eq!(sim.nature_for(A).helped, 1);
    assert_eq!(sim.command(A, &Command::SendAid { hazard: 9999, to: Z }), Err(Er::Gone));
    let farm = sim.buildings.iter().find(|b| b.kind == B::Farm).unwrap();
    assert!(farm.trouble == Some(Trouble::Parched) && farm.strain < 0.7);
}

#[test]
fn a_beast_with_a_name_is_seen_met_and_settled() {
    let mut sim = valley(11, Some(Wildness::Normal));
    let k = sim
        .nature
        .tales
        .iter()
        .position(|t| t.legend == Legend::LanternStag)
        .expect("a stag");
    let near = sim.capital(A).unwrap();
    for n in 0..SIGHTINGS {
        sim.nature.tales[k].stirs = 0;
        sim.nature.tales[k].moves = u64::MAX;
        let at = TilePos::new(near.x + 5, near.y);
        sim.nature.tales[k].home = sim.land.idx(at) as u32;
        sim.nature.tales[k].leg = Walk::resting(at);
        // Long enough for the next glimpse to count, and then not so long that the question lapses.
        run(&mut sim, if n + 1 < SIGHTINGS { 102 } else { 20 });
    }
    assert!(sim.sightings(0) >= 3);
    assert_eq!(sim.civs[0].dilemma.map(|d| d.0), Some(Dilemma::MeetStag));
    sim.command(
        A,
        &Command::AnswerDilemma {
            dilemma: Dilemma::MeetStag,
            option: 2,
        },
    )
    .unwrap();
    assert_eq!(sim.legends_settled(0), 1);
    sim.refresh_mods(0);
    let with = sim.civs[0].mods.culture;
    sim.nature.tales[k].by = None;
    sim.civs[0].mods_dirty = true;
    sim.refresh_mods(0);
    assert!((with - sim.civs[0].mods.culture - 0.08).abs() < 1e-4, "it lasts");
    sim.nature.tales[k].by = Some(A);
    // Whoever comes second gets their price back.
    let gold = sim.civs[1].has(Resource::Gold);
    sim.civs[1].dilemma = Some((Dilemma::MeetStag, u64::MAX));
    sim.command(
        Z,
        &Command::AnswerDilemma {
            dilemma: Dilemma::MeetStag,
            option: 1,
        },
    )
    .unwrap();
    assert_eq!((sim.legends_settled(1), sim.civs[1].has(Resource::Gold)), (0, gold));
    assert_eq!(
        sim.civs[1].has(Resource::Food),
        2000.0_f32.min(sim.civs[1].has(Resource::Food))
    );
}

#[test]
fn snow_and_storm_hold_people_up() {
    let mut sim = valley(11, Some(Wildness::Normal));
    let home = sim.capital(A).unwrap();
    sim.civs[0].stock[Resource::Wood.index()] = 2000.0;
    sim.foretell(Hazard::Blizzard, home, 1.0);
    run(&mut sim, 80);
    assert!((sim.going(home.center(), false) - 0.6).abs() < 1e-4);
    assert_eq!(sim.going(home.center(), true), 1.0);
    assert_eq!(sim.weather, Weather::Snow);
    let far = Pos::new(1.0, 1.0);
    assert!(far.dist(home.center()) < 40.0 || sim.going(far, false) == 1.0);
    // Without firewood it gets cold indoors.
    sim.civs[0].stock[Resource::Wood.index()] = 0.0;
    for b in sim.buildings.iter_mut() {
        b.paused = !b.is_town();
    }
    sim.civs[0].pop = 60;
    run(&mut sim, 4);
    assert!(sim.civs[0].temp(TempKind::ColdHearths).is_some());
}

#[test]
fn an_earthquake_opens_a_vein_and_fells_nothing() {
    let mut sim = valley(11, Some(Wildness::Harsh));
    let home = sim.capital(A).unwrap();
    meadow(&mut sim, home.center(), 14.0);
    let deposits = |t: &Tile| {
        matches!(
            t.feature,
            Feature::OreDeposit | Feature::StoneDeposit | Feature::GoldDeposit
        )
    };
    let (before, n) = (count(&sim, deposits), sim.buildings.len());
    sim.buildings.iter_mut().for_each(|b| b.hp = 0.5);
    sim.foretell(Hazard::Quake, TilePos::new(home.x + 7, home.y), 1.5);
    run(&mut sim, 80);
    assert_eq!(sim.buildings.len(), n);
    assert!(sim.buildings.iter().all(|b| b.hp >= 0.3));
    assert!(count(&sim, deposits) > before);
}

#[test]
fn a_wild_world_is_saved_whole_and_repeats_itself() {
    let mut sim = Sim::new(SimConfig {
        seed: 5,
        width: 160,
        height: 160,
        ai_civs: 3,
        protection_ticks: 0,
        rules: Rules {
            wildness: Some(Wildness::Harsh),
            ..Rules::default()
        },
        ..SimConfig::default()
    });
    assert!(!sim.nature.herds.is_empty() && !sim.nature.tales.is_empty());
    let mut loaded = None;
    for s in 0..32 * 60 {
        run(&mut sim, 1);
        let busy = sim.nature.hazards.iter().any(|h| h.raging(sim.tick));
        if s > 12 * 60 && busy && loaded.is_none() {
            loaded = Some(Sim::load(&sim.save()).expect("it loads"));
        } else if let Some(l) = &mut loaded {
            run(l, 1);
        }
    }
    let l = loaded.expect("something went wrong somewhere, as it should");
    assert!(l.save() == sim.save(), "the same world");
    assert!((0..3).any(|c| sim.weathered(c) > 0));
}

#[test]
fn newcomers_are_spared_the_worst() {
    let mut sim = valley(11, Some(Wildness::Harsh));
    let home = sim.capital(A).unwrap();
    meadow(&mut sim, home.center(), 16.0);
    wood(&mut sim, home.center(), 9.0);
    let hut = put(&mut sim, A, B::House, TilePos::new(home.x + 4, home.y));
    sim.civs[0].protected_until = u64::MAX;
    for _ in 0..40 {
        if sim.portend(0, Wildness::Harsh) {
            let e = sim.nature.hazards.pop().unwrap();
            assert!(!matches!(e.kind, Hazard::Wildfire | Hazard::Quake), "{:?}", e.kind);
        }
        sim.tick += TICKS_PER_SEASON / 7;
    }
    sim.tick = sim.tick / SECOND * SECOND;
    sim.foretell(Hazard::Wildfire, TilePos::new(home.x + 7, home.y), 1.5);
    run(&mut sim, 190);
    assert_eq!(sim.buildings.get(hut.0).unwrap().hp, 1.0);
}
