"""Background sound beds. All noise is filtered circularly and events wrap, so every bed loops seamlessly."""

import numpy as np

import dsp
from dsp import SR, apply, bandpass, bell, fade, fast_len, highpass, loop_lfo, lowpass, mix_into, pan, seconds
from instruments import CHURCH_BELL, Voice

LUFS = -28.0


class Bed:
    """A looping stereo canvas with a dry layer and a distant, reverberant one."""

    def __init__(self, name, length, hall=1.6):
        self.name, self.n, self.hall = name, fast_len(int(length * SR)), hall
        self.length = self.n / SR
        self.rng = dsp.rng_for("ambience " + name)
        self.near, self.far = np.zeros((2, self.n)), np.zeros((2, self.n))

    def noise(self, *filters):
        """Steady, decorrelated stereo noise of unit level."""
        x = apply(self.rng.standard_normal((2, self.n)), *filters, circular=True)
        return x / x.std()

    def lfo(self, low, high, slowest=1, fastest=5):
        return loop_lfo(self.n, self.rng, low, high, slowest, fastest)

    def place(self, x, at, position, distance=0.5):
        """Put a mono sound in the scene; `distance` from 0 (near) to 1 (far)."""
        x = pan(x, position)
        start = int(at * SR)
        mix_into(self.near, x * (1 - distance), start, True)
        mix_into(self.far, x * distance, start, True)

    def finish(self):
        wet = dsp.convolve(self.far, dsp.hall_impulse("outdoors " + self.name, self.hall, 4000), True)
        return dsp.master(self.near + wet, LUFS, True)


def chirp(points, length, vibrato=(0, 0), overtone=0.12):
    """A whistle that glides through `points` (Hz) with a rounded envelope."""
    t = seconds(length)
    freq = np.interp(t / length, np.linspace(0, 1, len(points)), points)
    depth, rate = vibrato
    freq = freq * (1 + depth * np.sin(2 * np.pi * rate * t))
    phase = 2 * np.pi * np.cumsum(freq) / SR
    return (np.sin(phase) + overtone * np.sin(2 * phase)) * np.sin(np.pi * t / length) ** 0.8


def _song_thrush(rng):
    """A short motif sung two or three times, as thrushes do."""
    base = rng.uniform(2200, 3200)
    motif = [(chirp(base * rng.uniform(0.85, 1.35, 3), rng.uniform(0.07, 0.16)), rng.uniform(0.02, 0.07)) for _ in range(rng.integers(2, 5))]
    parts = []
    for _ in range(rng.integers(2, 4)):
        for sound, gap in motif:
            parts += [sound, np.zeros(int(gap * SR))]
        parts.append(np.zeros(int(0.16 * SR)))
    return np.concatenate(parts)


def _great_tit(rng):
    """The two-note "tea-cher" call."""
    high = rng.uniform(4200, 4800)
    pair = [chirp((high, high * 0.99), 0.11), np.zeros(int(0.03 * SR)), chirp((high * 0.78, high * 0.77), 0.14), np.zeros(int(0.06 * SR))]
    return np.concatenate(pair * int(rng.integers(3, 6))) * 0.7


def _wren(rng):
    """A fast falling trill."""
    top = rng.uniform(4800, 5600)
    notes = [chirp((top * (1 - 0.02 * i), top * (0.8 - 0.02 * i)), 0.045) * (0.5 + 0.05 * i) for i in range(12)]
    return np.concatenate([np.append(x, np.zeros(int(0.02 * SR))) for x in notes]) * 0.55


def _cuckoo(rng):
    return np.concatenate([chirp((690, 680), 0.17, overtone=0.05), np.zeros(int(0.12 * SR)), chirp((548, 540), 0.26, overtone=0.05)])


def birds_day():
    bed = Bed("birds_day", 26)
    rng = bed.rng
    breeze = bed.noise(bandpass(420, 0.5), lowpass(1800)) * bed.lfo(0.4, 1, 2, 7)
    leaves = bed.noise(bandpass(3800, 0.6)) * bed.lfo(0.1, 1, 3, 11)
    bed.near += 0.035 * breeze + 0.012 * leaves
    singers = [(_song_thrush, -0.6, 0.55, 5), (_great_tit, 0.5, 0.6, 4), (_wren, 0.1, 0.75, 3), (_song_thrush, 0.8, 0.85, 4), (_cuckoo, -0.3, 0.93, 3)]
    for sing, position, distance, times in singers:
        for i in range(times):  # Each bird keeps to its perch and its own rough rhythm.
            at = (i + rng.uniform(0.1, 0.8)) * bed.length / times
            bed.place(sing(rng) * rng.uniform(0.25, 0.4), at, position, distance)
    return bed.finish()


