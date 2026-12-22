"""The band: plucked strings, blown and bowed voices, bells and drums, all built from physics-inspired maths.

Struck and plucked instruments render one note at a time. Winds, bows, brass and choir (`Voice`) render a
whole phrase in one go, so pitch glides and breath flow from note to note as they would for a player.
"""

from dataclasses import dataclass, field

import numpy as np

from dsp import SR, apply, bandpass, bell, fade, fast_len, highpass, high_shelf, lowpass, seconds, smooth

# --- Plucked strings -------------------------------------------------------------------------------


@dataclass(frozen=True)
class String:
    """A Karplus-Strong string.

    The classic algorithm recirculates a burst of noise through a delay line and a gentle filter. Here
    that loop is solved in the frequency domain, which gives exact tuning and any loop filter we like.
    """

    ring: float  # Seconds for middle C to fall by 60 dB.
    treble_life: float  # Frequency at which partials die twice as fast as the fundamental.
    position: float  # Where the string is plucked, as a fraction of its length.
    brightness: float  # Corner of the pluck's own spectrum at full velocity, in Hz.
    detune: float = 1.5  # Cents between the paired strings; their slow beating gives warmth.
    stiffness: float = 0.00008
    grit: float = 0.25  # Irregularity of the pluck, so no two notes are identical.
    body: tuple = ()
    knock: float = 0.0  # Level of the finger or hammer noise.
    release: float = 0.35  # Seconds the string takes to stop once the note is over.

    def render(self, freq, length, velocity, rng):
        ring = self.ring * (262 / freq) ** 0.55
        sounding = min(length + self.release, ring, 5.5)
        n = int(sounding * SR)
        size = fast_len(int(n * 1.15) + 2048)
        f = np.fft.rfftfreq(size, 1 / SR)

        # Evaluating slightly outside the unit circle makes the FFT's wrap-around negligible.
        damping = np.log(1e4) / size
        corner = self.brightness * (0.35 + 0.65 * velocity) * (freq / 262) ** 0.25
        spectrum = np.zeros(len(f), complex)
        for cents, level in ((0.0, 1.0), (self.detune, 0.8)):
            tuned = freq * 2 ** (cents / 1200)
            partial = self._partial(f / tuned)
            period = SR / tuned
            life = ring / (1 + (f / self.treble_life) ** 1.3)
            loop = np.exp(-6.91 * period / (SR * life) - damping * period - 2j * np.pi * partial)
            comb = 1 - np.exp(-2j * np.pi * partial * self.position)
            spectrum += level * comb / (1 - loop)
        roughness = smooth(rng.standard_normal(len(f)), size // 400)
        roughness *= self.grit / max(roughness.std(), 1e-9)
        # Scattered phases spread the pluck over a few milliseconds: rounder than a bare impulse train.
        scatter = smooth(rng.standard_normal(len(f)), size // 150)
        scatter *= 1.6 / max(scatter.std(), 1e-9)
        spectrum *= np.exp(roughness + 1j * scatter) * lowpass(corner, 0.6)(f) * highpass(55)(f)
        for response in self.body:
            spectrum *= response(f)
        spectrum *= np.exp(-2j * np.pi * f * 0.004)
        tone = np.fft.irfft(spectrum, size)[:n] * np.exp(damping * np.arange(n))
        tone /= np.sqrt(np.mean(tone[: SR // 4] ** 2))
        if self.knock:
            t = seconds(0.03)
            thud = apply(rng.standard_normal(len(t)) * np.exp(-t / 0.005), bandpass(min(freq * 3, 2500), 0.8))
            tone[: len(t)] += self.knock * thud / np.abs(thud).max()
        return fade(tone * velocity, 0.0008, min(self.release, sounding / 2))

    def _partial(self, ratio):
        """Partial number at a frequency ratio; stiffness stretches the upper partials sharp."""
        b = self.stiffness
        return np.sqrt((np.sqrt(1 + 4 * b * ratio**2) - 1) / (2 * b))


_WOOD = (bell(110, 4, 2), bell(230, 3, 2.5), bell(480, 2, 2), high_shelf(4000, -5))
HARP = String(ring=4.2, treble_life=2100, position=0.42, brightness=2300, body=(bell(200, 3, 1.2), high_shelf(5000, -6)), knock=0.12, release=0.5)
LUTE = String(ring=2.6, treble_life=1900, position=0.16, brightness=2800, detune=2.5, body=_WOOD, knock=0.3)
BASS_LUTE = String(ring=3.4, treble_life=900, position=0.24, brightness=1300, detune=0.8, body=_WOOD, knock=0.18)
DULCIMER = String(ring=3.0, treble_life=3800, position=0.11, brightness=3600, detune=4.0, stiffness=0.0002, grit=0.35, body=(bell(330, 2, 1.5), high_shelf(6500, -6)), knock=0.35, release=0.4)

# --- Sustained voices ------------------------------------------------------------------------------


@dataclass(frozen=True)
class Voice:
    """A wind, bow, brass or choir part, drawn from a pair of wavetables: one gentle, one bright."""

    gentle: tuple  # (slope, even-harmonic level): harmonic k has amplitude 1 / k**slope.
    bright: tuple
    attack: float
    vibrato_cents: float
    vibrato_hz: float = 5.0
    breath: float = 0.0
    breath_band: tuple = (3.0, 0.6)  # Centre as a multiple of the pitch, and Q.
    chiff: float = 0.0
    glide: float = 0.03
    tongue: float = 0.5  # How much of the sound survives between two slurred notes.
    swell: float = 0.15  # How much a long note blooms in the middle.
    ensemble: tuple = ((0.0, 0.0),)  # (cents, pan) for each player.
    body: tuple = field(default=())

    def render(self, phrase, rng):
        """Render `[(start, length, hz, velocity)]`, times in seconds. Returns (lead-in seconds, stereo)."""
        lead = self.attack / 2 + 0.02
        end = max(start + length for start, length, _, _ in phrase)
        n = int((lead + end + self.attack + 0.05) * SR)
        out = np.zeros((2, n))
        for cents, position in self.ensemble:
            shift = rng.uniform(0, 0.02) if len(self.ensemble) > 1 else 0.0
            mono = self._player(phrase, lead + shift, n, 2 ** (cents / 1200), rng)
            angle = (position + 1) * np.pi / 4
            out[0] += mono * np.cos(angle)
            out[1] += mono * np.sin(angle)
        return lead, apply(out / np.sqrt(len(self.ensemble)), highpass(45), *self.body)

    def _player(self, phrase, lead, n, tuning, rng):
        rate = SR / 64  # Pitch and loudness are drawn at a lower rate, then interpolated.
        points = n // 64 + 2
        pitch = np.full(points, np.log2(phrase[0][2] * tuning))
        level, shake, puff = np.zeros(points), np.zeros(points), np.zeros(points)
        for i, (start, length, hz, velocity) in enumerate(phrase):
            a = int((lead + start) * rate)
            b = max(int((lead + start + length) * rate), a + 2)
            x = np.linspace(0, 1, b - a)
            pitch[a:] = np.log2(hz * tuning)
            bloom = min(length / 1.2, 1) * self.swell
            level[a:b] = velocity * (1 - bloom + bloom * np.sin(np.pi * x**0.8) ** 0.7)
            if i:
                level[a : a + max(int(0.02 * rate), 1)] *= self.tongue
            shake[a:b] = np.clip((x * length - 0.18) / 0.5, 0, 1)
            puff[a : a + int(0.035 * rate)] = velocity
        level = smooth(level, self.attack * rate)
        drift = smooth(rng.standard_normal(points), rate * 0.5)
        drift /= drift.std() + 1e-9
        wobble = np.sin(2 * np.pi * np.cumsum(self.vibrato_hz * (1 + 0.05 * drift)) / rate + rng.uniform(0, 6.28))
        shake = smooth(shake, 0.2 * rate) * wobble
        pitch = smooth(pitch, self.glide * rate) + (self.vibrato_cents * shake + 2.0 * drift) / 1200
        level = level * (1 + 0.004 * self.vibrato_cents * shake + 0.02 * drift)

        axis, grid = np.arange(n), np.arange(points) * 64
        freq = np.interp(axis, grid, 2**pitch)
        amp = np.maximum(np.interp(axis, grid, level), 0)
        phase = np.cumsum(freq) / SR + rng.uniform()
        pitches = [hz for _, _, hz, _ in phrase]
        harmonics = int(max(1, min(11000 / np.median(pitches), 19000 / max(pitches))))
        blend = np.clip(amp, 0, 1)
        tone = _wavetable(self.gentle, harmonics, phase) * (1 - blend) + _wavetable(self.bright, harmonics, phase) * blend
        tone *= amp
        if self.breath or self.chiff:
            centre, q = self.breath_band
            air = apply(rng.standard_normal(n), bandpass(np.median(pitches) * centre, q))
            air /= air.std()
            tone += air * (self.breath * amp + self.chiff * np.interp(axis, grid, smooth(puff, 0.02 * rate)))
        return tone


def _wavetable(shape, harmonics, phase, size=2048):
    """Read a band-limited waveform of unit loudness at `phase` (in cycles)."""
    slope, even = shape
    k = np.arange(1, harmonics + 1)
    amps = k ** -float(slope) * np.where(k % 2 == 0, even, 1.0)
    spectrum = np.zeros(size // 2 + 1, complex)
    spectrum[1 : harmonics + 1] = amps * np.exp(1j * 0.7 * k**1.5)
    table = np.fft.irfft(spectrum, size)
    table = np.append(table, table[0]) / table.std()
    position = (phase % 1.0) * size
    index = position.astype(int)
    return table[index] + (position - index) * (table[index + 1] - table[index])


_SECTION = ((-6, -0.7), (5, 0.7), (1, -0.2), (-3, 0.35))
FLUTE = Voice(gentle=(2.6, 0.7), bright=(1.9, 0.8), attack=0.07, vibrato_cents=16, vibrato_hz=4.9, breath=0.05, chiff=0.12, tongue=0.55, body=(lowpass(5200),))
RECORDER = Voice(gentle=(3.0, 0.25), bright=(2.2, 0.35), attack=0.045, vibrato_cents=9, vibrato_hz=5.3, breath=0.035, chiff=0.16, tongue=0.3, body=(lowpass(6000),))
FIDDLE = Voice(gentle=(1.7, 1), bright=(1.25, 1), attack=0.09, vibrato_cents=17, vibrato_hz=5.4, breath=0.02, breath_band=(5, 0.5), glide=0.05, tongue=0.6, ensemble=((0, -0.1), (4, 0.15)), body=(bell(280, 3, 2), bell(520, 2, 2), bell(1500, -4, 1), lowpass(3800)))
STRINGS = Voice(gentle=(1.8, 1), bright=(1.35, 1), attack=0.38, vibrato_cents=11, tongue=0.8, glide=0.05, swell=0.3, ensemble=_SECTION, body=(bell(300, 2, 1.5), lowpass(2600), lowpass(6000)))
LOW_STRINGS = Voice(gentle=(1.6, 1), bright=(1.15, 1), attack=0.12, vibrato_cents=8, tongue=0.6, swell=0.2, ensemble=_SECTION, body=(bell(180, 2, 1.5), lowpass(1900)))
SPICCATO = Voice(gentle=(1.5, 1), bright=(1.1, 1), attack=0.05, vibrato_cents=0, breath=0.04, breath_band=(6, 0.5), tongue=0.0, swell=0.0, ensemble=_SECTION[:3], body=(bell(200, 2, 1.5), lowpass(2300)))
HORN = Voice(gentle=(2.3, 1), bright=(1.1, 1), attack=0.11, vibrato_cents=5, tongue=0.45, swell=0.25, glide=0.035, ensemble=((-4, -0.4), (4, 0.4), (0, 0)), body=(bell(420, 3, 1.2), lowpass(2400)))
CHOIR = Voice(gentle=(1.5, 1), bright=(1.2, 1), attack=0.45, vibrato_cents=14, vibrato_hz=5.1, breath=0.05, breath_band=(6, 0.4), tongue=0.75, swell=0.3, glide=0.08, ensemble=_SECTION, body=(bell(620, 9, 3), bell(1050, 6, 4), bell(2700, 3, 4), high_shelf(1300, -14)))
DRONE = Voice(gentle=(1.7, 0.7), bright=(1.4, 0.8), attack=0.9, vibrato_cents=3, vibrato_hz=0.4, tongue=1.0, swell=0.2, ensemble=((-3, -0.4), (3, 0.4)), body=(bell(300, 3, 1), lowpass(1100)))

# --- Bells and bars --------------------------------------------------------------------------------


@dataclass(frozen=True)
class Chime:
    """Struck metal: a few decaying partials. `partials` holds (ratio, level, life)."""

    partials: tuple
    ring: float
    strike: float = 0.1

    def render(self, freq, length, velocity, rng):
        ring = self.ring * (880 / freq) ** 0.4
        t = seconds(min(ring, 6.0))
        tone = np.zeros(len(t))
        for ratio, level, life in self.partials:
            if freq * ratio > 16000:
                continue
            level = level * velocity ** (0.3 * np.log2(max(ratio, 1)))  # Soft strikes sound mellower.
            wave = np.sin(2 * np.pi * freq * ratio * t + rng.uniform(0, 6.28))
            wave += 0.5 * np.sin(2 * np.pi * (freq * ratio + 0.7) * t + rng.uniform(0, 6.28))
            tone += level * wave * np.exp(-6.91 * t / (ring * life))
        click = apply(rng.standard_normal(len(t)) * np.exp(-t / 0.003), bandpass(min(freq * 4, 6000), 0.8))
        tone += self.strike * click / np.abs(click).max()
        tone /= np.sqrt(np.mean(tone[: SR // 4] ** 2))
        return fade(tone * velocity, 0.0015, 0.2)


HANDBELL = Chime(((1, 1, 1), (2, 0.18, 0.6), (3.0, 0.32, 0.45), (5.4, 0.07, 0.2)), ring=3.6)
CELESTA = Chime(((1, 1, 1), (4.0, 0.16, 0.3), (10.1, 0.03, 0.08)), ring=1.8, strike=0.06)
CHURCH_BELL = Chime(((0.5, 0.6, 1.5), (1, 1, 1), (1.2, 0.35, 0.6), (1.5, 0.3, 0.55), (2, 0.8, 0.6), (3, 0.3, 0.35), (4.1, 0.2, 0.25)), ring=5.0, strike=0.15)

# --- Drums -----------------------------------------------------------------------------------------

_MEMBRANE = ((1, 1, 1), (1.59, 0.6, 0.6), (2.14, 0.4, 0.45), (2.65, 0.25, 0.35), (3.16, 0.18, 0.3))


@dataclass(frozen=True)
class Drum:
    """A skin: the modes of a circular membrane that start sharp and settle, plus the slap of the stroke."""

    pitch: float
    ring: float
    slap: float
    slap_band: float

    def render(self, stroke, velocity, rng):
        tone_level, slap_level, life = {"D": (1, 0.35, 1), "t": (0.35, 1, 0.4), "g": (0.4, 0.4, 0.5)}[stroke]
        velocity = velocity * (0.35 if stroke == "g" else 1.0)
        t = seconds(self.ring * 1.3)
        tone = np.zeros(len(t))
        bend = 1 + 0.12 * velocity * np.exp(-t / 0.035)
        for ratio, level, decay in _MEMBRANE:
            hz = self.pitch * ratio * rng.uniform(0.99, 1.01) * (1.0 if stroke == "D" else 1.5)
            tone += level * np.sin(2 * np.pi * np.cumsum(hz * bend) / SR) * np.exp(-6.91 * t / (self.ring * decay * life))
        slap = apply(rng.standard_normal(len(t)) * np.exp(-t / 0.012), bandpass(self.slap_band, 0.8), lowpass(6000))
        slap /= np.abs(slap).max()
        return fade((tone * tone_level * 0.5 + slap * self.slap * slap_level) * velocity, 0.001, 0.08)


FRAME_DRUM = Drum(pitch=88, ring=0.55, slap=0.28, slap_band=1300)
WAR_DRUM = Drum(pitch=58, ring=1.0, slap=0.4, slap_band=700)
FIELD_DRUM = Drum(pitch=150, ring=0.28, slap=0.9, slap_band=2100)


class Jingles:
    """Tambourine: a cluster of small high modes, struck slightly apart."""

    def render(self, stroke, velocity, rng):
        t = seconds(0.22)
        tone = np.zeros(len(t))
        for _ in range(14):
            onset = int(rng.uniform(0, 0.012) * SR)
            wave = np.sin(2 * np.pi * rng.uniform(4200, 9500) * t) * np.exp(-t / rng.uniform(0.02, 0.05))
            tone[onset:] += wave[: len(t) - onset] * rng.uniform(0.4, 1)
        tone += 1.2 * apply(rng.standard_normal(len(t)) * np.exp(-t / 0.02), bandpass(6500, 1))
        return fade(tone * velocity * (0.5 if stroke != "D" else 1) * 0.15, 0.002, 0.04)


JINGLES = Jingles()
