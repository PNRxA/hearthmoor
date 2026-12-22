"""Turning compositions into sound.

A `Song` holds sections (eight bars or so of chords) and parts (an instrument plus its notes). Notes are
plain data, so `Song.check` can prove the harmony is right before `Song.render` makes any sound.
"""

from dataclasses import dataclass, field, replace

import numpy as np

import dsp
from dsp import SR
from instruments import Voice
from theory import (
    Key,
    Note,
    bass_line,
    check_in_key,
    check_long_notes,
    check_strong_beats,
    harmony_below,
    hertz,
    lead_voices,
    midi,
    parse_melody,
)


@dataclass
class Part:
    """One instrument's notes and its place in the mix. `level` is the loudness of the stem in LUFS."""

    name: str
    instrument: object
    level: float
    pan: float = 0.0
    reverb: float = 0.3
    role: str = "harmony"  # melody, harmony, drone or drums
    notes: list = field(default_factory=list)


@dataclass(frozen=True)
class Section:
    start: int  # First bar.
    chords: tuple  # One (root, third, fifth) per bar, as pitch classes.
    dynamics: float


class Song:
    def __init__(self, name, tonic, mode, bpm, beats=3, loop=True, rubato=0.05, hall=1.8, lufs=-18.0, tail=0.0):
        self.name = name
        self.key = Key(midi(tonic), mode)
        self.bpm, self.beats, self.loop = bpm, beats, loop
        self.rubato, self.hall, self.lufs, self.tail = rubato, hall, lufs, tail
        self.sections, self.parts = [], []
        self.rng = dsp.rng_for("song " + name)

    # --- Writing ---

    @property
    def bars(self):
        return sum(len(s.chords) for s in self.sections)

    def section(self, chords, dynamics=1.0):
        """Append a section; `chords` is a string of scale degrees, one per bar."""
        section = Section(self.bars, tuple(self.key.chord(int(c)) for c in chords.split()), dynamics)
        self.sections.append(section)
        return section

    def part(self, name, instrument, level, **mix):
        self.parts.append(Part(name, instrument, level, **mix))
        return self.parts[-1]

    def chord_at(self, beat):
        bar = int((beat + 1e-6) // self.beats) % self.bars
        return next(s.chords[bar - s.start] for s in self.sections if s.start <= bar < s.start + len(s.chords))

    def melody(self, section, part, text, octave=0, velocity=0.75):
        """Write a tune in degree notation; returns its notes so other parts can follow it."""
        notes = parse_melody(text, self.key, self.beats, section.start * self.beats, velocity * section.dynamics)
        assert len(text.split("|")) == len(section.chords), f"{self.name}: melody and chords differ in length"
        notes = [replace(n, pitch=n.pitch + 12 * octave) for n in notes]
        part.notes += self._phrased(notes, section)
        return notes

    def second_voice(self, part, notes, velocity=1.0):
        """Harmonise a melody a third or sixth below."""
        main = [n for n in notes if n.beats >= 0.25]
        part.notes += [replace(n, velocity=n.velocity * velocity) for n in harmony_below(main, self.chord_at, self.key)]

    def pads(self, section, part, low="A3", high="A5", velocity=0.6, voices=3):
        """Sustained chords; a note shared by neighbouring chords is held rather than struck again."""
        voicings = lead_voices(section.chords, midi(low), midi(high), voices)
        for line in zip(*voicings):
            bar = 0
            while bar < len(line):
                held = 1
                while bar + held < len(line) and line[bar + held] == line[bar] and held < 4:
                    held += 1
                start = (section.start + bar) * self.beats
                part.notes.append(Note(start, held * self.beats, line[bar], velocity * section.dynamics))
                bar += held

    def bass(self, section, part, rhythm, low="D2", velocity=0.7):
        """Bass notes from a rhythm such as `R:2 5:1`, where R is the root, 5 the fifth, 8 the octave."""
        for bar, (chord, root) in enumerate(zip(section.chords, bass_line(section.chords, midi(low)))):
            beat = (section.start + bar) * self.beats
            for token in rhythm.split():
                name, length = token.split(":")
                if name != "r":
                    pitch = root + {"R": 0, "5": 7, "8": 12, "3": (chord[1] - chord[0]) % 12}[name]
                    accent = 1.0 if beat % self.beats == 0 else 0.8
                    part.notes.append(Note(beat, float(length), pitch, velocity * section.dynamics * accent))
                beat += float(length)

    def arpeggio(self, section, part, pattern, step=0.5, low="D2", voicing=("A3", "A4"), velocity=0.6, ring=3.0):
        """Broken chords. The pattern picks tones per step: 0 bass, 1-3 the voicing upwards, 4-6 the same an octave up.

        Strings ring for up to `ring` beats, but are damped at a chord change that they do not belong to.
        """
        voicings = lead_voices(section.chords, midi(voicing[0]), midi(voicing[1]))
        roots = bass_line(section.chords, midi(low))
        patterns = [p.split() for p in pattern.split("|")]
        for bar, (voices, root) in enumerate(zip(voicings, roots)):
            tones = (root, *voices, *(v + 12 for v in voices))
            following = section.chords[bar + 1] if bar + 1 < len(voicings) else ()
            bar_end = (section.start + bar + 1) * self.beats
            for i, token in enumerate(patterns[bar % len(patterns)]):
                if token == ".":
                    continue
                beat = (section.start + bar) * self.beats + i * step
                accent = 1.0 if i == 0 else 0.86 if (i * step) % 1 == 0 else 0.72
                for index in token:  # Several digits are struck together.
                    pitch = tones[int(index)]
                    length = ring if pitch % 12 in following else min(ring, bar_end - beat)
                    part.notes.append(Note(beat, length, pitch, velocity * section.dynamics * accent))

    def drone(self, section, part, degrees=(1, 5), octave=-1, velocity=0.6):
        beat, length = section.start * self.beats, len(section.chords) * self.beats
        for degree in degrees:
            part.notes.append(Note(beat, length, self.key.degree(degree) + 12 * octave, velocity * section.dynamics))

    def drums(self, section, part, pattern, step=0.5, velocity=0.75):
        """Strokes per step: D deep, t rim, g ghost, `.` rest; `|` separates bars that alternate."""
        bars = [p.strip() for p in pattern.split("|")]
        for bar in range(len(section.chords)):
            for i, stroke in enumerate(bars[bar % len(bars)]):
                if stroke != ".":
                    accent = 1.0 if i == 0 else 0.82
                    beat = (section.start + bar) * self.beats + i * step
                    part.notes.append((beat, stroke, velocity * accent * section.dynamics))

    def run(self, part, start, degrees, step, velocity=0.5):
        """A quick scale or glissando, growing as it goes."""
        for i, degree in enumerate(degrees):
            level = velocity * (0.5 + 0.5 * i / len(degrees))
            part.notes.append(Note(start + i * step, step * 2, self.key.degree(degree), level))

    def _phrased(self, notes, section):
        """Shape four-bar phrases: grow to the middle, relax at the end, lean on the downbeat."""
        shaped = []
        for note in notes:
            place = (note.beat / self.beats - section.start) % 4 / 4
            lean = 1.06 if note.beat % self.beats == 0 else 1.0
            shaped.append(replace(note, velocity=note.velocity * lean * (0.9 + 0.16 * np.sin(np.pi * place**0.8))))
        return shaped

    # --- Proof-reading ---

    def check(self):
        """Assert that the piece is in key and consonant. Returns the number of strong beats checked."""
        pitched = [p for p in self.parts if p.role != "drums"]
        for part in pitched:
            check_in_key(part.notes, self.key, f"{self.name}/{part.name}")
        for part in (p for p in pitched if p.role == "melody"):
            check_long_notes(part.notes, self.chord_at, f"{self.name}/{part.name}")
        # Drones are left out: standing still under moving chords is the point of a drone.
        voices = [n for p in pitched if p.role != "drone" for n in p.notes if n.beats >= 0.25]
        strong = [b for b in range(self.bars * self.beats) if b % self.beats == 0 or (self.beats == 4 and b % 4 == 2)]
        return check_strong_beats(voices, self.chord_at, strong, self.name)

    # --- Rendering ---

    def _clock(self):
        """Beat -> seconds, easing off slightly at the end of each section, and the length in samples."""
        steps = np.arange(0, self.bars * self.beats + 1e-9, 0.25)
        pace = np.ones(len(steps))
        for s in self.sections:
            last = (s.start + len(s.chords)) * self.beats
            pace += self.rubato * 3 * np.exp(-((steps - last + 0.5) ** 2) / 1.5) * (steps < last)
        times = np.concatenate([[0], np.cumsum(pace[:-1])]) * 0.25 * 60 / self.bpm
        length = int(times[-1] * SR)
        if self.loop:  # Round to an FFT-friendly length by a tempo change far too small to hear.
            rounded = dsp.fast_len(length)
            times, length = times * rounded / length, rounded
        end = self.bars * self.beats
        turn = times[-1]
        clock = lambda beat: np.interp(beat % end, steps, times) + (beat // end) * turn
        return (clock if self.loop else lambda beat: np.interp(beat, steps, times) + min(beat, 0) * 60 / self.bpm), length

    def render(self):
        clock, length = self._clock()
        total = length if self.loop else length + int(self.tail * SR)
        dry, wet = np.zeros((2, total)), np.zeros((2, total))
        for part in self.parts:
            stem = self._stem(part, clock, total)
            stem *= dsp.db(part.level - dsp.loudness(stem))
            dry += stem
            wet += stem * part.reverb
        impulse = dsp.hall_impulse(self.name, self.hall)
        out = dry + dsp.convolve(wet, impulse, self.loop)
        out = dsp.master(out, self.lufs, self.loop)
        return out if self.loop else dsp.fade(out, 0.002, min(self.tail, 1.5))

    def _stem(self, part, clock, total):
        stem = np.zeros((2, total))
        rng = dsp.rng_for(f"{self.name}/{part.name}")
        late = lambda spread: float(np.clip(rng.normal(0, spread), -2 * spread, 2 * spread))
        put = lambda x, at: dsp.mix_into(stem, x, int(round(at * SR)), self.loop)
        if part.role == "drums":
            for beat, stroke, velocity in part.notes:
                hit = part.instrument.render(stroke, velocity * rng.uniform(0.88, 1.08), rng)
                put(dsp.pan(hit, part.pan), clock(beat) + late(0.005) + 0.004)
        elif isinstance(part.instrument, Voice):
            for phrase in self._phrases(part.notes, clock, late):
                start = phrase[0][0]
                local = [(at - start, length, hz, velocity) for at, length, hz, velocity in phrase]
                lead, sound = part.instrument.render(local, rng)
                left, right = np.minimum(1, [1 - part.pan, 1 + part.pan])
                put(sound * np.array([[left], [right]]), start - lead)
        else:
            cache = {}  # A few takes of each note are enough to avoid the machine-gun effect.
            for note in part.notes:
                velocity = float(np.clip(note.velocity * rng.uniform(0.9, 1.08), 0.05, 1))
                length = clock(note.end) - clock(note.beat)
                take = (note.pitch, round(velocity * 6), round(length * 5), int(rng.integers(2)))
                if take not in cache:
                    cache[take] = part.instrument.render(hertz(note.pitch), length, max(take[1], 1) / 6, rng)
                put(dsp.pan(cache[take], part.pan + (note.pitch - 62) * 0.008), clock(note.beat) + late(0.007) + 0.005)
        return stem

    def _phrases(self, notes, clock, late):
        """Split a part into single lines, then into phrases separated by rests."""
        lines = []
        for note in sorted(notes, key=lambda n: (n.beat, n.pitch)):
            free = [line for line in lines if line[-1].end <= note.beat + 0.15]
            if free:  # Join the line whose last note is closest, as a singer would.
                min(free, key=lambda line: (line[-1].end < note.beat - 0.01, abs(line[-1].pitch - note.pitch))).append(note)
            else:
                lines.append([note])
        for line in lines:
            phrase, previous = [], None
            for note in line:
                at = clock(note.beat) + late(0.006)
                timed = (at, clock(note.end) - clock(note.beat), hertz(note.pitch), min(note.velocity, 1.0))
                if previous is not None and note.beat - previous > 0.05:
                    yield phrase
                    phrase = []
                phrase.append(timed)
                previous = note.end
            yield phrase
