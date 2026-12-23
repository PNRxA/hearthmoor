"""Sound effects. Each is a function of a random generator, so variants differ the way real takes do.

Musical cues stick to D, E, G, A and C, which sit well over every season's key.
"""

from dataclasses import dataclass
from typing import Callable

import numpy as np

import dsp
from dsp import SR, apply, bandpass, fade, highpass, lowpass, seconds, smooth
from instruments import (
    CELESTA,
    CHOIR,
    CHURCH_BELL,
    DULCIMER,
    FIELD_DRUM,
    FLUTE,
    FRAME_DRUM,
    HANDBELL,
    HARP,
    HORN,
    JINGLES,
    LOW_STRINGS,
    LUTE,
    RECORDER,
    WAR_DRUM,
)
from theory import hertz, midi

# --- Building blocks -------------------------------------------------------------------------------


def layer(*sounds):
    """Mix `(start seconds, level, sound)` triples."""
    out = np.zeros(max(int(at * SR) + len(x) for at, _, x in sounds))
    for at, level, x in sounds:
        start = int(at * SR)
        out[start : start + len(x)] += level * x
    return out


def level(x):
    """Scale to a peak of one, so layer levels are easy to reason about."""
    return x / np.abs(x).max()


def cut(x, length):
    """Shorten a sound, letting its second half die away smoothly."""
    return fade(x[: int(length * SR)], 0, length / 2)


def room(x, amount=0.25, rt60=0.7, brightness=4500):
    """Set a dry sound in a space."""
    impulse = dsp.hall_impulse("sfx", rt60, brightness)[0]
    dry = np.pad(x, (0, int(rt60 * 0.5 * SR)))
    size = dsp.fast_len(len(dry) + len(impulse))
    wet = np.fft.irfft(np.fft.rfft(dry, size) * np.fft.rfft(impulse, size), size)[: len(dry)]
    return dry + amount * wet


def burst(rng, length, decay, *filters, attack=0.001):
    """Filtered noise with a fast attack and exponential decay."""
    t = seconds(length)
    x = apply(rng.standard_normal(len(t)) * (1 - np.exp(-t / attack)) * np.exp(-t / decay), *filters)
    return level(fade(x, 0.0005, length * 0.3))


def struck(rng, modes, length, wobble=0.015):
    """A struck object: `(hz, level, decay seconds)` modes, slightly different each time."""
    t = seconds(length)
    shift = rng.uniform(1 - wobble * 2, 1 + wobble * 2)
    x = sum(
        a * rng.uniform(0.8, 1.2) * np.sin(2 * np.pi * hz * shift * rng.uniform(1 - wobble, 1 + wobble) * t) * np.exp(-t / decay)
        for hz, a, decay in modes
    )
    return level(fade(x, 0.0008, length * 0.3))


def thump(rng, start, end, length, decay):
    """A pitch-dropping low hit."""
    t = seconds(length)
    freq = end + (start - end) * np.exp(-t / (decay * 0.3))
    return level(fade(np.sin(2 * np.pi * np.cumsum(freq) / SR) * np.exp(-t / decay), 0.001, length * 0.3))


def whoosh(rng, length, path, q=2.5, peak=0.4):
    """Noise whose colour glides along `path` (Hz), cross-fading between fixed bands."""
    t = seconds(length)
    track = np.interp(t / length, np.linspace(0, 1, len(path)), np.log2(path))
    noise = rng.standard_normal(len(t))
    low, high = min(np.log2(path)), max(np.log2(path))
    out = np.zeros(len(t))
    for centre in np.arange(low, high + 0.34, 1 / 3):
        out += apply(noise, bandpass(2**centre, q)) * np.exp(-(((track - centre) / 0.3) ** 2))
    x = t / length
    shape = np.where(x < peak, np.sin(np.pi / 2 * x / peak) ** 2, np.cos(np.pi / 2 * (x - peak) / (1 - peak)) ** 2)
    return level(out * shape)


def debris(rng, length, count, low, high, spread=0.35, grain=0.03):
    """A scatter of small knocks and cracks, dense at first and thinning out."""
    out = np.zeros(int((length + 0.15) * SR))
    for _ in range(count):
        at = int(min(rng.exponential(spread * length), length * 0.98) * SR)
        size = rng.random() ** 2
        x = burst(rng, 0.1, grain * (0.4 + size), bandpass(np.exp(rng.uniform(np.log(low), np.log(high))), 2.5))
        out[at : at + len(x)] += x * (0.2 + size)
    return level(out)


def notes(instrument, tune, step, length=0.5, velocity=0.7, rng=None):
    """Play note names on a struck or plucked instrument, `step` seconds apart; `+` joins a chord."""
    played = []
    for i, names in enumerate(tune.split()):
        for name in names.split("+"):
            if name != ".":
                played.append((i * step, 1, instrument.render(hertz(midi(name)), length, velocity, rng)))
    return level(layer(*played))


