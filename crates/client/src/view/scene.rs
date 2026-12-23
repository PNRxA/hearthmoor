//! Draws what stands on the ground: trees, deposits, decorations, places of interest and buildings.

use super::{
    art::{Art, Sprite},
    batch::{Batch, Quad, Tint, flag},
    camera::Camera,
    comfort,
    effects::Effects,
    ground::{Ground, team_of},
    sky::Sky,
    stage::Quality,
    util::{hash, hashf, ramp},
};
use crate::mirror::Mirror;
use godot::builtin::{Rect2, Vector2};
use hm_content::*;
use hm_protocol::*;
use std::collections::HashMap;

pub const T: f32 = TILE_PX as f32;

/// The sprite batches, back to front.
pub struct Layers {
    /// Lies on the ground: shadows, rings, rubble, flowers.
    pub flat: Batch,
    /// Stands up; drawn by depth.
    pub sorted: Batch,
    /// Above everything standing: projectiles, birds, badges, weather.
    pub over: Batch,
    /// Above the fog of war: markers, footprints, cursors.
    pub top: Batch,
}

impl Layers {
    pub fn all(&mut self) -> [&mut Batch; 4] {
        [&mut self.flat, &mut self.sorted, &mut self.over, &mut self.top]
    }
}

/// Everything a drawing pass may look at.
pub struct Ctx<'a> {
    pub m: &'a Mirror,
    pub art: &'a Art,
    pub sky: &'a Sky,
    pub ground: &'a Ground,
    pub cam: &'a Camera,
    pub effects: &'a Effects,
    /// Visible area in art pixels, with room for things that reach into it.
    pub view: Rect2,
    pub dt: f32,
    /// World animation clock (stands still when paused) and wall clock.
    pub t: f32,
    pub wall: f32,
    pub picked: &'a [BuildingId],
    pub hovered: Option<BuildingId>,
    pub chosen: &'a [UnitId],
    pub hovered_unit: Option<UnitId>,
    /// Whoever is selected or pointed at in the street.
    pub person: Option<PersonId>,
    pub hovered_person: Option<PersonId>,
    /// Points that tall buildings must not hide, in art pixels.
    pub focus: &'a [Vector2],
    /// Outlines asked for by the current overlay.
    pub marks: &'a HashMap<BuildingId, Tint>,
    pub show_health: bool,
    pub quality: Quality,
    /// Buildings are being placed or an overlay is up: drop decoration that distracts.
    pub planning: bool,
}

impl Ctx<'_> {
    /// Tile range covering the view.
    pub fn tiles(&self) -> (i32, i32, i32, i32) {
        let (a, b) = (self.view.position / T, self.view.end() / T);
        let (w, h) = (self.m.map_w as i32, self.m.map_h as i32);
        (
            (a.x as i32).max(0),
            (a.y as i32).max(0),
            (b.x as i32 + 1).min(w),
            (b.y as i32 + 1).min(h),
        )
    }
    pub fn mine(&self, owner: CivId) -> bool {
        self.m.my_civ == Some(owner)
    }
}

pub fn tile_px(p: TilePos) -> Vector2 {
    Vector2::new(p.x as f32, p.y as f32) * T
}

/// Things people walk on rather than behind.
pub fn is_field(k: BuildingKind) -> bool {
    matches!(k, BuildingKind::Farm | BuildingKind::Pasture)
}

/// Ground line used for sorting, in art pixels.
pub fn depth_of(kind: BuildingKind, at: TilePos) -> f32 {
    let y = at.y as f32 * T;
    if is_field(kind) {
        y + 1.0
    } else {
        y + kind.def().size as f32 * T - 1.0
    }
}

/// Which wall-like neighbours a tile has: N=1 E=2 S=4 W=8.
pub fn wall_mask(ground: &Ground, m: &Mirror, at: TilePos, planned: &dyn Fn(i32, i32) -> bool) -> usize {
    let joins = |dx: i32, dy: i32| {
        let (x, y) = (at.x as i32 + dx, at.y as i32 + dy);
        planned(x, y)
            || ground
                .building_on(x, y)
                .and_then(|id| m.buildings.get(&id))
                .is_some_and(|b| {
                    matches!(
                        b.kind,
                        BuildingKind::Wall | BuildingKind::Gate | BuildingKind::Watchtower
                    )
                })
    };
    usize::from(joins(0, -1))
        | usize::from(joins(1, 0)) << 1
        | usize::from(joins(0, 1)) << 2
        | usize::from(joins(-1, 0)) << 3
}

