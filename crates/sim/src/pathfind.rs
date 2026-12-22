//! Grid path finding for units: 8-directional A* followed by line-of-sight smoothing.

use hm_protocol::{Pos, TilePos};
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::BinaryHeap;

/// Expected cost of the cheapest ground. Slightly above the road cost (1 / 1.7): paths may miss a marginally better
/// detour over roads, but the search visits far fewer tiles.
const CHEAPEST: f32 = 0.75;
/// How far to look for open ground when an end of the path lies in a blocked tile.
const ESCAPE: i32 = 8;
const NONE: u32 = u32::MAX;

#[derive(Default)]
struct Buffers {
    /// Search number that last touched each tile, so nothing needs clearing between searches.
    stamp: Vec<u32>,
    closed: Vec<bool>,
    g: Vec<f32>,
    prev: Vec<u32>,
    heap: BinaryHeap<Node>,
    search: u32,
}

#[derive(PartialEq)]
struct Node {
    f: f32,
    g: f32,
    i: u32,
}
impl Eq for Node {}
impl Ord for Node {
    fn cmp(&self, o: &Self) -> Ordering {
        // Lowest f first; among equals the one furthest along; then by index to stay deterministic.
        o.f.total_cmp(&self.f)
            .then(self.g.total_cmp(&o.g))
            .then(o.i.cmp(&self.i))
    }
}
impl PartialOrd for Node {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

thread_local! {
    static BUFFERS: RefCell<Buffers> = RefCell::default();
}

/// Finds a walkable route. `cost` is the movement cost multiplier of a tile (1 is open ground), or `None` if blocked.
///
/// Returns the waypoints after `from`. The last one is `to` if its tile was reached, otherwise the centre of the
/// closest tile that could be: also when the goal is blocked or more than `max_nodes` tiles would have to be visited.
/// `None` means there is nowhere to go. A unit that starts inside a blocked tile is first led to open ground.
pub fn find_path(
    w: u16,
    h: u16,
    cost: &dyn Fn(TilePos) -> Option<f32>,
    from: Pos,
    to: Pos,
    max_nodes: usize,
) -> Option<Vec<Pos>> {
    if w == 0 || h == 0 {
        return None;
    }
    let grid = Grid {
        w: w as i32,
        h: h as i32,
        cost,
    };
    let (from_tile, to_tile) = (grid.clamp(from), grid.clamp(to));
    let mut start = from_tile;
    let mut out = Vec::new();
    if grid.cost(start).is_none() {
        start = grid.nearest_open(start, to_tile)?;
        out.push(center(start));
    }
    // Aim beside a blocked goal, on the side facing the start.
    let goal = match grid.cost(to_tile) {
        Some(_) => to_tile,
        None => grid.nearest_open(to_tile, start).unwrap_or(to_tile),
    };
    if start != goal {
        let tiles = BUFFERS.with_borrow_mut(|b| search(&grid, b, start, goal, max_nodes));
        if tiles.len() > 1 {
            let begin = if out.is_empty() { from } else { center(start) };
            smooth(&grid, &tiles, begin, &mut out);
        }
    }
    let reached = out.last().map_or(from_tile, |p| grid.clamp(*p));
    if reached == to_tile && grid.cost(to_tile).is_some() {
        // End exactly where asked rather than at the tile centre.
        let inside = |v: f32, size: u16| {
            if v.is_nan() {
                0.5
            } else {
                v.clamp(0.0, size as f32 - 0.01)
            }
        };
        let end = Pos::new(inside(to.x, w), inside(to.y, h));
        if reached == from_tile && out.len() <= 1 {
            out.clear();
        } else {
            out.pop();
        }
        out.push(end);
    }
    (!out.is_empty()).then_some(out)
}

fn center((x, y): (i32, i32)) -> Pos {
    Pos::new(x as f32 + 0.5, y as f32 + 0.5)
}

struct Grid<'a> {
    w: i32,
    h: i32,
    cost: &'a dyn Fn(TilePos) -> Option<f32>,
}