def sung(voice, phrase, rng):
    """Play `name:seconds` tokens as one phrase on a sustained voice; `+` stacks further voices."""
    lines = []
    for line in phrase.split("+"):
        at, events = 0.0, []
        for token in line.split():
            name, length = token.split(":")
            if name != "r":
                events.append((at, float(length), hertz(midi(name)), 0.85))
            at += float(length)
        _, stereo = voice.render(events, rng)
        lines.append((0, 1, stereo.mean(axis=0)))
    return level(layer(*lines))


WOOD = ((210, 0.7, 0.05), (430, 1, 0.035), (790, 0.6, 0.022), (1350, 0.35, 0.012))
STONE = ((620, 1, 0.02), (1480, 0.8, 0.014), (2700, 0.5, 0.009))
STEEL = ((1240, 0.6, 0.16), (2110, 1, 0.13), (3170, 0.8, 0.10), (4480, 0.6, 0.07), (6230, 0.4, 0.04), (7900, 0.2, 0.03))
IRON = ((980, 0.8, 0.07), (1870, 1, 0.06), (2950, 0.6, 0.045), (4700, 0.35, 0.03))


def wood_hit(rng, scale=1.0, length=0.2):
    knock = struck(rng, [(hz * scale, a, d / scale**0.5) for hz, a, d in WOOD], length, 0.03)
    return level(knock + 0.35 * burst(rng, length, 0.006, bandpass(1800 * scale, 0.7)))


def nail(rng):
    return level(layer((0, 0.7, struck(rng, IRON, 0.25)), (0, 0.8, wood_hit(rng, 1.1))))


# --- Interface -------------------------------------------------------------------------------------


def ui_hover(rng):
    return struck(rng, ((1500, 1, 0.007), (2600, 0.3, 0.004)), 0.05)


def ui_click(rng):
    return layer((0, 1, struck(rng, ((740, 1, 0.014), (1330, 0.6, 0.009), (2500, 0.25, 0.004)), 0.09)), (0, 0.25, burst(rng, 0.04, 0.004, bandpass(3000, 0.8))))


def parchment(rng, rising=True):
    path = (1400, 2600, 4200) if rising else (4000, 2400, 1300)
    crackle = 0.6 + 0.4 * np.abs(smooth(rng.standard_normal(int(0.2 * SR)), 90)) * 9
    sweep = whoosh(rng, 0.2, path, 1.2)
    return level(sweep * crackle[: len(sweep)])


def ui_open(rng):
    return layer((0, 0.45, parchment(rng)), (0.03, 0.8, notes(LUTE, "D5 A5", 0.055, 0.12, 0.45, rng)))


def ui_close(rng):
    return layer((0, 0.45, parchment(rng, False)), (0.02, 0.7, notes(LUTE, "A4 D4", 0.055, 0.1, 0.4, rng)))


def ui_tab(rng):
    return layer((0, 0.5, cut(parchment(rng), 0.14)), (0.05, 0.6, wood_hit(rng, 1.9, 0.08)))


def ui_error(rng):
    dull = lambda: wood_hit(rng, 0.62, 0.16)
    return layer((0, 0.7, dull()), (0.11, 0.8, dull()), (0, 0.5, notes(LUTE, "G3 E3", 0.11, 0.12, 0.4, rng)))


def chat(rng):
    return room(notes(DULCIMER, "A5 D6", 0.07, 0.12, 0.35, rng), 0.12, 0.4)


def ping(rng):
    return room(cut(notes(HANDBELL, "A5 . D6", 0.07, 0.4, 0.6, rng), 1.0), 0.3, 0.9)


def join(rng):
    return room(notes(DULCIMER, "D5 G5 A5 D6", 0.085, 0.3, 0.55, rng), 0.25, 0.7)


def leave(rng):
    return room(notes(DULCIMER, "D6 A5 G5 D5", 0.095, 0.3, 0.42, rng), 0.25, 0.7)


# --- Notices ---------------------------------------------------------------------------------------


def notice_info(rng):
    return room(cut(notes(CELESTA, "D5+A5", 0.1, 0.5, 0.5, rng), 0.8), 0.25, 0.8)


def notice_good(rng):
    return room(cut(notes(CELESTA, "G5 A5 D6", 0.09, 0.5, 0.6, rng), 1.0), 0.3, 0.9)


def notice_warning(rng):
    return room(layer((0, 1, sung(HORN, "A3:.16 A3:.3", rng)), (0.06, 0.4, FRAME_DRUM.render("D", 0.8, rng))), 0.3, 0.8)


def notice_danger(rng):
    horns = sung(HORN, "D3:.2 A3:.6 + D4:.2 E4:.6", rng)
    drums = [(at, 0.6, level(WAR_DRUM.render("D", 0.9, rng))) for at in (0.05, 0.26, 0.42)]
    return room(layer((0, 1, horns), *drums), 0.35, 1.1)


def epic(rng):
    choir = sung(CHOIR, "D4:2 + A4:2 + D5:2 + G4:.9 A4:1.1", rng)
    bells = cut(notes(CHURCH_BELL, "D4+A4", 0.1, 3, 0.7, rng), 2.8)
    return room(layer((0, 0.7, choir), (0.2, 0.7, bells), (0.2, 0.7, level(WAR_DRUM.render("D", 1, rng)))), 0.45, 1.6)