/// The sprite of a building and its lit-window overlay.
pub fn building_sprite(
    art: &Art,
    sky: &Sky,
    kind: BuildingKind,
    at: TilePos,
    tier: u8,
    walls: usize,
) -> (Sprite, Option<Sprite>) {
    let h = hash(at.x as i32, at.y as i32, 21);
    match kind {
        BuildingKind::House => {
            let t = (tier.clamp(1, 4) - 1) as usize;
            let v = h as usize % art.house[t].len();
            (art.house[t][v], art.house_night[t].get(v).copied().flatten())
        }
        BuildingKind::Wall => (art.wall[walls & 15], None),
        BuildingKind::Gate => {
            let vertical = walls & 5 != 0 && walls & 10 == 0;
            (art.gate[usize::from(vertical)], art.night[kind.index()])
        }
        BuildingKind::Farm => {
            let s = sky.season_at((h & 255) as f32 / 256.0);
            (art.farm[s.index()], None)
        }
        k => (art.building[k.index()], art.night[k.index()]),
    }
}

/// Decorations that suit a terrain in a season; repeats make one more common.
fn deco_for(t: Terrain, s: Season) -> &'static [&'static str] {
    use Terrain::*;
    match (t, s) {
        (DeepWater | Mountain, _) => &[],
        (Water, Season::Winter) => &["ice_patch"],
        (Water, _) => &["lily_pads", "seaweed", "lily_pads"],
        (Sand, _) => &["shells", "driftwood", "starfish", "rock", "pebbles", "dead_bush"],
        (Snow, _) | (Grass | Meadow | Hills | Marsh | Tundra, Season::Winter) => {
            &["snow_lump", "snow_tufts", "snow_tufts", "rock", "stump"]
        }
        (Marsh, _) => &[
            "cattails",
            "cattails",
            "tall_grass",
            "lily_pads",
            "log",
            "mushrooms_red",
            "fern",
        ],
        (Savanna, _) => &[
            "tuft_dry",
            "tuft_dry",
            "cactus",
            "ant_hill",
            "bones",
            "rock",
            "dead_bush",
        ],
        (Grass, Season::Autumn) => &[
            "fallen_leaves",
            "fallen_leaves",
            "mushrooms",
            "tuft_dry",
            "stump",
            "log",
        ],
        (Meadow, Season::Autumn) => &["fallen_leaves", "tall_grass", "tuft_dry", "mushrooms_red", "poppies"],
        (Grass, _) => &[
            "tuft",
            "tuft",
            "clover",
            "tall_grass",
            "flowers_white",
            "bush",
            "pebbles",
            "flowers_yellow",
        ],
        (Meadow, _) => &[
            "flowers_white",
            "flowers_yellow",
            "flowers_violet",
            "flowers_blue",
            "flowers_pink",
            "poppies",
            "clover",
            "tall_grass",
        ],
        (Tundra, _) => &["tuft_dry", "rock_mossy", "pebbles", "snow_lump", "dead_bush"],
        (Hills, _) => &["rock", "pebbles", "tuft", "rock_mossy", "flowers_violet"],
    }
}

fn deco_chance(t: Terrain) -> f32 {
    match t {
        Terrain::Meadow => 0.30,
        Terrain::Marsh => 0.24,
        Terrain::Grass => 0.14,
        Terrain::Water => 0.012,
        _ => 0.08,
    }
}

