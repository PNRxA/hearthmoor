"""Finds where a recorded piece can jump back to an earlier beat unnoticed, and crossfades it there."""

import numpy as np

from dsp import SR

HOP = 512
RATE = SR / HOP


def features(x):
    """Per frame: 12 pitch classes, 24 log-spaced band levels (each block unit length), and onset strength."""
    mono = np.pad(x.mean(axis=0), (2048, 2048))
    frames = np.lib.stride_tricks.sliding_window_view(mono, 4096)[::HOP] * np.hanning(4096)
    power = np.abs(np.fft.rfft(frames, axis=1)) ** 2
    f = np.fft.rfftfreq(4096, 1 / SR)
    chroma = np.zeros((len(power), 12))
    use = (f > 80) & (f < 4000)
    classes = np.round(12 * np.log2(f[use] / 440)).astype(int) % 12
    for c in range(12):
        chroma[:, c] = np.sqrt(power[:, use][:, classes == c].sum(axis=1))
    edges = np.searchsorted(f, np.geomspace(60, 12000, 25))
    bands = np.stack([power[:, a : max(b, a + 1)].sum(axis=1) for a, b in zip(edges, edges[1:])], axis=1)
    bands = 10 * np.log10(bands + 1e-9)
    onset = np.concatenate([[0], np.maximum(np.diff(bands, axis=0), 0).sum(axis=1)])
    chroma /= np.linalg.norm(chroma, axis=1, keepdims=True) + 1e-9
    return chroma, bands, onset


def tempo(onset, near):
    """Beats per minute within 8 % of `near`, by autocorrelation over several beats."""
    o = onset - onset.mean()
    best = (-np.inf, near)
    for bpm in np.arange(near * 0.92, near * 1.08, 0.1):
        lags = np.round(np.array([3, 6, 12, 24]) * 60 / bpm * RATE).astype(int)
        best = max(best, (sum(float((o[l:] * o[:-l]).mean()) for l in lags if l < len(o) // 2), bpm))
    return best[1]


def seams(x, near_bpm, beats, shortest):
    """Pairs of attacks at least `shortest` seconds apart whose surroundings sound alike, best first.

    Each is (score, a, b, bars between them, likeness of harmony from -1 to 1, difference in tone colour in dB).
    """
    chroma, bands, onset = features(x)
    bar = 60 / tempo(onset, near_bpm) * beats * RATE
    chroma = chroma - chroma.mean(axis=0)  # What all of the piece shares says nothing about a likeness.
    chroma /= np.linalg.norm(chroma, axis=1, keepdims=True) + 1e-9
    n, window, threshold = len(onset), int(bar), np.percentile(onset, 93)
    attacks = [i for i in range(20, n - 40) if onset[i] > threshold and onset[i] == onset[max(i - 8, 0) : i + 9].max()]
    found = []
    for a in attacks:
        for b in (b for b in attacks if b - a >= shortest * RATE):
            before, after = min(window, a), min(window, n - b)
            pa, pb = slice(a - before, a + after), slice(b - before, b + after)
            harmony = float((chroma[pa] * chroma[pb]).sum(axis=1).mean())
            colour = float(np.abs(bands[pa] - bands[pb]).mean())
            found.append((harmony - colour / 12, a / RATE, b / RATE, (b - a) / bar, harmony, colour))
    return sorted(found, reverse=True)


def best_cut(x, near_bpm, beats, shortest):
    _, a, b, *_ = seams(x, near_bpm, beats, shortest)[0]
    return [(0, b)], a


def assemble(x, spans, target, blend=0.3):
    """Join `spans` of x so that each runs on into the next, and the last one into `target`.

    `blend` is the length of each crossfade. Returns (audio, seconds into it to loop back to, description). `target` lies in the first span.
    """
    points = [[int(t * SR) for t in span] for span in spans]
    goals = [start for start, _ in points[1:]] + [int(target * SR)]
    out, notes = [], []
    for (start, stop), goal in zip(points, goals):
        stop += align(x, goal, stop)
        size = min(int(blend * SR), goal, stop - start)
        piece, match = join(x, start, stop, goal, size)
        out.append(piece)
        notes.append(f"{stop / SR:.2f} s runs on to {goal / SR:.2f} s (overlap match {match:.2f})")
    out = np.concatenate(out, axis=1)
    back = goals[-1] - points[0][0]
    return out, back / SR, f"{out.shape[1] / SR:.1f} s, loops {(out.shape[1] - back) / SR:.1f} s: " + ", ".join(notes)


def align(x, a, b):
    """Samples to move b by, up to 30 ms, so that its attack falls exactly where a's does."""
    mono, half, reach = x.mean(axis=0), int(0.15 * SR), int(0.03 * SR)
    before = min(half, a)
    if b + half + reach > len(mono):
        return 0
    piece = mono[a - before : a + half]

    def likeness(shift):
        other = mono[b + shift - before : b + shift + half]
        return float(piece @ other) / (np.linalg.norm(other) + 1e-9)

    return max(range(-reach, reach), key=likeness)


def join(x, start, stop, goal, size):
    """Cut [start, stop) and blend its last `size` samples into what led up to `goal`, so it runs on from there."""
    out = x[:, start:stop].copy()
    old, new = out[:, -size:], x[:, goal - size : goal]
    match = float((old * new).sum() / (np.linalg.norm(old) * np.linalg.norm(new) + 1e-9))
    ramp = 0.5 - 0.5 * np.cos(np.pi * (np.arange(size) + 0.5) / size)
    # Unrelated signals add in power, identical ones in amplitude; correct the dip by how alike they are.
    gain = 1 / np.sqrt(ramp**2 + (1 - ramp) ** 2 + 2 * max(match, 0) * ramp * (1 - ramp))
    out[:, -size:] = (old * (1 - ramp) + new * ramp) * gain
    return out, match


def close_loop(x, fade=0.4):
    """For clips made to loop: drop encoder padding, then a short blend, because MP3 smears the very ends."""
    edge = int(0.05 * SR)
    x = x[:, edge : x.shape[1] - edge]
    size = int(fade * SR)
    out, match = join(x, size, x.shape[1], size, size)
    return out, f"{out.shape[1] / SR:.1f} s, overlap match {match:.2f}"