def dilemma(rng):
    harp = notes(HARP, "D4 A4 E5 G5 . E5", 0.16, 1.0, 0.55, rng)
    return room(layer((0, 0.8, harp), (0, 0.45, sung(LOW_STRINGS, "D3:1.4 + A3:1.4", rng))), 0.4, 1.3)


# --- Building and economy --------------------------------------------------------------------------


def build_place(rng):
    return room(layer((0, 0.8, thump(rng, 170, 75, 0.25, 0.06)), (0, 0.6, wood_hit(rng, 0.8)), (0.02, 0.25, debris(rng, 0.18, 9, 600, 3000))), 0.12, 0.4)


def build_complete(rng):
    taps = [(0.0, 0.5, nail(rng)), (0.14, 0.65, nail(rng))]
    return room(layer(*taps, (0.3, 0.9, notes(HARP, "D4 A4 D5 G5+A5", 0.075, 0.7, 0.7, rng))), 0.25, 0.9)


def road_place(rng):
    return layer((0, 0.7, debris(rng, 0.17, 26, 900, 4200, 0.4, 0.012)), (0, 0.5, thump(rng, 150, 90, 0.12, 0.03)), (0.03, 0.35, struck(rng, STONE, 0.08, 0.05)))


def demolish(rng):
    return room(layer((0, 0.8, wood_hit(rng, 0.6)), (0.02, 0.8, debris(rng, 0.7, 50, 250, 3000)), (0, 0.7, thump(rng, 120, 50, 0.5, 0.12)), (0.1, 0.25, burst(rng, 0.7, 0.2, bandpass(900, 0.5), attack=0.08))), 0.2, 0.6)


def coins(rng):
    clinks = []
    for i in range(rng.integers(3, 6)):
        pitch = rng.uniform(2700, 3900)
        modes = ((pitch, 1, 0.06), (pitch * 1.52, 0.7, 0.045), (pitch * 2.31, 0.4, 0.025))
        clinks.append((i * 0.055 + rng.uniform(0, 0.025), rng.uniform(0.5, 1), struck(rng, modes, 0.28)))
    return layer(*clinks)


def research_complete(rng):
    return room(layer((0, 0.3, parchment(rng)), (0.08, 0.9, notes(CELESTA, "D5 G5 A5 D6 E6+A6", 0.085, 0.7, 0.6, rng)), (0.08, 0.4, notes(HARP, "D4+A4", 0.1, 1.0, 0.5, rng))), 0.35, 1.0)


def house_upgrade(rng):
    return room(layer((0, 0.5, nail(rng)), (0.12, 0.9, notes(LUTE, "G4 A4 D5", 0.08, 0.35, 0.6, rng))), 0.2, 0.6)


def train_complete(rng):
    drum = lambda stroke, power: level(FIELD_DRUM.render(stroke, 0.8, rng)) * power
    roll = [(i * 0.055, 0.25 + 0.05 * i, drum("t", 1)) for i in range(5)]
    return room(layer(*roll, (0.28, 0.6, drum("D", 1)), (0.24, 0.9, sung(HORN, "D4:.14 A4:.32", rng))), 0.25, 0.8)


def hammer(rng):
    return room(nail(rng), 0.1, 0.35)


def chop(rng):
    return room(layer((0, 0.9, wood_hit(rng, 0.75)), (0, 0.5, burst(rng, 0.08, 0.012, bandpass(2400, 0.8))), (0.03, 0.2, debris(rng, 0.12, 6, 800, 3000))), 0.15, 0.5)


def festival(rng):
    beat = 0.19
    drums = [(i * beat, 0.6, level(FRAME_DRUM.render(s, 0.8, rng))) for i, s in enumerate("D.tD.tD") if s != "."]
    shakes = [(i * beat, 0.22, level(JINGLES.render("D", 0.8, rng))) for i in range(7)]
    tune = sung(RECORDER, "D5:.19 E5:.19 G5:.19 A5:.38 G5:.19 D6:.45", rng)
    return room(layer((0, 0.7, tune), (0, 0.5, notes(LUTE, "D4+A4 . . G3+D4 . . D4+A4", beat, 0.4, 0.6, rng)), *drums, *shakes), 0.25, 0.8)


def town_founded(rng):
    horn = sung(HORN, "D4:.22 A4:.44 C5:.22 D5:1.0 + D4:.66 E4:.22 A4:1.0", rng)
    bells = [(at, 0.45, cut(notes(CHURCH_BELL, "D4", 0.1, 1.6, 0.6, rng), 1.7)) for at in (0.0, 0.88)]
    drums = [(at, 0.5, level(WAR_DRUM.render("D", 0.8, rng))) for at in (0.0, 0.66, 0.88)]
    return room(layer((0, 0.9, horn), *bells, *drums), 0.35, 1.2)