pub fn draw_nature(c: &Ctx, l: &mut Layers) {
    let (x0, y0, x1, y1) = c.tiles();
    for y in y0..y1 {
        for x in x0..x1 {
            let p = TilePos::new(x as u16, y as u16);
            let Some(tile) = c.m.tile(p) else { continue };
            if c.ground.building_on(x, y).is_some() {
                continue;
            }
            let (px, py) = (x as f32 * T, y as f32 * T);
            let h = hash(x, y, 1);
            let hf = hashf(x, y, 2);
            let season = c.sky.season_at(hf);
            if tile.feature == Feature::None {
                if tile.road || c.planning || hashf(x, y, 3) > deco_chance(tile.terrain) {
                    continue;
                }
                let groups = deco_for(tile.terrain, season);
                if groups.is_empty() {
                    continue;
                }
                // Neighbouring tiles tend to share a kind, so flowers grow in drifts.
                let patch = hash(x >> 2, y >> 2, 4) as usize;
                let pick = if h & 7 < 5 { patch } else { (h >> 3) as usize };
                let Some(&s) = c.art.deco.get(groups[pick % groups.len()]) else {
                    continue;
                };
                let (jx, jy) = ((h >> 12 & 7) as f32 - 3.0, (h >> 16 & 7) as f32 - 3.0);
                l.flat.push(Quad::new(s, px + jx, py + jy).flags(flag::SWAY));
                continue;
            }
            let set = &c.art.feature[tile.feature.index()][season.index()];
            if set.is_empty() {
                continue;
            }
            let s = set[h as usize % set.len()];
            if tile.feature == Feature::Fish {
                l.flat.push(Quad::new(s.at(c.t + hf * 5.0), px, py).alpha(0.9));
            } else if tile.feature.is_tree() {
                let (jx, jy) = ((h >> 8 & 7) as f32 - 3.0, (h >> 12 & 7) as f32 - 4.0);
                l.sorted
                    .push_at(py + jy + 13.0, Quad::new(s, px + jx, py + jy).flags(flag::SWAY));
            } else {
                let sway = if matches!(tile.feature, Feature::Reeds | Feature::Berries) {
                    flag::SWAY
                } else {
                    0
                };
                l.sorted
                    .push_at(py + 12.0, Quad::new(s.at(c.t + hf * 9.0), px, py).flags(sway));
            }
        }
    }
    for p in c.m.pois.values() {
        let at = tile_px(p.at);
        if c.view.contains_point(at) {
            let s = c.art.poi[p.kind.index()][usize::from(p.spent)];
            l.sorted.push_at(at.y + 13.0, Quad::new(s.at(c.t), at.x, at.y));
            if let (Some((mx, my)), false) = (s.smoke, p.spent) {
                let from = at + Vector2::new((mx - s.ox) as f32, (my - s.oy) as f32);
                smoke(c, l, from, at.y + 13.0, 3, 0.3, Tint::None, 0.6);
            }
            if !p.spent && !matches!(p.kind, PoiKind::RaiderCamp | PoiKind::PirateCove) {
                let tw = (c.t * 0.7 + hashf(p.at.x as i32, p.at.y as i32, 9)).fract();
                if tw < 0.4 {
                    let q = Quad::new(
                        c.art.fx.sparkle.once(tw / 0.4),
                        at.x + 8.0 + (tw * 20.0).round(),
                        at.y - 6.0,
                    );
                    l.over.push(q.flags(flag::UNLIT));
                }
            }
        }
    }
}

/// Squash and stretch for a building that just went up, `a` seconds ago.
fn pop_scale(a: f32) -> (f32, f32) {
    let grow = ramp(0.0, 0.10, a) * 0.45 + 0.55;
    let ring = (-a * 8.0).exp() * (a * 26.0).cos() * 0.22 * ramp(0.02, 0.1, a);
    (grow.max(0.8) - ring * 0.6, grow + ring)
}

fn show_windows(c: &Ctx, b: &BuildingView) -> f32 {
    // People come home and go to bed at different times.
    let h = hashf(b.at.x as i32, b.at.y as i32, 31);
    let late = b.kind == BuildingKind::House && c.sky.night > 0.95 && h < 0.4;
    if matches!(b.state, BuildingState::Paused | BuildingState::NoWorkers) || late {
        return 0.0;
    }
    ramp(h * 0.5, h * 0.5 + 0.3, c.sky.lamps)
}

pub fn draw_buildings(c: &Ctx, l: &mut Layers) {
    let reach = c.view.grow(5.0 * T);
    for b in c.m.buildings.values() {
        let at = tile_px(b.at);
        if reach.contains_point(at) {
            draw_building(c, l, b, at);
        }
    }
}

