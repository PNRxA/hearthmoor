//! What the player's eyes have asked for: less motion, no flashing, other colours. Anything in the view may ask here,
//! at any time. `WorldView::set_option` sets it from the settings of the same names.

use std::cell::Cell;

/// How meanings that are usually red, amber and green are coloured.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Palette {
    #[default]
    Usual,
    /// Orange against blue, for those who cannot tell red from green.
    RedGreen,
    /// Red against teal, for those who cannot tell blue from yellow.
    BlueYellow,
}

impl Palette {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "usual" => Self::Usual,
            "red_green" => Self::RedGreen,
            "blue_yellow" => Self::BlueYellow,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Default)]
struct Comfort {
    motion: bool,
    flashing: bool,
    marks: bool,
    palette: Palette,
    /// Text on the map, 1 as usual. 0 before anyone has said.
    text: f32,
}

thread_local! {
    static NOW: Cell<Comfort> = const {
        Cell::new(Comfort {
            motion: false,
            flashing: false,
            marks: false,
            palette: Palette::Usual,
            text: 1.0,
        })
    };
}

/// The player wants reduced motion: no camera shake, sway, bobbing or drifting that carries no meaning.
pub fn reduced_motion() -> bool {
    NOW.get().motion
}

/// The player wants reduced flashing: no lightning, strobing or blinking. Nothing may change the brightness of a large
/// part of the screen suddenly, or blink faster than once a second.
pub fn reduced_flashing() -> bool {
    NOW.get().flashing
}

/// Colour alone must not tell friend from foe or good from bad: add a shape or a pattern.
pub fn marks() -> bool {
    NOW.get().marks
}

pub fn palette() -> Palette {
    NOW.get().palette
}

/// How much larger than usual text should be.
pub fn text_scale() -> f32 {
    NOW.get().text.clamp(0.5, 3.0)
}

pub fn set_text_scale(text: f32) {
    NOW.set(Comfort { text, ..NOW.get() });
}

/// A sway or a bob, which stands still for those who want less motion.
pub fn sway(by: f32) -> f32 {
    if reduced_motion() { 0.0 } else { by }
}

/// How fast flames burn. The usual ten pictures a second would flicker, so they are slowed to about one.
pub fn flame_beat() -> f32 {
    if reduced_flashing() { 0.12 } else { 1.0 }
}

/// Bad, so-so and good, as they should look.
pub fn verdicts() -> [[u8; 3]; 3] {
    match palette() {
        Palette::Usual => [[0xdd, 0x4a, 0x3e], [0xf0, 0xb9, 0x3f], [0x4f, 0xd0, 0x6a]],
        Palette::RedGreen => [[0xe0, 0x62, 0x00], [0xf8, 0xee, 0x7a], [0x1c, 0x7c, 0xd6]],
        Palette::BlueYellow => [[0xe0, 0x34, 0x40], [0xf6, 0xee, 0xe6], [0x16, 0xa0, 0x8c]],
    }
}

pub fn set_motion(reduced: bool) {
    NOW.set(Comfort {
        motion: reduced,
        ..NOW.get()
    });
}

pub fn set_flashing(reduced: bool) {
    NOW.set(Comfort {
        flashing: reduced,
        ..NOW.get()
    });
}

pub fn set_marks(on: bool) {
    NOW.set(Comfort { marks: on, ..NOW.get() });
}

pub fn set_palette(palette: Palette) {
    NOW.set(Comfort { palette, ..NOW.get() });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How bright a colour looks, 0..1.
    fn light([r, g, b]: [u8; 3]) -> f32 {
        let c = |v: u8| (f32::from(v) / 255.0).powf(2.2);
        0.2126 * c(r) + 0.7152 * c(g) + 0.0722 * c(b)
    }

    #[test]
    fn verdicts_differ_in_brightness_or_in_blue() {
        // Nobody loses both blue and brightness at once, and the middle always stands out as the brightest.
        for p in [Palette::RedGreen, Palette::BlueYellow] {
            set_palette(p);
            let [bad, fair, good] = verdicts();
            assert!(
                light(fair) > light(bad) + 0.2 && light(fair) > light(good) + 0.2,
                "{p:?}"
            );
            assert!(bad[2].abs_diff(good[2]) > 60, "{p:?}");
        }
        set_palette(Palette::Usual);
    }

    #[test]
    fn flames_burn_slowly_without_flashing() {
        assert_eq!(flame_beat(), 1.0);
        set_flashing(true);
        // Ten pictures a second, and nothing may blink faster than about once.
        assert!(flame_beat() * 10.0 <= 1.3);
        set_flashing(false);
    }

    #[test]
    fn settings_do_not_disturb_each_other() {
        set_motion(true);
        set_marks(true);
        set_flashing(true);
        set_motion(false);
        assert!(!reduced_motion() && reduced_flashing() && marks() && sway(2.0) == 2.0);
        set_flashing(false);
        set_marks(false);
    }
}