def age_up(rng):
    horn = sung(HORN, "D4:.25 A4:.5 C5:.25 D5:1.3 + D4:.25 E4:.5 G4:.25 A4:1.3", rng)
    choir = sung(CHOIR, "D4:1.4 + A4:1.4", rng)
    bells = cut(notes(CHURCH_BELL, "D4+A4", 0.1, 1.8, 0.7, rng), 1.9)
    run = notes(HARP, "D4 E4 G4 A4 C5 D5 E5 G5 A5 D6", 0.06, 0.5, 0.5, rng)
    return room(layer((0, 0.9, horn), (0.8, 0.5, choir), (1.0, 0.6, bells), (0.42, 0.5, run), (1.0, 0.6, level(WAR_DRUM.render("D", 1, rng)))), 0.4, 1.4)


def victory(rng):
    horn = sung(HORN, "D4:.16 D4:.16 D4:.16 A4:.6 G4:.24 A4:.24 D5:1.2 + A3:.48 E4:.6 D4:.24 E4:.24 A4:1.2", rng)
    drums = [(at, 0.55, level(WAR_DRUM.render("D", 0.9, rng))) for at in (0, 0.16, 0.32, 0.48, 1.08, 1.32, 1.56)]
    bells = cut(notes(CHURCH_BELL, "D4+A4", 0.1, 1.8, 0.7, rng), 1.9)
    flutes = sung(FLUTE, "r:.48 A5:.6 G5:.24 A5:.24 D6:1.2", rng)
    return room(layer((0, 1, horn), (0, 0.3, flutes), (1.56, 0.5, bells), *drums), 0.4, 1.3)


# --- Armies ----------------------------------------------------------------------------------------


def step(rng):
    return layer((0, 0.8, thump(rng, 130, 80, 0.08, 0.02)), (0, 0.4, burst(rng, 0.07, 0.014, bandpass(1500, 0.7))))


def select_unit(rng):
    return layer((0, 0.35, whoosh(rng, 0.1, (900, 1800), 1.2)), (0.04, 0.5, struck(rng, [(hz * 1.3, a, d * 0.35) for hz, a, d in STEEL], 0.12)), (0.04, 0.5, wood_hit(rng, 1.2, 0.1)))


def order_move(rng):
    return layer((0, 0.6, step(rng)), (0.12, 0.7, step(rng)), (0, 0.5, level(FRAME_DRUM.render("t", 0.7, rng))), (0.12, 0.6, level(cut(FRAME_DRUM.render("D", 0.7, rng), 0.35))))


def order_attack(rng):
    draw = whoosh(rng, 0.22, (2200, 3600, 5600), 5, peak=0.75)
    ring = struck(rng, STEEL, 0.4)
    return room(layer((0, 0.45, draw), (0.17, 0.3, ring), (0.02, 0.9, level(cut(WAR_DRUM.render("D", 0.8, rng), 0.5)))), 0.15, 0.5)


def sword_hit(rng):
    modes = [(hz * rng.uniform(0.85, 1.15), a, d * rng.uniform(0.7, 1.2)) for hz, a, d in STEEL]
    return room(layer((0, 0.8, struck(rng, modes, 0.4)), (0, 0.6, burst(rng, 0.06, 0.007, bandpass(3500, 0.6)))), 0.12, 0.4)


def arrow_shot(rng):
    twang = level(cut(LUTE.render(rng.uniform(135, 155), 0.05, 0.6, rng), 0.16))
    return layer((0, 0.7, twang), (0.015, 0.55, whoosh(rng, 0.2, (3200, 2100, 1300), 2, peak=0.2)))


def arrow_hit(rng):
    t = seconds(0.18)
    quiver = np.sin(2 * np.pi * 185 * t) * np.exp(-t / 0.05) * (0.6 + 0.4 * np.sin(2 * np.pi * 34 * t))
    return layer((0, 0.8, wood_hit(rng, 1.0, 0.12)), (0, 0.35, fade(quiver, 0.001, 0.05)))


def catapult(rng):
    creak = np.zeros(int(0.22 * SR))
    for i in range(16):  # A creak is wood sticking and slipping, faster and faster.
        at = int(0.2 * (i / 16) ** 0.8 * SR)
        x = struck(rng, ((520, 1, 0.006), (1130, 0.7, 0.004)), 0.02)
        creak[at : at + len(x)] += x[: len(creak) - at]
    return room(layer((0, 0.3, creak), (0.2, 0.9, wood_hit(rng, 0.5, 0.3)), (0.2, 0.8, thump(rng, 160, 60, 0.35, 0.08)), (0.22, 0.4, whoosh(rng, 0.45, (500, 900, 400), 1.5, 0.3))), 0.2, 0.6)


def boulder_hit(rng):
    return room(layer((0, 1, thump(rng, 140, 42, 0.5, 0.13)), (0, 0.6, struck(rng, STONE, 0.1, 0.05)), (0.01, 0.6, debris(rng, 0.5, 32, 350, 2800)), (0, 0.4, burst(rng, 0.35, 0.07, lowpass(900)))), 0.2, 0.6)


def cannon(rng):
    crack = burst(rng, 0.2, 0.02, bandpass(1600, 0.4))
    roar = burst(rng, 0.9, 0.17, lowpass(480), highpass(40))
    return room(layer((0, 0.6, crack), (0, 0.9, roar), (0, 1, thump(rng, 150, 38, 0.7, 0.17))), 0.4, 1.2, 2500)