fn draw_building(c: &Ctx, l: &mut Layers, b: &BuildingView, at: Vector2) {
    let size = b.kind.def().size as f32;
    let foot = Vector2::new(at.x + size * T / 2.0, at.y + size * T);
    let team = team_of(c.m, Some(b.owner));
    let h = hashf(b.at.x as i32, b.at.y as i32, 41);
    let depth = depth_of(b.kind, b.at);
    let walls = match b.kind {
        BuildingKind::Wall | BuildingKind::Gate => wall_mask(c.ground, c.m, b.at, &|_, _| false),
        _ => 0,
    };
    let (sprite, night) = building_sprite(c.art, c.sky, b.kind, b.at, b.tier, walls);
    let idle = matches!(b.state, BuildingState::Paused | BuildingState::NoWorkers);
    let anim = if idle { 0.0 } else { c.t + h * 7.0 };
    let selected = c.picked.contains(&b.id);
    let hovered = c.hovered == Some(b.id);
    let outline = if selected {
        Some(Tint::Select)
    } else if hovered {
        Some(Tint::White)
    } else {
        c.marks.get(&b.id).copied()
    };
    // Look through towers and wonders that stand in front of what matters.
    let behind = Rect2::new(
        Vector2::new(at.x, at.y - sprite.oy as f32),
        Vector2::new(size * T, sprite.oy as f32 - 6.0),
    );
    let see_through = sprite.oy > 40 && !hovered && !selected && c.focus.iter().any(|p| behind.contains_point(*p));
    let body = if see_through { 0.38 } else { 1.0 };
    let (sx, sy) = c.effects.pop(b.at).map_or((1.0, 1.0), |a| {
        if comfort::reduced_motion() {
            (1.0, 1.0)
        } else {
            pop_scale(a)
        }
    });
    // Re-anchor at the middle of the south edge, so scaling grows from the ground.
    let plant = |mut s: Sprite| {
        s.ox += (size * T / 2.0) as i16;
        s.oy += (size * T) as i16;
        s
    };
    let quad = |l: &mut Layers, s: Sprite, night: bool, alpha: f32| {
        let mut q = Quad::new(plant(s), foot.x, foot.y)
            .team(team)
            .scale(sx, sy)
            .alpha(alpha);
        if night {
            q.flags |= flag::UNLIT;
        } else {
            // Fields have winter art, and snow would cut a wall into blocks where it runs north.
            if b.kind != BuildingKind::Farm && walls & 1 == 0 {
                q.flags |= flag::SNOWCAP;
            }
            if let Some(t) = outline {
                q.flags |= flag::OUTLINE;
                q.tint = t;
            }
        }
        l.sorted.push_at(depth, q);
    };
    let low = is_field(b.kind) || matches!(b.kind, BuildingKind::Wall | BuildingKind::Gate | BuildingKind::Garden);
    let mut shadow = |s: Sprite, alpha: f32| {
        if !low {
            let mut q = Quad::new(plant(s), foot.x + 1.0, foot.y - 2.0)
                .scale(sx, 0.42 * sy)
                .tint(Tint::Shadow);
            q.flags = flag::SOLID;
            q.lean = 0.85;
            l.flat.push(q.alpha(alpha));
        }
    };

    if let BuildingState::Constructing(p) = b.state {
        let p = p.clamp(0.0, 1.0);
        let scaffold = c.art.scaffold[(size as usize).clamp(1, 4) - 1];
        shadow(scaffold, 0.8);
        let whole = sprite.frame(0);
        let rows = (whole.h as f32 * p * 0.95) as u16;
        if rows > 0 {
            quad(l, whole.bottom(rows), false, body);
        }
        // Low works like walls need no poles around them once they stand.
        if !low || p < 0.5 {
            quad(l, scaffold.once(p), false, 1.0);
        }
        let w = (size * T - 6.0).max(12.0);
        bar(c.art, &mut l.over, foot.x - w / 2.0, at.y - 6.0, w, p, Tint::Select);
        return;
    }

    shadow(sprite.at(anim), 1.0);
    quad(l, sprite.at(anim), false, body);
    super::life::adorn(c, l, b, at, team, depth, body);
    let lit = show_windows(c, b);
    if let (Some(n), true) = (night, lit > 0.0) {
        quad(l, n.at(anim), true, lit * body);
    }

    let burning = b.state == BuildingState::Burning;
    if let Some((mx, my)) = sprite.smoke {
        let working = b.state == BuildingState::Working;
        let home = b.kind == BuildingKind::House
            && (c.sky.season == Season::Winter || !(0.36..0.68).contains(&c.sky.time_of_day))
            && h < 0.75;
        if working || home || b.kind == BuildingKind::TownCenter {
            let from = Vector2::new(at.x - sprite.ox as f32 + mx as f32, at.y - sprite.oy as f32 + my as f32);
            let n = if home { 3 } else { 4 };
            smoke(c, l, from, depth, n, h, Tint::None, if home { 0.55 } else { 0.75 });
        }
    }
    let hurt = 1.0 - b.hp / b.max_hp.max(1.0);
    if burning || (hurt > 0.5 && !low) {
        let n = if burning { 2 + size as i32 } else { 1 };
        let beat = comfort::flame_beat();
        for i in 0..n {
            let (fx, fy) = (hashf(b.id.0 as i32, i, 51), hashf(b.id.0 as i32, i, 52));
            let p = Vector2::new(at.x + 4.0 + fx * (size * T - 8.0), foot.y - 5.0 - fy * size * T * 0.8);
            l.sorted.push_at(
                depth + 0.5,
                Quad::new(c.art.fx.fire.at(c.t * beat + fx * 3.0), p.x.round(), p.y.round()).flags(flag::UNLIT),
            );
            if i < 2 {
                smoke(c, l, p - Vector2::new(0.0, 7.0), depth, 5, fx, Tint::Soot, 0.8);
            }
        }
    }

    if selected && b.kind != BuildingKind::Wall {
        let frame = c.art.fx.frame[(size as usize).clamp(1, 4) - 1].at(c.wall);
        l.over
            .push(Quad::new(frame, at.x, at.y).tint(Tint::Select).flags(flag::UNLIT));
    }

    let top = at.y - sprite.oy as f32;
    let mine = c.mine(b.owner);
    if b.max_hp > 0.0 && (hurt > 0.01 || c.show_health || (selected && b.kind != BuildingKind::Wall)) {
        let w = (size * T - 6.0).clamp(12.0, 40.0);
        bar(
            c.art,
            &mut l.over,
            foot.x - w / 2.0,
            top - 3.0,
            w,
            1.0 - hurt,
            health_tint(1.0 - hurt),
        );
    }
    if mine {
        badge(
            c,
            l,
            b,
            Vector2::new(foot.x, top - if hurt > 0.01 { 5.0 } else { 0.0 }),
            h,
        );
    }
}