impl Grid<'_> {
    fn cost(&self, (x, y): (i32, i32)) -> Option<f32> {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return None;
        }
        (self.cost)(TilePos::new(x as u16, y as u16)).map(|c| c.max(0.05))
    }
    fn clamp(&self, p: Pos) -> (i32, i32) {
        // `as` saturates and maps NaN to 0.
        (
            (p.x.floor() as i32).clamp(0, self.w - 1),
            (p.y.floor() as i32).clamp(0, self.h - 1),
        )
    }
    /// The open tile closest to `at`, preferring the one nearest `towards`.
    fn nearest_open(&self, at: (i32, i32), towards: (i32, i32)) -> Option<(i32, i32)> {
        let d2 = |a: (i32, i32), b: (i32, i32)| (a.0 - b.0).pow(2) + (a.1 - b.1).pow(2);
        let mut best: Option<((i32, i32), (i32, i32))> = None;
        for r in 1..=ESCAPE {
            // Anything on this ring or beyond is at least `r` away.
            if best.is_some_and(|(k, _)| k.0 < r * r) {
                break;
            }
            for dy in -r..=r {
                let step = if dy.abs() == r { 1 } else { 2 * r };
                for dx in (-r..=r).step_by(step as usize) {
                    let t = (at.0 + dx, at.1 + dy);
                    let k = (dx * dx + dy * dy, d2(t, towards));
                    if best.is_none_or(|(b, _)| k < b) && self.cost(t).is_some() {
                        best = Some((k, t));
                    }
                }
            }
        }
        best.map(|(_, t)| t)
    }
}

fn octile(a: (i32, i32), b: (i32, i32)) -> f32 {
    let (dx, dy) = ((a.0 - b.0).abs() as f32, (a.1 - b.1).abs() as f32);
    dx.max(dy) + 0.4142 * dx.min(dy)
}

/// Tiles from `start` to `goal`, or to the visited tile closest to it.
fn search(grid: &Grid, b: &mut Buffers, start: (i32, i32), goal: (i32, i32), max_nodes: usize) -> Vec<(i32, i32)> {
    let n = (grid.w * grid.h) as usize;
    if b.stamp.len() < n || b.search == u32::MAX {
        *b = Buffers {
            stamp: vec![0; n],
            closed: vec![false; n],
            g: vec![0.0; n],
            prev: vec![NONE; n],
            ..Default::default()
        };
    }
    b.search += 1;
    b.heap.clear();
    let id = |t: (i32, i32)| (t.1 * grid.w + t.0) as usize;
    let tile = |i: u32| (i as i32 % grid.w, i as i32 / grid.w);

    let s = id(start);
    b.stamp[s] = b.search;
    b.closed[s] = false;
    b.g[s] = 0.0;
    b.prev[s] = NONE;
    b.heap.push(Node {
        f: 0.0,
        g: 0.0,
        i: s as u32,
    });
    let mut closest = (octile(start, goal), 0.0, s as u32);
    let mut visited = 0;
    while let Some(Node { g, i, .. }) = b.heap.pop() {
        let at = tile(i);
        if b.closed[i as usize] {
            continue;
        }
        b.closed[i as usize] = true;
        let left = octile(at, goal);
        if (left, g) < (closest.0, closest.1) {
            closest = (left, g, i);
        }
        visited += 1;
        if at == goal || visited >= max_nodes {
            break;
        }
        let here = grid.cost(at).unwrap_or(1.0);
        let side = [(1, 0), (0, 1), (-1, 0), (0, -1)].map(|(dx, dy)| grid.cost((at.0 + dx, at.1 + dy)));
        for k in 0..8usize {
            // Even: straight. Odd: diagonal between sides k/2 and k/2+1, allowed only if both are open.
            let (dx, dy) = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)][k];
            let to = (at.0 + dx, at.1 + dy);
            let (len, c) = if k % 2 == 0 {
                (1.0, side[k / 2])
            } else if side[k / 2].is_some() && side[(k / 2 + 1) % 4].is_some() {
                (std::f32::consts::SQRT_2, grid.cost(to))
            } else {
                continue;
            };
            let Some(c) = c else { continue };
            let j = id(to);
            let g = g + len * (here + c) * 0.5;
            let fresh = b.stamp[j] != b.search;
            if fresh || (!b.closed[j] && g < b.g[j]) {
                b.stamp[j] = b.search;
                b.closed[j] = false;
                b.g[j] = g;
                b.prev[j] = i;
                b.heap.push(Node {
                    f: g + octile(to, goal) * CHEAPEST,
                    g,
                    i: j as u32,
                });
            }
        }
    }
    let mut path = Vec::new();
    let mut i = closest.2;
    while i != NONE {
        path.push(tile(i));
        i = b.prev[i as usize];
    }
    path.reverse();
    path
}

