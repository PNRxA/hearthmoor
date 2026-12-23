//! Squads: several figures in loose formation, gliding between server updates.

use super::{
    art::{Anim, Dir},
    batch::{Batch, Quad, Tint, flag},
    comfort,
    ground::team_of,
    scene::{Ctx, Layers, T, bar, health_tint},
    ships,
    util::{hash, hashf},
};
use godot::builtin::Vector2;
use hm_content::*;
use hm_protocol::*;
use std::{collections::HashMap, time::Instant};

const MAX_FIGURES: usize = 6;
/// Squads closer than this, in tiles, close ranks.
const CROWD: f32 = 1.9;

#[derive(Clone, Copy)]
struct Figure {
    pos: Vector2,
    dir: Dir,
    left: bool,
    moving: bool,
}

pub struct Squad {
    /// Interpolated centre, in art pixels.
    pub pos: Vector2,
    pub kind: UnitKind,
    pub owner: Option<CivId>,
    figures: [Figure; MAX_FIGURES],
    /// How many of them are drawn. The rest stand wherever they were last seen.
    shown: usize,
    hp: f32,
    pub flash: f32,
    /// Seconds since the last shot, so releases line up with projectiles.
    pub swing: f32,
    /// How closely the figures stand, 1 in the open and less in a crowd.
    tight: f32,
    seen: u32,
}

#[derive(Default)]
pub struct Squads {
    pub map: HashMap<UnitId, Squad>,
    /// Ships that came into sight since this was last emptied.
    pub sails: Vec<UnitId>,
    frame: u32,
}

/// Loose formation around the centre, in art pixels, nearest places first.
fn place(kind: UnitKind, id: UnitId, i: usize, n: usize) -> Vector2 {
    let wide = if kind.def().class == UnitClass::Cavalry {
        1.45
    } else {
        1.0
    };
    const SPOTS: [&[(f32, f32)]; 6] = [
        &[(0.0, 0.0)],
        &[(-5.0, -1.0), (5.0, 1.0)],
        &[(0.0, 4.0), (-7.0, -3.0), (7.0, -3.0)],
        &[(-5.0, 4.0), (6.0, 4.0), (-6.0, -4.0), (5.0, -4.0)],
        &[(0.0, 0.0), (-9.0, 4.0), (9.0, 5.0), (-7.0, -5.0), (7.0, -5.0)],
        &[
            (-5.0, 1.0),
            (5.0, 0.0),
            (-10.0, -5.0),
            (10.0, 6.0),
            (0.0, -7.0),
            (0.0, 7.0),
        ],
    ];
    let (x, y) = SPOTS[n.clamp(1, 6) - 1][i];
    let h = hash(id.0 as i32, i as i32, 71);
    let j = if n > 1 { 1.0 } else { 0.0 };
    Vector2::new(
        x * wide + ((h & 3) as f32 - 1.5) * j,
        y * wide.sqrt() + ((h >> 4 & 3) as f32 - 1.5) * j,
    )
}

pub fn figure_count(u: &UnitView) -> usize {
    let full = u.kind.def().figures.clamp(1, MAX_FIGURES as u8) as f32;
    ((full * u.hp / u.max_hp.max(1.0)).ceil() as usize).clamp(1, full as usize)
}

impl Squad {
    /// Which way its first figure looks, whether that is mirrored, and whether it moves.
    pub fn heading(&self) -> (Dir, bool, bool) {
        let f = &self.figures[0];
        (f.dir, f.left, f.moving)
    }
    /// Figures to draw: a crowded squad shows no more than three, or neighbours would run together.
    fn room(&self, u: &UnitView) -> usize {
        figure_count(u).min(if self.tight < 0.8 { 3 } else { MAX_FIGURES })
    }
}

impl Squads {
    pub fn clear(&mut self) {
        self.map.clear();
    }