def unit_death(rng):
    breath = whoosh(rng, 0.25, (900, 600, 380), 1.8, 0.25)
    return room(layer((0, 0.45, breath), (0.13, 0.9, thump(rng, 120, 60, 0.22, 0.05)), (0.15, 0.3, struck(rng, [(hz, a, d * 0.4) for hz, a, d in STEEL], 0.18)), (0.13, 0.3, burst(rng, 0.12, 0.03, bandpass(700, 0.6)))), 0.12, 0.4)


def building_destroyed(rng):
    rumble = burst(rng, 1.7, 0.5, lowpass(260), highpass(35), attack=0.05)
    dust = burst(rng, 1.7, 0.45, bandpass(1300, 0.4), attack=0.15)
    beams = [(rng.uniform(0, 0.7), rng.uniform(0.4, 0.8), wood_hit(rng, rng.uniform(0.4, 0.8), 0.25)) for _ in range(7)]
    return room(layer((0, 0.9, rumble), (0.05, 0.3, dust), (0, 0.9, thump(rng, 110, 40, 0.7, 0.18)), (0.05, 0.8, debris(rng, 1.4, 90, 250, 3500)), *beams), 0.25, 0.8)


def fire(rng):
    t = seconds(2.2)
    flicker = 0.6 + 0.4 * np.clip(smooth(rng.standard_normal(len(t)), 0.12 * SR) * 60, -1, 1)
    roar = level(apply(rng.standard_normal(len(t)), bandpass(260, 0.5), lowpass(1200)) * flicker)
    crackles = [(rng.uniform(0.05, 2.0), 0.15 + 0.85 * rng.random() ** 3, burst(rng, 0.03, rng.uniform(0.001, 0.004), bandpass(rng.uniform(1200, 4500), 1.2))) for _ in range(55)]
    return fade(layer((0, 0.35, roar), *crackles), 0.15, 0.35)


def thunder(rng):
    length = 2.9
    t = seconds(length)
    rolls = sum(a * np.exp(-(((t - at) / width) ** 2)) for at, width, a in ((0.12, 0.1, 1), (0.55, 0.3, 0.7), (1.2, 0.35, 0.5), (1.9, 0.5, 0.25)))
    grain = 0.7 + 0.3 * np.clip(smooth(rng.standard_normal(len(t)), 0.05 * SR) * 40, -1, 1)
    low = apply(rng.standard_normal(len(t)), lowpass(170), highpass(32))
    middle = apply(rng.standard_normal(len(t)), bandpass(420, 0.5))
    crack = burst(rng, 0.5, 0.06, bandpass(1500, 0.4))
    body = level(low * rolls * grain) + 0.35 * level(middle * rolls**1.5 * grain)
    return fade(layer((0, 1, body), (0.05, 0.4, crack)), 0.005, 0.8)


# --- Ships and the sea -----------------------------------------------------------------------------


def creak(rng, length, pitch=420):
    """Timber under strain: wood sticking and slipping at an uneven rate."""
    out, at = np.zeros(int((length + 0.05) * SR)), 0.0
    while at < length:
        x = struck(rng, ((pitch, 1, 0.008), (pitch * 2.2, 0.6, 0.005), (pitch * 3.9, 0.3, 0.003)), 0.03)
        start = int(at * SR)
        out[start : start + len(x)] += x * np.sin(np.pi * at / length) ** 0.5
        at += rng.uniform(0.008, 0.02) * (1.6 - at / length)
    return level(out)


def splash(rng, length, size=1.0):
    """Water thrown up and falling back as drops."""
    body = whoosh(rng, length, (500, 1500, 900), 0.8, 0.12)
    drops = debris(rng, length, int(40 * size), 900, 3500, 0.45, 0.008)
    return level(layer((0, 1, body), (0.08, 0.35, drops), (0, 0.6 * size, thump(rng, 130, 55, 0.3, 0.08))))


def ship_launch(rng):
    return room(layer((0, 0.5, creak(rng, 0.9, 330)), (0.1, 0.4, burst(rng, 1.0, 0.5, bandpass(260, 0.7), attack=0.3)), (0.95, 1, splash(rng, 1.5, 1.6))), 0.25, 0.9)


def ship_move(rng):
    sail = whoosh(rng, 0.5, (300, 700, 380), 1.0, 0.35)
    return room(layer((0, 0.6, creak(rng, 0.45, rng.uniform(340, 460))), (0.15, 0.6, sail), (0.3, 0.3, splash(rng, 0.5, 0.3))), 0.15, 0.5)


def ship_cannon(rng):
    echo = burst(rng, 0.8, 0.2, lowpass(420), highpass(50), attack=0.04)
    return room(layer((0, 1, cannon(rng)), (0.45, 0.22, echo)), 0.4, 1.4, 2200)