def crickets_night():
    bed = Bed("crickets_night", 24)
    rng = bed.rng
    bed.near += 0.03 * bed.noise(bandpass(300, 0.6), lowpass(1200)) * bed.lfo(0.4, 1)
    for index in range(6):
        pitch, rate = rng.uniform(3900, 4900), rng.uniform(1.7, 2.6)
        chirps = round(bed.length * rate)
        position, distance = rng.uniform(-0.9, 0.9), rng.uniform(0.4, 0.8)
        level = rng.uniform(0.03, 0.07)
        for i in range(chirps):
            if (i // 9 + index) % 4 == 0:  # Every singer takes breaks.
                continue
            pulses = np.concatenate([np.append(chirp((pitch * 1.01, pitch), 0.017, overtone=0.05), np.zeros(int(0.012 * SR))) for _ in range(3)])
            bed.place(pulses * level * rng.uniform(0.8, 1), i * bed.length / chirps + rng.uniform(0, 0.012), position, distance)
    for at in (5.2, 16.8):  # A tawny owl, far off.
        for offset, length, bend in ((0, 0.55, 0.96), (1.5, 0.18, 1), (1.85, 0.9, 0.94)):
            hoot = chirp((395, 410, 405, 400 * bend), length, (0.012, 9), overtone=0.08)
            bed.place(hoot * 0.16, at + offset, 0.6, 0.93)
    return bed.finish()


def wind_winter():
    bed = Bed("wind_winter", 28)
    gusts = bed.lfo(0, 1, 1, 6)
    bed.near += 0.10 * bed.noise(bandpass(160, 0.6)) * (0.4 + 0.6 * gusts)
    # Wind whistles as it quickens: narrow bands open one after another as each gust builds.
    for i, centre in enumerate((320, 430, 580, 780, 1050)):
        opening = np.exp(-(((gusts - 0.25 - 0.17 * i) / 0.22) ** 2))
        bed.near += (0.085 - 0.012 * i) * bed.noise(bandpass(centre, 5)) * opening * bed.lfo(0.5, 1, 3, 9)
    bed.near += 0.012 * bed.noise(bandpass(4500, 0.5)) * gusts**2
    return bed.finish()


def rain():
    bed = Bed("rain", 22)
    rng = bed.rng
    bed.near += 0.05 * bed.noise(bandpass(2600, 0.35), lowpass(7500)) * bed.lfo(0.8, 1)
    bed.near += 0.03 * bed.noise(bandpass(350, 0.6)) * bed.lfo(0.7, 1)
    # Drops on leaf, thatch and puddle.
    drops = [_drop(rng, rng.uniform(700, 2600)) for _ in range(24)]
    for _ in range(int(bed.length * 45)):
        level = 0.03 + 0.16 * rng.random() ** 5
        bed.place(drops[rng.integers(len(drops))] * level, rng.uniform(0, bed.length), rng.uniform(-1, 1), rng.uniform(0.1, 0.5))
    return bed.finish()


def _drop(rng, pitch):
    """One raindrop; the pitch rises as its bubble closes."""
    t = seconds(0.05)
    tone = np.sin(2 * np.pi * pitch * (t + 4 * t**2)) * np.exp(-t / rng.uniform(0.004, 0.011))
    return fade(tone + 0.3 * rng.standard_normal(len(t)) * np.exp(-t / 0.002), 0.0005, 0.01)


def waves():
    bed = Bed("waves", 27)
    axis = np.arange(bed.n) / bed.n
    bed.near += 0.035 * bed.noise(bandpass(140, 0.6)) * bed.lfo(0.6, 1)
    rush, hiss = bed.noise(bandpass(520, 0.5), lowpass(2200)), bed.noise(bandpass(3200, 0.5), lowpass(8000))
    for centre, size in ((0.14, 1.0), (0.39, 0.75), (0.63, 0.9), (0.87, 0.65)):
        since = ((axis - centre + 0.5) % 1 - 0.5) * bed.length
        swell = np.where(since < 0, np.exp(since / 1.1), np.exp(-since / 1.3))
        wash = np.where(since < 0, np.exp(since / 0.35), np.exp(-since / 2.0))  # Foam lingers and drains away.
        swell, wash = (dsp.smooth(np.tile(x, 3), 0.25 * SR)[bed.n : 2 * bed.n] for x in (swell, wash))
        bed.near += size * (0.11 * rush * swell + 0.035 * hiss * wash)
    return bed.finish()


_VOWELS = ((700, 1150), (500, 1700), (400, 2000), (450, 850), (350, 800))


def _murmur(rng):
    """A scrap of speech heard across a square: a voiced buzz through changing vowels, no real words."""
    pitch = rng.choice([115, 130, 190, 220]) * rng.uniform(0.92, 1.1)
    parts = []
    for i in range(rng.integers(3, 8)):
        length = rng.uniform(0.1, 0.24)
        throat = Voice(gentle=(1.3, 1), bright=(1.1, 1), attack=0.04, vibrato_cents=0, breath=0.08, glide=0.06)
        first, second = _VOWELS[rng.integers(len(_VOWELS))]
        lilt = pitch * (1.12 - 0.04 * i) * rng.uniform(0.95, 1.08)
        _, sound = throat.render([(0, length, lilt, 0.7)], rng)
        parts.append(apply(sound[0], bell(first, 12, 3), bell(second, 9, 4), lowpass(1100), highpass(180)))
    return np.concatenate(parts)


def _anvil(rng):
    t = seconds(0.5)
    modes = ((1730, 1, 0.12), (2890, 0.7, 0.09), (4350, 0.5, 0.05), (6100, 0.3, 0.03))
    return fade(sum(level * np.sin(2 * np.pi * hz * t) * np.exp(-t / life) for hz, level, life in modes), 0.001, 0.1)


def _hen(rng):
    clucks = []
    for i in range(rng.integers(3, 6)):
        t = seconds(0.07)
        buzz = np.sign(np.sin(2 * np.pi * np.cumsum(420 + 160 * np.sin(np.pi * t / 0.07)) / SR))
        clucks += [apply(buzz * np.sin(np.pi * t / 0.07) ** 2, bandpass(1300, 2)), np.zeros(int(rng.uniform(0.09, 0.25) * SR))]
    return np.concatenate(clucks)


def _hooves(rng):
    """A horse and cart passing: clip-clop pairs that swell and fade."""
    steps, count = np.zeros(int(5.5 * SR)), 20
    for i in range(count):
        t = seconds(0.09)
        pitch = (640, 520)[i % 2] * rng.uniform(0.96, 1.04)
        clop = (np.sin(2 * np.pi * pitch * t) + 0.4 * np.sin(2 * np.pi * pitch * 2.3 * t)) * np.exp(-t / 0.012)
        at = int((i * 0.25 + (i % 2) * 0.03 + rng.uniform(0, 0.012)) * SR)
        steps[at : at + len(t)] += fade(clop, 0.001, 0.02) * np.sin(np.pi * (i + 0.5) / count)
    return steps


def town_bustle():
    bed = Bed("town_bustle", 28, hall=1.1)
    rng = bed.rng
    bed.near += 0.02 * bed.noise(bandpass(350, 0.5), lowpass(1500)) * bed.lfo(0.6, 1)
    scraps = [_murmur(rng) for _ in range(26)]
    for _ in range(130):
        scrap = scraps[rng.integers(len(scraps))]
        bed.place(scrap * rng.uniform(0.05, 0.13), rng.uniform(0, bed.length), rng.uniform(-0.9, 0.9), rng.uniform(0.5, 0.9))
    for start in (3.0, 17.5):  # The smith works in steady bursts.
        for i in range(6):
            bed.place(_anvil(rng) * (0.05 if i % 3 else 0.075), start + i * 0.62 + rng.uniform(0, 0.03), 0.6, 0.85)
    bed.place(_hooves(rng) * 0.16, 9.5, -0.35, 0.5)
    for at, position in ((1.2, -0.7), (13.8, 0.3), (24.0, -0.5)):
        bed.place(_hen(rng) * 0.14, at, position, 0.55)
    for i in range(2):
        bed.place(CHURCH_BELL.render(293.7, 4, 0.5, rng) * 0.05, 20.5 + 2.2 * i, 0.2, 0.95)
    return bed.finish()


AMBIENCES = {f.__name__: f for f in (birds_day, crickets_night, wind_winter, rain, waves, town_bustle)}