pub fn health_tint(f: f32) -> Tint {
    if f > 0.6 {
        Tint::Good
    } else if f > 0.3 {
        Tint::Warn
    } else {
        Tint::Bad
    }
}

/// A framed bar, three pixels tall inside its outline.
pub fn bar(art: &Art, b: &mut Batch, x: f32, y: f32, w: f32, f: f32, tint: Tint) {
    let (x, y, w) = (x.round(), y.round(), w.round());
    let p = art.shapes.px;
    b.push(Quad::rect(p, x - 1.0, y - 1.0, w + 2.0, 4.0, Tint::Ink));
    b.push(Quad::rect(p, x, y, w, 2.0, Tint::Soot));
    let fill = (w * f.clamp(0.0, 1.0)).ceil();
    b.push(Quad::rect(p, x, y, fill, 2.0, tint));
    b.push(Quad::rect(p, x, y, fill, 1.0, Tint::White).alpha(0.3));
}

/// A steady column of puffs drifting downwind. Needs no state: each puff is a phase of the clock.
#[allow(clippy::too_many_arguments)]
pub(super) fn smoke(c: &Ctx, l: &mut Layers, from: Vector2, depth: f32, n: i32, seed: f32, tint: Tint, alpha: f32) {
    for i in 0..n {
        let age = c.t * 0.30 + seed * 13.0 + i as f32 / n as f32;
        let lap = age.floor() as i32;
        let a = age.fract();
        let wobble = (a * 7.0 + hashf(lap, i, 61) * 6.0).sin() * 1.6;
        let x = from.x + a * a * 15.0 * c.sky.wind + wobble * a;
        let y = from.y - a * 25.0;
        let s = c.art.fx.smoke.once(a);
        let fade = ramp(0.0, 0.12, a) * (1.0 - ramp(0.55, 1.0, a));
        l.sorted.push_at(
            depth + 1.0,
            Quad::new(s, x.round(), y.round()).tint(tint).alpha(alpha * fade),
        );
    }
}

fn badge(c: &Ctx, l: &mut Layers, b: &BuildingView, at: Vector2, seed: f32) {
    let fx = &c.art.fx;
    let icon = match b.state {
        BuildingState::NoWorkers => fx.badge_idle,
        BuildingState::Paused => fx.badge_paused,
        BuildingState::MissingInput(_) => fx.badge_missing,
        BuildingState::StorageFull(_) => fx.badge_full,
        BuildingState::Burning => fx.badge_fire,
        _ => return,
    };
    let bob = comfort::sway((c.wall * 2.4 + seed * 9.0).sin() * 1.4).round();
    let (x, y) = (at.x.round(), at.y.round() - 1.0 + bob);
    let lacking = match b.state {
        BuildingState::MissingInput(r) => c.art.resource[r.index()],
        _ => None,
    };
    if let Some(res) = lacking {
        l.over.push(Quad::new(c.art.shapes.bubble, x, y).flags(flag::UNLIT));
        l.over.push(Quad::new(res, x, y - 12.0).flags(flag::UNLIT));
        return;
    }
    l.over.push(Quad::new(icon, x, y).flags(flag::UNLIT));
}