def ship_sink(rng):
    bubbles = [(rng.uniform(0.9, 2.5), rng.uniform(0.15, 0.4), fade(np.sin(2 * np.pi * rng.uniform(260, 620) * (t := seconds(0.07)) * (1 + 3 * t)), 0.005, 0.04)) for _ in range(26)]
    rush = burst(rng, 2.4, 0.9, bandpass(600, 0.5), attack=0.5)
    return room(layer((0, 0.8, debris(rng, 0.9, 40, 250, 2500)), (0, 0.8, wood_hit(rng, 0.5, 0.3)), (0.2, 0.5, creak(rng, 0.9, 260)), (0.3, 0.7, rush), *bubbles), 0.25, 0.9)


def harbour_bell(rng):
    ring = lambda power: cut(notes(HANDBELL, "D5", 0.1, 1.2, power, rng), 1.3)
    return room(layer((0, 0.9, ring(0.8)), (0.42 + rng.uniform(-0.03, 0.03), 0.7, ring(0.6))), 0.35, 1.2)


def pirate_horn(rng):
    return room(sung(HORN, "D3:.25 A2:1.3 + D3:.25 D3:1.3", rng), 0.5, 1.6, 2600)


def oars(rng):
    return layer((0, 0.45, creak(rng, 0.22, rng.uniform(480, 620))), (0.2, 0.7, splash(rng, 0.45, 0.4)))


def seagulls(rng):
    calls, at = [], 0.0
    for _ in range(rng.integers(3, 6)):
        t = seconds(rng.uniform(0.2, 0.34))
        x = t / t[-1]
        pitch = rng.uniform(1050, 1300) * (1 + 0.45 * np.sin(np.pi * x**0.6))
        phase = 2 * np.pi * np.cumsum(pitch) / SR
        cry = sum(np.sin(k * phase) / k**0.8 for k in range(1, 6)) * np.sin(np.pi * x) ** 0.7
        calls.append((at, rng.uniform(0.5, 1), apply(cry, bandpass(2300, 0.8))))
        at += len(t) / SR + rng.uniform(0.05, 0.16)
    return room(layer(*calls), 0.5, 1.2)


# --- Town life -------------------------------------------------------------------------------------


def governor_arrives(rng):
    horn = sung(HORN, "D4:.16 D4:.16 G4:.32 A4:.8 + A3:.16 A3:.16 D4:.32 E4:.8", rng)
    drums = [(at, 0.5, level(FIELD_DRUM.render("D", 0.8, rng))) for at in (0, 0.32, 0.64)]
    return room(layer((0, 0.9, horn), *drums), 0.35, 1.1)


def deed(rng):
    bell = cut(notes(CHURCH_BELL, "D4+A4", 0.1, 1.8, 0.7, rng), 1.9)
    cheer = burst(rng, 1.3, 0.5, bandpass(1100, 0.8), attack=0.2) + 0.7 * burst(rng, 1.3, 0.45, bandpass(2400, 1), attack=0.25)
    return room(layer((0, 0.8, bell), (0.25, 0.22, cheer), (0.1, 0.45, notes(HARP, "D5 G5 A5 D6", 0.08, 0.6, 0.6, rng))), 0.35, 1.2)


def torch(rng):
    crackles = [(rng.uniform(0.15, 0.85), 0.2 + 0.6 * rng.random() ** 2, burst(rng, 0.03, 0.002, bandpass(rng.uniform(1200, 4500), 1.2))) for _ in range(16)]
    return layer((0, 0.9, whoosh(rng, 0.6, (300, 900, 450), 1.0, 0.25)), (0.1, 0.35, burst(rng, 0.8, 0.3, bandpass(260, 0.6), attack=0.1)), *crackles)


# --- The wild --------------------------------------------------------------------------------------


def slow_gusts(rng, t, count, floor=0.25):
    """An envelope of a few swells at uneven distances."""
    env = np.full(len(t), floor)
    for i in range(count):
        at = t[-1] * (i + rng.uniform(0.3, 0.7)) / count
        env += rng.uniform(0.6, 1) * np.exp(-(((t - at) / rng.uniform(0.35, 0.7)) ** 2))
    return env


def flood_rush(rng):
    """Brown water in a hurry: a low rush with bubbles in it."""
    t = seconds(3.4)
    env = slow_gusts(rng, t, 3, 0.45)
    low = level(apply(rng.standard_normal(len(t)), bandpass(190, 0.5)) * env)
    wash = level(apply(rng.standard_normal(len(t)), bandpass(900, 0.6)) * env**1.4)
    drops = []
    for _ in range(26):
        n = seconds(rng.uniform(0.05, 0.12))
        x = n / n[-1]
        hz = rng.uniform(280, 700) * (1 + rng.uniform(0.3, 0.9) * x)
        drops.append((rng.uniform(0.1, 3.1), rng.uniform(0.05, 0.22), np.sin(2 * np.pi * np.cumsum(hz) / SR) * np.sin(np.pi * x)))
    return fade(layer((0, 0.8, low), (0, 0.4, wash), *drops), 0.7, 1.4)