    pub fn update(&mut self, m: &crate::mirror::Mirror, dt: f32) {
        self.frame = self.frame.wrapping_add(1);
        let now = Instant::now();
        // Squads close ranks when others are near, so that each stays a group of its own.
        let cell = |p: Pos| ((p.x / CROWD) as i32, (p.y / CROWD) as i32);
        let mut spots: HashMap<(i32, i32), Vec<(UnitId, Pos)>> = HashMap::with_capacity(m.units.len());
        for (id, t) in &m.units {
            spots.entry(cell(t.view.pos)).or_default().push((*id, t.view.pos));
        }
        for (id, track) in &m.units {
            let u = &track.view;
            let (cx, cy) = cell(u.pos);
            let crowded = (-1..=1).any(|dx| {
                (-1..=1).any(|dy| {
                    let there = spots.get(&(cx + dx, cy + dy));
                    there.is_some_and(|s| s.iter().any(|(o, p)| o != id && p.dist(u.pos) < CROWD))
                })
            });
            let at = track.at(now);
            let pos = Vector2::new(at.x, at.y) * T;
            if u.kind.is_ship() && !self.map.contains_key(id) {
                self.sails.push(*id);
            }
            let s = self.map.entry(*id).or_insert_with(|| Squad {
                pos,
                kind: u.kind,
                owner: u.owner,
                figures: std::array::from_fn(|i| Figure {
                    pos,
                    dir: Dir::South,
                    left: hash(id.0 as i32, i as i32, 72) & 1 == 0,
                    moving: false,
                }),
                shown: 0,
                hp: u.hp,
                flash: 0.0,
                swing: 99.0,
                tight: 1.0,
                seen: 0,
            });
            s.seen = self.frame;
            let tight = if crowded { 0.66 } else { 1.0 };
            s.tight += (tight - s.tight) * (1.0 - (-dt * 3.0).exp());
            let n = s.room(u);
            let before = std::mem::replace(&mut s.shown, n);
            s.pos = pos;
            if u.hp < s.hp - 0.01 {
                s.flash = 0.13;
            }
            s.hp = u.hp;
            s.flash -= dt;
            s.swing += dt;
            let target = u
                .target
                // Ships fire from their sides.
                .filter(|_| u.activity == UnitActivity::Fighting && !u.kind.is_ship())
                .map(|t| Vector2::new(t.x, t.y) * T);
            let marching = u.activity != UnitActivity::Idle && u.activity != UnitActivity::Fighting;
            for (i, f) in s.figures.iter_mut().enumerate().take(n) {
                let goal = pos + place(u.kind, *id, i, n) * s.tight;
                let off = goal - f.pos;
                // Newcomers and those left far behind take their place at once.
                if i >= before || off.length() > 5.0 * T {
                    f.pos = goal;
                    continue;
                }
                // Everyone reacts a little differently.
                let rate = if u.kind.is_ship() { 3.5 } else { 7.0 } + hashf(id.0 as i32, i as i32, 73) * 4.0;
                let step = off * (1.0 - (-dt * rate).exp());
                f.pos += step;
                let speed = step.length() / dt.max(0.001);
                f.moving = speed > if f.moving { 4.0 } else { 9.0 };
                let look = match target {
                    Some(t) if !f.moving || speed < 14.0 => t - f.pos,
                    _ if f.moving || marching && speed > 1.0 => step,
                    _ => continue,
                };
                if look.length() > 0.001 {
                    if look.x.abs() > look.y.abs() * 0.9 {
                        f.dir = Dir::East;
                        f.left = look.x < 0.0;
                    } else {
                        f.dir = if look.y < 0.0 { Dir::North } else { Dir::South };
                    }
                }
            }
        }
        let frame = self.frame;
        self.map.retain(|_, s| s.seen == frame);
    }

    /// Someone at `from` just loosed a shot. Returns what kind of squad it was, if it can be seen.
    pub fn strike(&mut self, m: &crate::mirror::Mirror, from: Pos) -> Option<UnitKind> {
        let near = m
            .units
            .values()
            .filter(|t| t.view.kind.def().range > 2.0 && t.view.pos.dist(from) < 1.0);
        let shooter = near.min_by(|a, b| a.view.pos.dist(from).total_cmp(&b.view.pos.dist(from)));
        let shooter = shooter?;
        if let Some(s) = self.map.get_mut(&shooter.view.id) {
            s.swing = 0.0;
        }
        Some(shooter.view.kind)
    }

