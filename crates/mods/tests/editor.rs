//! The map editor: strokes, undoing them, symmetry, and what it says about maps that cannot be played.

use hm_content::*;
use hm_mods::{
    MapFile, check,
    edit::{Dirt, Editor, Ground, Symmetry, Tool},
};
use hm_protocol::TilePos;

fn at(x: u16, y: u16) -> TilePos {
    TilePos::new(x, y)
}
fn ground(terrain: Terrain) -> Tool {
    Tool::Ground(Ground { terrain, fresh: false })
}
fn stroke(e: &mut Editor, t: Tool, all: &[(u16, u16)]) {
    e.press(t, at(all[0].0, all[0].1));
    all[1..].iter().for_each(|p| e.drag(at(p.0, p.1)));
    e.release();
}
fn new() -> Editor {
    Editor::new(Editor::blank(96, 96))
}

#[test]
fn a_stroke_is_one_step() {
    let mut e = new();
    let before = e.map().clone();
    assert!(e.is_saved() && !e.can_undo());
    stroke(&mut e, ground(Terrain::Sand), &[(20, 20), (40, 30), (20, 40)]);
    // No gaps, however fast the hand was.
    assert_eq!(e.map().terrain[e.map().idx(at(30, 25))], Terrain::Sand);
    let after = e.map().clone();
    assert!(!e.is_saved() && e.undo() && !e.undo());
    assert_eq!(e.map(), &before);
    assert!(e.is_saved() && e.redo() && !e.redo());
    assert_eq!(e.map(), &after);
    e.has_saved();
    e.undo();
    assert!(!e.is_saved());
    // What was undone is gone once something else is done.
    stroke(&mut e, Tool::Start, &[(48, 48)]);
    assert!(!e.can_redo() && !e.is_saved());
}

#[test]
fn everything_can_be_undone() {
    let mut e = Editor::new(Editor::random(5, 128, 128, MapKind::Continent));
    let before = e.map().clone();
    e.take_dirt();
    e.size = 7;
    let lake = Ground {
        terrain: Terrain::DeepWater,
        fresh: true,
    };
    let tools = [
        Tool::Raise,
        Tool::Lower,
        Tool::Growth(Feature::Pine, 60),
        Tool::River,
        Tool::Clear,
        Tool::Start,
        Tool::Site(PoiKind::Ruins),
        Tool::Herd(Beast::Deer),
        Tool::Fill(lake),
        ground(Terrain::Hills),
    ];
    for s in Symmetry::ALL {
        e.symmetry = s;
        for t in tools {
            stroke(&mut e, t, &[(50, 50), (70, 61), (64, 80)]);
            // It stays a map that can be written and read.
            let m = MapFile::read("m", e.map().write().as_bytes()).unwrap();
            assert_eq!(&m, e.map(), "{t:?} {s:?}");
        }
        e.mirror();
    }
    assert_ne!(e.take_dirt(), Dirt::Nothing);
    while e.undo() {}
    assert_eq!(e.map().terrain, before.terrain);
    assert_eq!((&e.map().feature, &e.map().fresh), (&before.feature, &before.fresh));
    assert_eq!((&e.map().starts, &e.map().sites), (&before.starts, &before.sites));
}

#[test]
fn mirrored_maps_are_mirrored() {
    for s in &Symmetry::ALL[1..] {
        let mut e = Editor::new(Editor::random(8, 128, 128, MapKind::Islands));
        e.symmetry = *s;
        e.mirror();
        stroke(&mut e, Tool::Growth(Feature::Forest, 50), &[(30, 40), (60, 44)]);
        stroke(&mut e, Tool::River, &[(40, 90), (20, 20)]);
        stroke(&mut e, Tool::Start, &[(33, 33)]);
        let m = e.map();
        for i in 0..m.terrain.len() {
            for q in s.images(m.pos(i), m.w, m.h) {
                let j = m.idx(q);
                assert_eq!(
                    (m.terrain[i], m.feature[i], m.fresh[i]),
                    (m.terrain[j], m.feature[j], m.fresh[j]),
                    "{s:?}"
                );
            }
        }
        for p in &m.starts {
            assert!(s.images(*p, m.w, m.h).iter().all(|q| m.starts.contains(q)), "{s:?}");
        }
    }
}

#[test]
fn height_has_steps() {
    let mut e = Editor::new(MapFile::sea(64, 64));
    let seen: Vec<Terrain> = (0..6)
        .map(|_| {
            stroke(&mut e, Tool::Raise, &[(30, 30)]);
            e.map().terrain[e.map().idx(at(30, 30))]
        })
        .collect();
    use Terrain::*;
    assert_eq!(seen, [Water, Sand, Grass, Hills, Mountain, Mountain]);
}

