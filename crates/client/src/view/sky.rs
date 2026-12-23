//! Time of day, season and weather, eased and turned into shader parameters.

use super::{
    comfort,
    util::{hashf, lerp, ramp},
};
use godot::builtin::Vector3;
use hm_content::*;
use hm_protocol::WorldInfo;

/// Weather strengths, 0..1 each.
#[derive(Clone, Copy, Default)]
struct Mood {
    clouds: f32,
    gloom: f32,
    rain: f32,
    snowfall: f32,
    mist: f32,
    wind: f32,
}

impl Mood {
    fn of(w: Weather) -> Self {
        let base = Mood {
            clouds: 0.55,
            wind: 0.8,
            ..Default::default()
        };
        match w {
            Weather::Clear => base,
            Weather::Cloudy => Mood {
                clouds: 1.0,
                gloom: 0.45,
                wind: 1.1,
                ..base
            },
            Weather::Rain => Mood {
                clouds: 0.5,
                gloom: 0.75,
                rain: 0.6,
                mist: 0.12,
                wind: 1.3,
                ..base
            },
            Weather::Storm => Mood {
                clouds: 0.4,
                gloom: 1.0,
                rain: 1.0,
                mist: 0.18,
                wind: 2.2,
                ..base
            },
            Weather::Snow => Mood {
                clouds: 0.4,
                gloom: 0.45,
                snowfall: 1.0,
                mist: 0.12,
                wind: 0.8,
                ..base
            },
            Weather::Fog => Mood {
                clouds: 0.2,
                gloom: 0.35,
                mist: 0.6,
                wind: 0.3,
                ..base
            },
        }
    }
    fn ease(&mut self, to: Mood, k: f32) {
        for (a, b) in [
            (&mut self.clouds, to.clouds),
            (&mut self.gloom, to.gloom),
            (&mut self.rain, to.rain),
            (&mut self.snowfall, to.snowfall),
            (&mut self.mist, to.mist),
            (&mut self.wind, to.wind),
        ] {
            *a = lerp(*a, b, k);
        }
    }
}

pub struct Sky {
    pub season: Season,
    pub last_season: Season,
    /// How far the land has turned from the last season's look to this one's.
    pub turn: f32,
    /// Snow lying on the ground.
    pub snow: f32,
    pub time_of_day: f32,
    /// 0 by day, 1 deep in the night.
    pub night: f32,
    /// How brightly windows and lamps burn.
    pub lamps: f32,
    pub ambient: Vector3,
    pub saturation: f32,
    pub cloud_cover: f32,
    pub cloud_shift: f32,
    pub mist: f32,
    pub rain: f32,
    pub snowfall: f32,
    pub wind: f32,
    /// How much a bolt lights up the land now. Always 0 with reduced flashing: thunder is heard all the same.
    pub flash: f32,
    /// Lightning has just struck.
    pub bolt: bool,
    /// Animation clock in seconds; stands still while the world is paused.
    pub clock: f32,
    mood: Mood,
    next_bolt: f32,
    started: bool,
}

impl Default for Sky {
    fn default() -> Self {
        Self {
            season: Season::Spring,
            last_season: Season::Spring,
            turn: 1.0,
            snow: 0.0,
            time_of_day: 0.3,
            night: 0.0,
            lamps: 0.0,
            ambient: Vector3::ONE,
            saturation: 1.0,
            cloud_cover: 0.0,
            cloud_shift: 0.0,
            mist: 0.0,
            rain: 0.0,
            snowfall: 0.0,
            wind: 1.0,
            flash: 0.0,
            bolt: false,
            clock: 0.0,
            mood: Mood::default(),
            next_bolt: 4.0,
            started: false,
        }
    }
}

/// `(time of day, light)`. Nights are blue but bright enough to play in.
const LIGHT: [(f32, [f32; 3]); 11] = [
    (0.00, [0.33, 0.38, 0.68]),
    (0.17, [0.34, 0.39, 0.69]),
    (0.23, [0.66, 0.58, 0.76]),
    (0.27, [0.98, 0.82, 0.74]),
    (0.34, [1.00, 0.97, 0.92]),
    (0.50, [1.02, 1.01, 0.98]),
    (0.66, [1.02, 0.98, 0.90]),
    (0.73, [1.04, 0.82, 0.62]),
    (0.78, [0.82, 0.60, 0.68]),
    (0.84, [0.44, 0.44, 0.73]),
    (1.00, [0.33, 0.38, 0.68]),
];