    pub fn draw(&self, c: &Ctx, l: &mut Layers) {
        let reach = c.view.grow(T * 2.0);
        for (id, s) in &self.map {
            let Some(track) = c.m.units.get(id) else { continue };
            if !reach.contains_point(s.pos) {
                continue;
            }
            let u = &track.view;
            if u.kind.is_ship() {
                ships::draw(c, l, *id, u, s);
                continue;
            }
            let def = u.kind.def();
            let n = s.shown;
            let team = team_of(c.m, u.owner);
            let chosen = c.chosen.contains(id);
            let hovered = c.hovered_unit == Some(*id);
            let big = matches!(def.class, UnitClass::Cavalry | UnitClass::Siege) || u.kind == UnitKind::Caravan;
            let fighting = u.activity == UnitActivity::Fighting;
            for (i, f) in s.figures.iter().enumerate().take(n) {
                let (x, y) = (c.cam.snap(f.pos.x), c.cam.snap(f.pos.y));
                let phase = hashf(id.0 as i32, i as i32, 74);
                let anim = if fighting && !f.moving && def.attack > 0.0 {
                    Anim::Attack
                } else if f.moving {
                    Anim::Walk
                } else {
                    Anim::Idle
                };
                let sheet = c.art.unit[u.kind.index()][anim as usize][f.dir as usize];
                let sprite = if anim == Anim::Attack {
                    // One swing per attack, then a breath.
                    let t = if def.range > 2.0 {
                        (s.swing - phase * 0.05).max(0.0)
                    } else {
                        (c.t / def.attack_secs + phase * 0.35).fract() * def.attack_secs
                    };
                    let len = sheet.n as f32 / if sheet.fps > 0.0 { sheet.fps } else { 8.0 };
                    if t < len { sheet.at(t) } else { sheet.frame(0) }
                } else {
                    sheet.at(c.t + phase * 3.0)
                };
                if chosen || hovered {
                    let tint = if !chosen {
                        Tint::Neutral
                    } else if u.owner == c.m.my_civ {
                        Tint::Friend
                    } else {
                        Tint::Foe
                    };
                    let ring = c.art.fx.ring[usize::from(big)].at(c.wall);
                    l.flat.push(Quad::new(ring, x, y).tint(tint).flags(flag::UNLIT));
                }
                let shade = c.art.shapes.shadow[usize::from(big)];
                l.flat
                    .push(Quad::new(shade, x, y).flags(flag::SOLID).tint(Tint::Shadow));
                let mut q = Quad::new(sprite, x, y).team(team).flip(f.left && f.dir == Dir::East);
                if s.flash > 0.0 && !comfort::reduced_flashing() {
                    q.flags |= flag::FLASH;
                }
                l.sorted.push_at(f.pos.y, q);
                super::life::light_up(c, l, u, q, f.pos.y, i);
                // The same again, faintly, over everything: the chosen are never lost behind a house.
                if chosen || hovered {
                    l.over.push(q.alpha(0.4));
                }
            }

            super::life::torch(c, l, u, s.figures[0].pos, s.pos);
            let (x, y) = (s.pos.x.round(), s.pos.y.round());
            let head = y - if big { 25.0 } else { 21.0 };
            let f = u.hp / u.max_hp.max(1.0);
            if f < 0.995 || chosen || hovered || c.show_health {
                bar(c.art, &mut l.over, x - 8.0, head, 16.0, f, health_tint(f));
            }
            if comfort::marks() && u.owner != c.m.my_civ {
                side_mark(c, &mut l.over, u.owner, x, head - 4.0);
            }
            if u.rank > 0 && (chosen || hovered || c.cam.level() > 2) {
                let pips = c.art.fx.rank[(u.rank.min(3) - 1) as usize];
                l.over.push(Quad::new(pips, x, head - 3.0).flags(flag::UNLIT));
            }
            if super::road::led(c, *id) {
                let up = if u.rank > 0 { 8.0 } else { 2.0 };
                l.over
                    .push(Quad::new(c.art.fx.captain, x, head - up).flags(flag::UNLIT));
            }
            if n > 1 && u.kind.is_military() || u.kind == UnitKind::Settler {
                // The standard rides just behind the squad.
                let at = s.figures[0].pos + Vector2::new(-3.0, -3.0);
                let flag = c.art.fx.flag.at(c.t + hashf(id.0 as i32, 0, 75));
                l.sorted
                    .push_at(at.y, Quad::new(flag, c.cam.snap(at.x), c.cam.snap(at.y)).team(team));
            }
        }
    }