#[test]
fn it_says_what_is_wrong() {
    let mut e = new();
    let said = |e: &Editor| {
        check::obstacle(e.map())
            .map(|f| hm_words::english(&f.text))
            .unwrap_or_default()
    };
    assert!(said(&e).starts_with("There is no starting place."));
    stroke(&mut e, Tool::Start, &[(48, 48)]);
    assert_eq!(said(&e), "");
    assert!(
        check::check(e.map())
            .iter()
            .any(|f| hm_words::english(&f.text).contains("no stone near starting place 1"))
    );
    stroke(&mut e, Tool::Start, &[(58, 48)]);
    assert!(said(&e).contains("too close to each other"));
    e.undo();
    e.size = 1;
    stroke(&mut e, ground(Terrain::Water), &[(48, 47)]);
    assert!(said(&e).contains("no room for a town hall"));
    e.undo();
    // A moat around it.
    e.round = false;
    stroke(
        &mut e,
        ground(Terrain::Water),
        &[(42, 42), (54, 42), (54, 54), (42, 54), (42, 42)],
    );
    assert!(said(&e).contains("cut off"), "{}", said(&e));
    e.undo();
    stroke(&mut e, Tool::Site(PoiKind::PirateCove), &[(30, 30)]);
    assert!(said(&e).contains("coast"));
    assert!(
        !e.suits(Tool::Site(PoiKind::PirateCove), at(30, 30)) && e.suits(Tool::Site(PoiKind::PirateCove), at(4, 30))
    );
    e.undo();
    stroke(&mut e, Tool::Herd(Beast::Boar), &[(1, 1)]);
    assert!(said(&e).contains("herd stands in water"));
}

/// Strokes anywhere, in any order, never leave a map that cannot be read, or a world that cannot run.
#[test]
fn a_child_with_a_brush() {
    let mut n = 0x1234_5678u32;
    let mut roll = |most: u32| {
        n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (n >> 8) % most
    };
    let mut e = Editor::new(Editor::blank(64, 80));
    for _ in 0..1500 {
        e.symmetry = Symmetry::ALL[roll(6) as usize];
        (e.size, e.round) = (roll(20) as i32, roll(2) == 0);
        let terrain = Terrain::ALL[roll(11) as usize];
        let g = Ground {
            terrain,
            fresh: terrain.is_water() && roll(2) == 0,
        };
        let tool = match roll(12) {
            0..=2 => Tool::Ground(g),
            3 | 4 => Tool::Growth(Feature::ALL[roll(13) as usize], roll(101) as u8),
            5 => Tool::Raise,
            6 => Tool::Lower,
            7 => Tool::River,
            8 => Tool::Start,
            9 => Tool::Site(PoiKind::ALL[roll(6) as usize]),
            10 => Tool::Herd(Beast::ALL[roll(5) as usize]),
            _ => Tool::Clear,
        };
        e.press(tool, at(roll(70) as u16, roll(90) as u16));
        for _ in 0..roll(4) {
            e.drag(at(roll(70) as u16, roll(90) as u16));
        }
        match roll(8) {
            0 => {
                e.undo();
            }
            1 => {
                e.redo();
            }
            _ => e.release(),
        }
    }
    MapFile::read("m", e.map().write().as_bytes()).unwrap();
    // Whatever is there, a world can be made of it as soon as somebody can start.
    if check::obstacle(e.map()).is_none() {
        let mut sim = hm_sim::Sim::on(hm_sim::SimConfig::default(), e.map().made());
        (0..600).for_each(|_| sim.step());
    }
}

/// Maps without a rim of sea, very small ones and very large ones.
#[test]
fn land_to_the_very_edge() {
    for (w, h) in [(64, 64), (64, 200), (512, 512)] {
        let mut m = MapFile::sea(w, h);
        m.terrain.fill(Terrain::Grass);
        let mut e = Editor::new(m);
        for p in [(20, 20), (w - 20, h - 20)] {
            stroke(&mut e, Tool::Start, &[p]);
        }
        stroke(&mut e, Tool::Growth(Feature::Forest, 90), &[(0, 0), (w - 1, 0)]);
        stroke(&mut e, Tool::Site(PoiKind::RaiderCamp), &[(0, h - 1)]);
        stroke(&mut e, Tool::Herd(Beast::Wolves), &[(w - 1, 0)]);
        assert_eq!(check::obstacle(e.map()), None);
        let cfg = hm_sim::SimConfig {
            ai_civs: 3,
            protection_ticks: 0,
            ..Default::default()
        };
        let mut sim = hm_sim::Sim::on(cfg, e.map().made());
        assert_eq!(sim.size(), (w, h));
        for _ in 0..if w > 500 { 600 } else { 9000 } {
            sim.step();
        }
        hm_sim::Sim::load(&sim.save()).unwrap();
    }
}

#[test]
fn saving_in_the_middle_of_a_stroke() {
    let mut e = new();
    e.press(ground(Terrain::Sand), at(20, 20));
    e.drag(at(30, 20));
    e.has_saved();
    e.release();
    assert!(e.is_saved() && e.can_undo());
    assert!(e.undo() && !e.is_saved());
    assert!(e.redo() && e.is_saved());
}