def wild_wind(rng):
    """Wind with a voice, round a corner and over a chimney."""
    t = seconds(3.8)
    env = slow_gusts(rng, t, 3, 0.2)
    path = [rng.uniform(320, 620) for _ in range(6)]
    voice = whoosh(rng, 3.8, path, 9, 0.5) * env
    body = level(apply(rng.standard_normal(len(t)), bandpass(240, 0.4), lowpass(1400)) * env)
    return fade(layer((0, 0.75, body), (0, 0.35, level(voice))), 0.9, 1.7)


def locust_hum(rng):
    """A great many small wings, with some chewing."""
    t = seconds(2.4)
    wings = np.zeros(len(t))
    for _ in range(26):
        hz = rng.uniform(170, 330)
        drift = 1 + 0.03 * np.sin(2 * np.pi * rng.uniform(0.3, 1.2) * t + rng.uniform(0, 6))
        phase = 2 * np.pi * np.cumsum(hz * drift) / SR + rng.uniform(0, 6)
        near = 0.4 + 0.6 * np.sin(np.pi * np.clip((t - rng.uniform(-0.5, 1.8)) / 1.7, 0, 1))
        wings += near * sum(np.sin(k * phase) / k for k in range(1, 5))
    chew = debris(rng, 2.0, 60, 2200, 6000, 0.9, 0.006)
    return fade(layer((0, 0.8, level(apply(wings, bandpass(700, 0.4)))), (0.1, 0.28, chew)), 0.6, 1.0)


def wolf_howl(rng):
    """One begins, and one further off knows the tune."""

    def howl(base, length):
        t = seconds(length)
        x = t / length
        bend = np.interp(x, [0, 0.12, 0.3, 0.7, 1], [0.72, 0.98, 1.06, 1.0, 0.7])
        hz = base * bend * (1 + 0.008 * np.sin(2 * np.pi * 5.2 * t) * np.clip(x * 3 - 1, 0, 1))
        phase = 2 * np.pi * np.cumsum(hz) / SR
        tone = sum(np.sin(k * phase) * a for k, a in ((1, 1), (2, 0.42), (3, 0.2), (4, 0.07)))
        breath = apply(rng.standard_normal(len(t)), bandpass(base * 2, 1.5)) * 0.05
        return level((tone + breath) * np.interp(x, [0, 0.15, 0.7, 1], [0, 1, 0.8, 0]) ** 1.3)

    first, second = howl(rng.uniform(395, 430), 2.6), howl(rng.uniform(470, 510), 2.1)
    return room(layer((0, 1, first), (1.5, 0.4, apply(second, lowpass(1300)))), 0.8, 2.4, 2600)


def earth_rumble(rng):
    """The hills shrug, and crockery remembers it."""
    length = 3.4
    t = seconds(length)
    env = np.interp(t / length, [0, 0.12, 0.45, 1], [0, 1, 0.75, 0]) ** 1.4
    shudder = 0.6 + 0.4 * np.sin(2 * np.pi * 7.5 * t + 2 * np.sin(2 * np.pi * 0.9 * t))
    low = level(apply(rng.standard_normal(len(t)), lowpass(120), highpass(38)) * env * shudder)
    grind = level(apply(rng.standard_normal(len(t)), bandpass(300, 0.6)) * env**2)
    rocks = debris(rng, 2.7, 36, 250, 1800, 0.45, 0.05)
    cups = debris(rng, 2.6, 24, 2600, 6500, 0.6, 0.02)
    return fade(layer((0, 1, low), (0, 0.4, grind), (0.4, 0.5, rocks), (0.2, 0.1, cups)), 0.05, 1.2)


def omen(rng):
    """The bell on the fire watch, not yet in a hurry."""
    return room(layer((0, 1, cut(notes(CHURCH_BELL, "A3", 0.1, 1.6, 0.6, rng), 1.7)), (0.75, 0.7, cut(notes(CHURCH_BELL, "A3", 0.1, 1.6, 0.5, rng), 1.7)), (0, 0.16, whoosh(rng, 2.2, (300, 700, 380), 3, 0.5))), 0.5, 1.6)


# --- Heroes ----------------------------------------------------------------------------------------


def hero_joins(rng):
    """Boots on the step, three knocks, and somebody who has rehearsed this on a lute."""
    knocks = [(at, 0.6, wood_hit(rng, 0.9)) for at in (0.3, 0.46, 0.62)]
    return room(layer((0, 0.45, step(rng)), (0.15, 0.5, step(rng)), *knocks, (0.85, 0.9, notes(LUTE, "D4 G4 A4 D5+A4", 0.13, 0.7, 0.65, rng))), 0.25, 0.9)


def road_start(rng):
    """A horn at the gate, and a donkey with bells on."""
    horn = sung(HORN, "G3:.2 D4:.3 G4:.8", rng)
    bells = [(0.3 + i * 0.21, 0.24, level(JINGLES.render("D", 0.7, rng))) for i in range(6)]
    walk = [(0.3 + i * 0.21, 0.35, step(rng)) for i in range(6)]
    return room(layer((0, 0.8, horn), *bells, *walk), 0.35, 1.2)