    /// The topmost squad with a figure under `p` (art pixels).
    pub fn pick(&self, p: Vector2) -> Option<UnitId> {
        self.map
            .iter()
            .filter_map(|(id, s)| {
                if s.kind.is_ship() {
                    let area = ships::hold(s.kind, s.heading().0);
                    return area.contains_point(p - s.pos).then_some((*id, s.pos.y));
                }
                s.figures
                    .iter()
                    .take(s.shown)
                    .filter(|f| (p.x - f.pos.x).abs() < 7.0 && (-3.0..15.0).contains(&(f.pos.y - p.y)))
                    .map(|f| f.pos.y)
                    .reduce(f32::max)
                    .map(|y| (*id, y))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id)
    }
}

/// A shape over the heads of other people's squads: a cross for foes, a plus for allies, a bar for everybody else.
pub fn side_mark(c: &Ctx, b: &mut Batch, owner: Option<CivId>, x: f32, y: f32) {
    let relation = owner.and_then(|o| c.m.civ(o)).map(|r| r.relation);
    let (rows, tint): ([&str; 5], Tint) = match relation {
        None | Some(Relation::War) => (["#...#", ".#.#.", "..#..", ".#.#.", "#...#"], Tint::Foe),
        Some(Relation::Allied) => (["..#..", "..#..", "#####", "..#..", "..#.."], Tint::Friend),
        _ => ([".....", ".....", "#####", ".....", "....."], Tint::White),
    };
    let (x, y) = (x.round() - 2.0, y.round() - 5.0);
    for (grow, tint) in [(1.0, Tint::Ink), (0.0, tint)] {
        for (j, row) in rows.iter().enumerate() {
            for (i, _) in row.bytes().enumerate().filter(|p| p.1 == b'#') {
                let q = Quad::rect(
                    c.art.shapes.px,
                    x + i as f32 - grow,
                    y + j as f32 - grow,
                    1.0 + 2.0 * grow,
                    1.0 + 2.0 * grow,
                    tint,
                );
                b.push(q.flags(flag::UNLIT));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mirror::Mirror;

    fn unit(kind: UnitKind, x: f32, hp: f32) -> UnitView {
        UnitView {
            id: UnitId(1),
            kind,
            owner: None,
            pos: Pos::new(x, 5.0),
            hp,
            max_hp: 1.0,
            activity: UnitActivity::Idle,
            target: None,
            stance: Stance::Defensive,
            rank: 0,
            cargo: vec![],
        }
    }

    /// Whether the squad can be picked anywhere around tile `x`.
    fn found(s: &Squads, x: f32) -> bool {
        (-20..=20).any(|dx| (-20..=20).any(|dy| s.pick(Vector2::new(x * T + dx as f32, 5.0 * T + dy as f32)).is_some()))
    }

    #[test]
    fn squads_are_picked_only_where_they_are_drawn() {
        let military = UnitKind::ALL.iter().find(|k| k.def().figures > 3).unwrap();
        for kind in [UnitKind::Scout, *military] {
            let (mut m, mut s) = (Mirror::default(), Squads::default());
            m.apply_units(vec![unit(kind, 5.0, 1.0)], vec![], Instant::now());
            s.update(&m, 0.016);
            assert!(found(&s, 5.0));
            // Losses leave nobody behind, and those who recover appear with the others.
            for (x, hp) in [(40.0, 0.1), (42.0, 1.0)] {
                m.apply_units(vec![unit(kind, x, hp)], vec![], Instant::now());
                m.units.values_mut().for_each(|t| t.prev = t.view.pos);
                s.update(&m, 0.016);
                let squad = &s.map[&UnitId(1)];
                let newest = squad.figures[squad.shown - 1].pos;
                assert!(squad.shown == 1 || (newest - squad.pos).length() < T);
                (0..60).for_each(|_| s.update(&m, 0.016));
                assert!(found(&s, x));
                assert!(!found(&s, 5.0));
            }
            assert_eq!(s.map[&UnitId(1)].shown, kind.def().figures as usize);
        }
    }
}