/// Replaces runs of tiles with straight lines wherever that is not costlier.
fn smooth(grid: &Grid, tiles: &[(i32, i32)], begin: Pos, out: &mut Vec<Pos>) {
    // Cost along the tile path up to each tile.
    let mut along = vec![0.0f32; tiles.len()];
    for k in 1..tiles.len() {
        let (a, b) = (center(tiles[k - 1]), center(tiles[k]));
        let c = grid.cost(tiles[k - 1]).unwrap_or(1.0) + grid.cost(tiles[k]).unwrap_or(1.0);
        along[k] = along[k - 1] + a.dist(b) * c * 0.5;
    }
    let (mut at, mut k) = (begin, 0);
    while k + 1 < tiles.len() {
        let mut next = k + 1;
        // Growing probe: long straight stretches are common and cheap to confirm.
        for j in k + 2..tiles.len() {
            match line_cost(grid, at, center(tiles[j])) {
                Some(c) if c <= (along[j] - along[k]) * 1.02 + 0.3 => next = j,
                Some(_) => {}
                None => break,
            }
        }
        at = center(tiles[next]);
        out.push(at);
        k = next;
    }
}

/// Cost of walking straight from `a` to `b`, or `None` if anything is in the way. Touching a corner counts.
fn line_cost(grid: &Grid, a: Pos, b: Pos) -> Option<f32> {
    let len = a.dist(b);
    let (mut x, mut y) = (a.x.floor() as i32, a.y.floor() as i32);
    let (ex, ey) = (b.x.floor() as i32, b.y.floor() as i32);
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let (sx, sy) = (if dx > 0.0 { 1 } else { -1 }, if dy > 0.0 { 1 } else { -1 });
    // Line parameter (0..1) at the next vertical and horizontal grid line, and between two of them.
    let next = |p: f32, cell: i32, d: f32| {
        let edge = if d > 0.0 { cell as f32 + 1.0 } else { cell as f32 };
        if d == 0.0 { f32::INFINITY } else { (edge - p) / d }
    };
    let (mut tx, mut ty) = (next(a.x, x, dx), next(a.y, y, dy));
    let (stepx, stepy) = (1.0 / dx.abs(), 1.0 / dy.abs());
    let (mut t, mut total) = (0.0, 0.0);
    let mut c = grid.cost((x, y))?;
    let steps = (ex - x).abs() + (ey - y).abs();
    let mut done = 0;
    while done < steps {
        let (now, corner) = (tx.min(ty), (tx - ty).abs() < 1e-4);
        total += (now - t).max(0.0) * c;
        t = now;
        if corner {
            // Exactly through a corner: both neighbours must be open, as for a diagonal step.
            grid.cost((x + sx, y))?;
            grid.cost((x, y + sy))?;
        }
        if corner || tx < ty {
            x += sx;
            tx += stepx;
            done += 1;
        }
        if corner || now == ty {
            y += sy;
            ty += stepy;
            done += 1;
        }
        c = grid.cost((x, y))?;
    }
    Some((total + (1.0 - t).max(0.0) * c) * len)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct World(Vec<Vec<char>>);
    impl World {
        fn new(rows: &[&str]) -> Self {
            Self(rows.iter().map(|r| r.chars().collect()).collect())
        }
        fn cost(&self, p: TilePos) -> Option<f32> {
            match self.0[p.y as usize][p.x as usize] {
                '#' => None,
                '~' => Some(5.0),
                '=' => Some(0.59),
                _ => Some(1.0),
            }
        }
        fn path(&self, from: (f32, f32), to: (f32, f32)) -> Option<Vec<Pos>> {
            let (w, h) = (self.0[0].len() as u16, self.0.len() as u16);
            find_path(
                w,
                h,
                &|p| self.cost(p),
                Pos::new(from.0, from.1),
                Pos::new(to.0, to.1),
                10_000,
            )
        }
        /// Walks the path in small steps and checks that it never enters a blocked tile.
        fn assert_clear(&self, from: (f32, f32), path: &[Pos]) {
            let mut at = Pos::new(from.0, from.1);
            for p in path {
                for k in 0..=200 {
                    let t = k as f32 / 200.0;
                    let q = Pos::new(at.x + (p.x - at.x) * t, at.y + (p.y - at.y) * t);
                    assert!(self.cost(q.tile()).is_some(), "blocked at {q:?} on the way to {p:?}");
                }
                at = *p;
            }
        }
    }

    #[test]
    fn straight_line_in_the_open() {
        let w = World::new(&["..........", "..........", "..........", ".........."]);
        let p = w.path((0.5, 0.5), (8.7, 2.2)).unwrap();
        assert_eq!(p, vec![Pos::new(8.7, 2.2)]);
        assert_eq!(w.path((1.2, 1.2), (1.8, 1.4)).unwrap(), vec![Pos::new(1.8, 1.4)]);
    }

    #[test]
    fn goes_around_walls_without_cutting_corners() {
        let w = World::new(&["....#.....", "....#.....", "....#.....", "....#.....", ".........."]);
        let p = w.path((1.5, 0.5), (8.5, 0.5)).unwrap();
        w.assert_clear((1.5, 0.5), &p);
        assert_eq!(*p.last().unwrap(), Pos::new(8.5, 0.5));
        let w = World::new(&[".#", "#."]);
        assert_eq!(w.path((0.5, 0.5), (1.5, 1.5)), None);
    }

    #[test]
    fn avoids_costly_ground_and_likes_roads() {
        let w = World::new(&["..........", "...~~~~...", "...~~~~...", "...~~~~...", ".........."]);
        let p = w.path((1.5, 2.5), (8.5, 2.5)).unwrap();
        assert!(p.len() > 1, "walked straight through the swamp");
        let w = World::new(&["....................", "====================", "...................."]);
        let p = w.path((0.5, 0.5), (19.5, 0.5)).unwrap();
        assert!(p.iter().any(|p| p.y > 1.0), "ignored the road: {p:?}");
    }

    #[test]
    fn blocked_goal_stops_beside_it() {
        let w = World::new(&["..........", ".....###..", ".....###..", ".....###..", ".........."]);
        let p = w.path((0.5, 2.5), (6.5, 2.5)).unwrap();
        let end = p.last().unwrap();
        assert_eq!((end.x, end.y), (4.5, 2.5));
        w.assert_clear((0.5, 2.5), &p);
    }

    #[test]
    fn unreachable_goal_gets_as_close_as_possible() {
        let w = World::new(&["....#.....", "....#.....", "....#....."]);
        let p = w.path((0.5, 1.5), (9.5, 1.5)).unwrap();
        assert_eq!(p.last().unwrap().tile(), TilePos::new(3, 1));
        assert_eq!(w.path((3.5, 1.5), (9.5, 1.5)), None);
    }

    #[test]
    fn node_limit_still_makes_progress() {
        let p = find_path(
            200,
            200,
            &|_| Some(1.0),
            Pos::new(5.5, 5.5),
            Pos::new(190.0, 190.0),
            100,
        )
        .unwrap();
        assert!(p.last().unwrap().x > 10.0);
    }

    #[test]
    fn escapes_from_a_blocked_start() {
        let w = World::new(&["..........", ".###......", ".###......", ".###......", ".........."]);
        let p = w.path((2.5, 2.5), (8.5, 2.5)).unwrap();
        assert_eq!(p[0], Pos::new(4.5, 2.5));
        assert_eq!(*p.last().unwrap(), Pos::new(8.5, 2.5));
        let solid = find_path(30, 30, &|_| None, Pos::new(15.0, 15.0), Pos::new(1.0, 1.0), 100);
        assert_eq!(solid, None);
    }

    #[test]
    fn odd_input_is_harmless() {
        let open = |_: TilePos| Some(1.0);
        let far = Pos::new(f32::NAN, 1e9);
        let p = find_path(20, 20, &open, Pos::new(-5.0, 3.0), far, 1000).unwrap();
        assert!(p.iter().all(|p| p.x >= 0.0 && p.x < 20.0 && p.y < 20.0));
        // A smaller grid after a larger one reuses the buffers.
        assert!(find_path(5, 5, &open, Pos::new(0.5, 0.5), Pos::new(4.5, 4.5), 1000).is_some());
    }

    #[test]
    fn random_mazes_are_walked_cleanly() {
        let mut r = 12345u32;
        let mut rnd = |n: u32| {
            r = r.wrapping_mul(1664525).wrapping_add(1013904223);
            (r >> 16) % n
        };
        for _ in 0..200 {
            let mut w = World(vec![vec!['.'; 24]; 24]);
            for _ in 0..150 {
                w.0[rnd(24) as usize][rnd(24) as usize] = ['#', '#', '~', '='][rnd(4) as usize];
            }
            let mut spot = || loop {
                let (x, y) = (rnd(24), rnd(24));
                if w.0[y as usize][x as usize] != '#' {
                    return (x as f32 + 0.5, y as f32 + 0.5);
                }
            };
            let (a, b) = (spot(), spot());
            if let Some(p) = w.path(a, b) {
                w.assert_clear(a, &p);
            }
        }
    }
}