def road_scene(rng):
    """A page is turned, and something is behind the door."""
    low = sung(LOW_STRINGS, "D3:1.6 + E3:1.6", rng)
    return room(layer((0, 0.45, parchment(rng)), (0.12, 0.6, low), (0.3, 0.7, notes(HARP, "D4 F4 E4 . A4", 0.2, 1.0, 0.5, rng))), 0.45, 1.5)


def relic_found(rng):
    """Dust is wiped off, and it catches the light."""
    return room(layer((0, 0.35, whoosh(rng, 0.35, (900, 2200, 1200), 1.5)), (0.25, 0.8, notes(CELESTA, "A5 D6 E6 A6+E6", 0.12, 0.9, 0.55, rng)), (0.3, 0.45, sung(CHOIR, "D4:1.2 + A4:1.2", rng))), 0.5, 1.6)


def road_home(rng):
    """The same bells, coming the other way, and the tune resolved."""
    bells = [(i * 0.21, 0.24, level(JINGLES.render("D", 0.7, rng))) for i in range(5)]
    return room(layer(*bells, (0.4, 0.8, sung(RECORDER, "D5:.2 B4:.2 G4:.7", rng)), (0.4, 0.5, notes(LUTE, "G3+D4 . G4+B4", 0.2, 0.7, 0.6, rng))), 0.3, 1.0)


# --- Catalogue -------------------------------------------------------------------------------------


@dataclass(frozen=True)
class Effect:
    make: Callable
    variants: int
    volume_db: float  # How loud the game should play it; the files themselves are levelled alike.

    def render(self, variant):
        """One finished take: no rumble or offset, even loudness, silent ends, no trailing silence."""
        rng = dsp.rng_for(f"sfx {self.make.__name__} {variant}")
        x = apply(np.asarray(self.make(rng), float), highpass(45), lowpass(13000))
        audible = np.nonzero(np.abs(x) > 0.015 * np.abs(x).max())[0]
        x = fade(x[: audible[-1] + 1], 0.001, min(0.3, len(x) / SR * 0.25))
        x = x * dsp.db(-14 - dsp.peak_loudness(x))
        x = x * min(1, dsp.db(3) / np.abs(x).max())  # Very short ticks stay ticks: allow at most 4 dB of limiting.
        return fade(dsp.limit(x, dsp.db(-1), 0.008), 0.0005, 0.01)


SFX = {
    e.make.__name__: e
    for e in (
        Effect(ui_hover, 2, -20),
        Effect(ui_click, 3, -12),
        Effect(ui_open, 2, -12),
        Effect(ui_close, 2, -13),
        Effect(ui_error, 1, -10),
        Effect(ui_tab, 2, -13),
        Effect(build_place, 3, -8),
        Effect(build_complete, 1, -9),
        Effect(road_place, 3, -12),
        Effect(demolish, 2, -8),
        Effect(coins, 3, -13),
        Effect(research_complete, 1, -8),
        Effect(age_up, 1, -4),
        Effect(notice_info, 1, -13),
        Effect(notice_good, 1, -11),
        Effect(notice_warning, 1, -9),
        Effect(notice_danger, 1, -6),
        Effect(epic, 1, -4),
        Effect(chat, 1, -13),
        Effect(ping, 1, -9),
        Effect(join, 1, -10),
        Effect(leave, 1, -11),
        Effect(select_unit, 3, -13),
        Effect(order_move, 3, -12),
        Effect(order_attack, 2, -10),
        Effect(sword_hit, 3, -14),
        Effect(arrow_shot, 3, -14),
        Effect(arrow_hit, 3, -14),
        Effect(catapult, 2, -10),
        Effect(boulder_hit, 2, -9),
        Effect(cannon, 2, -7),
        Effect(unit_death, 3, -13),
        Effect(building_destroyed, 2, -6),
        Effect(fire, 1, -14),
        Effect(house_upgrade, 1, -13),
        Effect(town_founded, 1, -5),
        Effect(dilemma, 1, -8),
        Effect(festival, 1, -8),
        Effect(train_complete, 1, -10),
        Effect(hammer, 3, -16),
        Effect(chop, 3, -16),
        Effect(thunder, 2, -8),
        Effect(victory, 1, -4),
        Effect(ship_launch, 1, -8),
        Effect(ship_move, 3, -14),
        Effect(ship_cannon, 2, -8),
        Effect(ship_sink, 2, -7),
        Effect(harbour_bell, 2, -11),
        Effect(pirate_horn, 2, -7),
        Effect(oars, 3, -16),
        Effect(seagulls, 3, -18),
        Effect(governor_arrives, 1, -8),
        Effect(deed, 2, -8),
        Effect(torch, 2, -14),
        Effect(flood_rush, 1, -13),
        Effect(wild_wind, 1, -13),
        Effect(locust_hum, 1, -16),
        Effect(wolf_howl, 1, -13),
        Effect(earth_rumble, 1, -5),
        Effect(omen, 1, -8),
        Effect(hero_joins, 1, -11),
        Effect(road_start, 1, -9),
        Effect(road_scene, 1, -9),
        Effect(relic_found, 1, -8),
        Effect(road_home, 1, -10),
    )
}