fn daylight(t: f32) -> [f32; 3] {
    let i = LIGHT.iter().rposition(|k| k.0 <= t).unwrap_or(0).min(LIGHT.len() - 2);
    let (a, b) = (LIGHT[i], LIGHT[i + 1]);
    let f = ((t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
    std::array::from_fn(|c| lerp(a.1[c], b.1[c], f))
}

impl Sky {
    pub fn update(&mut self, w: &WorldInfo, dt: f32, weather_on: bool) {
        let speed = w.pace();
        if speed > 0.0 {
            self.clock += dt * (0.7 + 0.3 * speed);
        }
        // Run the day locally and lean towards the server, so light never steps.
        let day = TICKS_PER_DAY as f32 / TICKS_PER_SECOND as f32;
        self.time_of_day = (self.time_of_day + dt * speed / day).fract();
        let mut off = w.time_of_day - self.time_of_day;
        off -= off.round();
        self.time_of_day = if !self.started || off.abs() > 0.1 {
            w.time_of_day
        } else {
            (self.time_of_day + off * dt + 1.0).fract()
        };

        let mood = if weather_on {
            Mood::of(w.weather)
        } else {
            Mood::of(Weather::Clear)
        };
        self.mood
            .ease(mood, if self.started { 1.0 - (-dt * 0.8).exp() } else { 1.0 });
        self.started = true;

        self.season = w.season;
        self.last_season = Season::ALL[(w.season.index() + 3) % 4];
        let into = (w.tick % TICKS_PER_SEASON) as f32 / TICKS_PER_SEASON as f32;
        let first = w.tick < TICKS_PER_SEASON;
        let aligned = (w.tick / TICKS_PER_SEASON) % 4 == w.season.index() as u64;
        self.turn = if first || !aligned { 1.0 } else { ramp(0.0, 0.12, into) };
        self.snow = match w.season {
            Season::Winter => self.turn,
            Season::Spring => 1.0 - self.turn,
            _ => 0.0,
        };

        let m = self.mood;
        let t = self.time_of_day;
        self.night = 1.0 - ramp(0.2, 0.3, t) * (1.0 - ramp(0.72, 0.85, t));
        self.lamps = (1.0 - ramp(0.24, 0.31, t) * (1.0 - ramp(0.70, 0.80, t)))
            .max(m.gloom * 0.35 - 0.1)
            .clamp(0.0, 1.0);

        let mut c = daylight(t);
        let grey = [0.72, 0.77, 0.86];
        let season = match w.season {
            Season::Spring => [1.0, 1.01, 1.0],
            Season::Summer => [1.02, 1.0, 0.95],
            Season::Autumn => [1.03, 0.98, 0.93],
            Season::Winter => [0.95, 0.98, 1.04],
        };
        for i in 0..3 {
            c[i] *= lerp(1.0, grey[i], m.gloom * (1.0 - 0.4 * self.night)) * season[i];
        }
        self.ambient = Vector3::new(c[0], c[1], c[2]);
        self.saturation = 1.08 - m.gloom * 0.16 - self.night * 0.04;
        self.cloud_cover = m.clouds * (1.0 - 0.8 * self.night);
        self.cloud_shift += comfort::sway(dt * speed.min(1.0) * (7.0 + 10.0 * m.wind));
        self.mist = m.mist;
        self.rain = m.rain;
        self.snowfall = m.snowfall;
        self.wind = m.wind;

        self.bolt = false;
        self.flash = (self.flash - dt * 3.2).max(0.0);
        if w.weather == Weather::Storm && m.rain > 0.8 && speed > 0.0 {
            self.next_bolt -= dt;
            if self.next_bolt < 0.0 {
                let r = hashf((self.clock * 10.0) as i32, 0, 77);
                // Lightning often flickers twice.
                self.next_bolt = if r < 0.35 { 0.14 } else { 4.0 + r * 9.0 };
                self.flash = 0.35 + r * 0.25;
                self.bolt = true;
            }
        }
        if comfort::reduced_flashing() {
            self.flash = 0.0;
        }
    }

    /// Which season a plant at a hashed position `h` (0..1) is dressed for.
    pub fn season_at(&self, h: f32) -> Season {
        if h < self.turn { self.season } else { self.last_season }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_wraps_without_a_step() {
        assert_eq!(daylight(0.0), daylight(1.0));
        for i in 0..200 {
            let (a, b) = (daylight(i as f32 / 200.0), daylight((i + 1) as f32 / 200.0));
            assert!((a[0] - b[0]).abs() < 0.05);
        }
    }
}
