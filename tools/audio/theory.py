"""Music theory: modes, a small notation for melodies, chords, voice leading and correctness checks.

Melodies are written in scale degrees, so the same tune can be moved to another key or mode:

    1:1 5:1.5 6:.5 | 1':3      degree:beats, `'` up an octave, `,` down, `~` grace note, `r` rest
"""

from dataclasses import dataclass
from itertools import combinations, product

MODES = {
    "dorian": (0, 2, 3, 5, 7, 9, 10),
    "mixolydian": (0, 2, 4, 5, 7, 9, 10),
    "aeolian": (0, 2, 3, 5, 7, 8, 10),
}
NAMES = ("C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B")


@dataclass(frozen=True)
class Note:
    beat: float
    beats: float
    pitch: int  # MIDI number
    velocity: float = 0.7

    @property
    def end(self):
        return self.beat + self.beats


def midi(name):
    """`D4` -> 62."""
    return NAMES.index(name[:-1]) + 12 * (int(name[-1]) + 1)


def hertz(pitch):
    return 440.0 * 2 ** ((pitch - 69) / 12)


@dataclass(frozen=True)
class Key:
    tonic: int  # MIDI number of degree 1
    mode: str

    def degree(self, number):
        """Pitch of a 1-based scale degree; 8 is the tonic an octave up, 0 is the seventh below."""
        octave, step = divmod(number - 1, 7)
        return self.tonic + 12 * octave + MODES[self.mode][step]

    @property
    def scale(self):
        return {(self.tonic + step) % 12 for step in MODES[self.mode]}

    def chord(self, root):
        """Pitch classes (root, third, fifth) of the triad on a scale degree."""
        triad = tuple(self.degree(root + step) % 12 for step in (0, 2, 4))
        assert (triad[2] - triad[0]) % 12 == 7, f"degree {root} of {self.mode} has no perfect fifth"
        return triad

    def step_from(self, pitch, steps):
        """The scale note `steps` scale steps away from a scale note."""
        index = MODES[self.mode].index((pitch - self.tonic) % 12)
        octave = (pitch - self.tonic) // 12
        return self.degree(octave * 7 + index + 1 + steps)


def parse_melody(text, key, beats_per_bar, start=0.0, velocity=0.75):
    """Read the notation above into notes, checking that every bar is full."""
    notes, beat = [], start
    for number, bar in enumerate(text.split("|"), 1):
        filled = 0.0
        for token in bar.split():
            name, length = token.split(":")
            length = float(length)
            if name[0] != "r":
                degree = int(name[0]) + 7 * (name.count("'") - name.count(","))
                pitch = key.degree(degree)
                if "~" in name:  # A quick upper neighbour, squeezed in just before the beat.
                    notes.append(Note(beat + filled - 0.14, 0.14, key.step_from(pitch, 1), velocity * 0.6))
                notes.append(Note(beat + filled, length, pitch, velocity))
            filled += length
        assert abs(filled - beats_per_bar) < 1e-6, f"bar {number} of {text!r} has {filled} beats"
        beat += beats_per_bar
    return notes


# --- Harmony ---------------------------------------------------------------------------------------


def _pitches(classes, low, high):
    return [p for p in range(low, high + 1) if p % 12 in classes]


def lead_voices(chords, low, high, voices=3):
    """Voice a progression: complete chords, small moves, contrary motion preferred over parallels.

    A shortest-path search over all voicings; the last chord also leads back to the first so loops join.
    """
    layers = []
    for chord in chords:
        options = [
            v
            for v in combinations(_pitches(chord, low, high), voices)
            if len({p % 12 for p in v}) == min(3, voices) and v[-1] - v[0] <= 19 and min(b - a for a, b in zip(v, v[1:])) >= 3
        ]
        layers.append(options)
    centre = (low + high) / 2
    best = {v: (abs(sum(v) / voices - centre) * 0.5, (v,)) for v in layers[0]}
    for options in layers[1:]:
        step = {}
        for v in options:
            drift = abs(sum(v) / voices - centre) * 0.3
            step[v] = min((cost + _move_cost(u, v) + drift, path + (v,)) for u, (cost, path) in best.items())
        best = step
    return min((cost + 0.5 * _move_cost(path[-1], path[0]), path) for cost, path in best.values())[1]


def _move_cost(a, b):
    cost = sum(abs(x - y) + 0.15 * (x - y) ** 2 for x, y in zip(a, b))
    return cost + 12 * len(parallels(a, b))


def parallels(a, b):
    """Voice pairs that move in parallel perfect fifths or octaves between two voicings."""
    pairs = combinations(range(len(a)), 2)
    return [(i, j) for i, j in pairs if a[i] != b[i] and (a[j] - a[i]) % 12 in (0, 7) and a[j] - a[i] == b[j] - b[i]]


def bass_line(chords, low):
    """Chord roots in the octave above `low`, picking the octave nearest the previous note."""
    line = []
    for root, _, _ in chords:
        options = _pitches({root}, low, low + 14)
        line.append(min(options, key=lambda p: abs(p - (line[-1] if line else low + 5))))
    return line


def harmony_below(notes, chord_at, key):
    """A second voice under a melody: thirds and sixths, falling on chord tones when the melody does."""
    out = []
    for note in notes:
        chord = chord_at(note.beat)
        if note.pitch % 12 in chord:
            pitch = next(p for p in range(note.pitch - 3, 0, -1) if p % 12 in chord and note.pitch - p != 6)
        else:
            pitch = key.step_from(note.pitch, -2)
        out.append(Note(note.beat, note.beats, pitch, note.velocity * 0.8))
    return out


# --- Checks ----------------------------------------------------------------------------------------


def check_in_key(notes, key, where):
    for note in notes:
        assert note.pitch % 12 in key.scale, f"{where}: {NAMES[note.pitch % 12]} at beat {note.beat} is outside the key"


def check_strong_beats(voices, chord_at, beats, where):
    """On every strong beat all sounding voices must be chord tones with no semitone or tritone rub."""
    checked = 0
    for beat in beats:
        chord = chord_at(beat)
        sounding = [n.pitch for n in voices if n.beat <= beat + 1e-6 < n.end]
        for pitch in sounding:
            assert pitch % 12 in chord, f"{where}: {NAMES[pitch % 12]} clashes with the chord at beat {beat}"
        for a, b in product(sounding, sounding):
            assert (a - b) % 12 not in (1, 6), f"{where}: harsh interval at beat {beat}"
        checked += bool(sounding)
    return checked


def check_long_notes(notes, chord_at, where):
    """Held melody notes belong to the chord unless they pass by step to or from a neighbour."""
    ordered = sorted((n for n in notes if n.beats >= 0.25), key=lambda n: n.beat)
    for i, note in enumerate(ordered):
        if note.beats < 1 or note.pitch % 12 in chord_at(note.beat):
            continue
        neighbours = ordered[max(i - 1, 0) : i] + ordered[i + 1 : i + 2]
        steps = [abs(note.pitch - other.pitch) for other in neighbours]
        assert note.beats <= 1 and min(steps) <= 2, f"{where}: unresolved dissonance at beat {note.beat}"
