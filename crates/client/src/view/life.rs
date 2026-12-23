//! What the life of a realm looks like from above: signs on town halls, finer halls, garlands at festivals, the laurels
//! of an era, and the torches troops carry at night.

use super::{
    art::Sprite,
    batch::{Quad, flag},
    comfort,
    scene::{Ctx, Layers, T},
    util::hashf,
};
use crate::mirror::Mirror;
use godot::builtin::{Rect2, Vector2};
use hm_content::*;
use hm_protocol::*;

/// Any of them may be missing; then nothing is drawn.
#[derive(Clone, Default)]
pub struct LifeArt {
    /// By focus; one frame for each rank from 0.
    sign: Vec<Option<Sprite>>,
    /// By faith: the standard of a town that keeps it.
    faith: Vec<Option<Sprite>>,
    /// Worn over the plain hall from level 2.
    hall: Vec<Option<Sprite>>,
    /// By season, for houses and halls.
    garland: Vec<[Option<Sprite>; 2]>,
    laurel: Option<Sprite>,
    torch: Option<Sprite>,
    glow: Option<Sprite>,
}

impl LifeArt {
    pub fn load(get: &dyn Fn(&str) -> Option<Sprite>) -> Self {
        Self {
            sign: (Focus::ALL.iter())
                .map(|f| get(&format!("fx/sign/{}", f.id())))
                .collect(),
            faith: (Faith::ALL.iter())
                .map(|f| get(&format!("fx/faith/{}", f.id())))
                .collect(),
            hall: (2..=HALLS.len()).map(|n| get(&format!("fx/hall/{n}"))).collect(),
            garland: (Season::ALL.iter())
                .map(|s| ["house", "hall"].map(|w| get(&format!("fx/garland/{}/{w}", s.id()))))
                .collect(),
            laurel: get("fx/laurel"),
            torch: get("fx/torch"),
            glow: get("fx/glow"),
        }
    }
}

/// Everything that hangs on or stands beside a finished building.
pub fn adorn(c: &Ctx, l: &mut Layers, b: &BuildingView, at: Vector2, team: u8, depth: f32, body: f32) {
    let town = b.kind == BuildingKind::TownCenter;
    if !town && b.kind != BuildingKind::House {
        return;
    }
    let art = &c.art.fx.life;
    let size = b.kind.def().size as f32 * T;
    let (mid, foot) = (at.x + size / 2.0, at.y + size);
    // Lanterns and gilding keep some of their light after dark.
    let lit = 0.55 * c.sky.lamps;
    let mut put = |s: Sprite, x: f32, y: f32, glows: bool| {
        let q = Quad::new(s, x, y).team(team).alpha(body);
        l.sorted.push_at(depth + 0.2, q);
        if glows && lit > 0.05 {
            l.sorted.push_at(depth + 0.3, q.flags(flag::UNLIT).alpha(lit * body));
        }
    };
    if town && let Some(Some(s)) = usize::from(b.tier).checked_sub(2).and_then(|i| art.hall.get(i)) {
        put(*s, at.x, at.y, true);
    }
    let owner = c.m.civ(b.owner);
    if let Some(season) = owner.and_then(|o| o.feast)
        && let Some(Some(s)) = art.garland.get(season.index()).map(|g| g[usize::from(town)])
    {
        // Under the eaves of a hall, over the doors of a street.
        put(s, mid, foot - if town { 45.0 } else { 17.0 }, true);
    }
    let home = owner.and_then(|o| o.capital);
    let capital = home.is_some_and(|p| p.x.abs_diff(b.at.x + 1) <= 1 && p.y.abs_diff(b.at.y + 1) <= 1);
    if town
        && capital
        && owner.is_some_and(|o| o.laurels > 0)
        && let Some(s) = art.laurel
    {
        put(s, mid, foot - 52.0, true);
    }
    if town
        && let Some((focus, rank)) = b.focus
        && let Some(Some(s)) = art.sign.get(focus.index())
    {
        put(s.frame(usize::from(rank)), at.x + size + 3.0, foot + 1.0, true);
    }
    if town && let Some(Some(s)) = b.faith.and_then(|f| art.faith.get(f.index())) {
        put(s.at(c.t), at.x - 4.0, foot + 1.0, true);
    }
}

fn carries(u: &UnitView) -> bool {
    u.kind.is_military() || matches!(u.kind, UnitKind::Scout | UnitKind::Settler | UnitKind::Caravan)
}

/// Those near a torch stand out from the dark: the same figure again, faintly, in its own colours.
pub fn light_up(c: &Ctx, l: &mut Layers, u: &UnitView, figure: Quad, depth: f32, i: usize) {
    let dark = c.sky.lamps;
    if dark < 0.05 || !carries(u) {
        return;
    }
    let near = if i == 0 { 0.78 } else { 0.66 };
    l.sorted
        .push_at(depth + 0.01, figure.flags(flag::UNLIT).alpha(near * dark));
}

/// The torch of a squad and the light it throws.
pub fn torch(c: &Ctx, l: &mut Layers, u: &UnitView, bearer: Vector2, middle: Vector2) {
    let dark = c.sky.lamps;
    let art = &c.art.fx.life;
    let (Some(torch), Some(glow)) = (art.torch, art.glow) else {
        return;
    };
    if dark < 0.05 || !carries(u) {
        return;
    }
    let seed = hashf(u.id.0 as i32, 3, 81);
    // The flame gutters a little, each to its own rhythm.
    let flicker = if comfort::reduced_flashing() {
        0.95
    } else {
        0.9 + 0.1 * (c.t * 7.0 + seed * 40.0).sin()
    };
    let pool = Quad::new(glow, middle.x.round(), middle.y.round() - 2.0);
    l.flat.push(pool.flags(flag::UNLIT).alpha(dark * flicker));
    // People take a while to find the matches.
    if dark > 0.1 + 0.4 * seed {
        let at = Vector2::new(c.cam.snap(bearer.x + 6.0), c.cam.snap(bearer.y - 5.0));
        let q = Quad::new(torch.at(c.t * comfort::flame_beat() + seed * 3.0), at.x, at.y);
        l.sorted.push_at(bearer.y + 0.6, q.flags(flag::UNLIT));
    }
}

/// Notices when torches are lit, once each evening.
#[derive(Default)]
pub struct Torches {
    dark: bool,
}

impl Torches {
    /// Where the first torch in view was just lit, if this is the moment.
    pub fn lit(&mut self, m: &Mirror, lamps: f32, view: Rect2) -> Option<Vector2> {
        let was = self.dark;
        self.dark = lamps > if was { 0.05 } else { 0.3 };
        if was || !self.dark {
            return None;
        }
        (m.units.values())
            .filter(|t| t.view.owner == m.my_civ && carries(&t.view))
            .map(|t| Vector2::new(t.view.pos.x, t.view.pos.y) * T)
            .find(|p| view.contains_point(*p))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn torches_are_lit_once_an_evening() {
        let mut t = Torches::default();
        let m = Mirror::default();
        assert!(t.lit(&m, 0.0, Rect2::default()).is_none() && !t.dark);
        assert!(t.lit(&m, 0.5, Rect2::default()).is_none() && t.dark);
        // Dusk wavers without a second evening.
        t.lit(&m, 0.2, Rect2::default());
        assert!(t.dark);
        t.lit(&m, 0.0, Rect2::default());
        assert!(!t.dark);
    }
}
