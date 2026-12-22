use crate::*;

/// Border radius of a new town, taken from its table entry.
fn base_reach() -> f32 {
    BuildingKind::TownCenter.def().radius
}

impl Sim {
    /// Once a second: border growth, and road links if anything changed.
    pub(crate) fn territory_step(&mut self) {
        for b in self.buildings.iter_mut().filter(|b| b.is_town() && b.done) {
            // Culture pushes borders outwards with diminishing returns.
            let reach = ((base_reach() + (b.culture / 45.0).sqrt().min(11.0)) * 2.0).floor() / 2.0;
            if reach != b.reach {
                b.reach = reach;
                self.land_dirty = true;
            }
        }
        // Rival towns keep pressing on each other as their culture grows.
        if self.land_dirty || self.tick.is_multiple_of(300) {
            self.refresh_borders();
        }
        if self.roads_dirty {
            self.refresh_roads();
        }
    }

    /// Every tile goes to the town with the strongest pull on it, with some loyalty to its current owner.
    pub(crate) fn refresh_borders(&mut self) {
        self.land_dirty = false;
        let n = self.land.tiles.len();
        let mut pull = vec![0.0f32; n];
        let mut owner: Vec<Option<CivId>> = vec![None; n];
        for b in self.buildings.iter().filter(|b| b.is_town() && b.done) {
            let reach = b.reach.max(base_reach());
            let power = 1.0 + b.culture.max(0.0).sqrt() / 25.0;
            for p in self.land.disc(b.center(), reach) {
                let i = self.land.idx(p);
                let mut v = power * (1.05 - p.center().dist(b.center()) / reach);
                if self.land.tiles[i].owner == Some(b.owner) {
                    v *= 1.2;
                }
                if v > pull[i] {
                    pull[i] = v;
                    owner[i] = Some(b.owner);
                }
            }
        }
        // Buildings hold the ground they stand on.
        for b in self.buildings.iter() {
            for p in self.land.square(b.at, b.size()) {
                owner[self.land.idx(p)] = Some(b.owner);
            }
        }
        let mut land = vec![0u32; self.civs.len()];
        let mut changed = false;
        for (t, o) in self.land.tiles.iter_mut().zip(&owner) {
            changed |= t.owner != *o;
            t.owner = *o;
            if let Some(o) = o {
                land[usize::from(o.0)] += 1;
            }
        }
        for (c, n) in self.civs.iter_mut().zip(land) {
            c.land = n;
        }
        if !changed {
            return;
        }
        self.land.rev += 1;
        // Where two realms touch, neighbours start to grumble.
        for p in self.pacts.values_mut() {
            p.friction = 0;
        }
        let w = usize::from(self.land.w);
        for i in 0..n {
            for j in [i + 1, i + w] {
                if j >= n || j == i + 1 && j % w == 0 {
                    continue;
                }
                if let (Some(a), Some(b)) = (owner[i], owner[j])
                    && a != b
                {
                    self.pact_mut(a, b).friction += 1;
                }
            }
        }
    }
}
