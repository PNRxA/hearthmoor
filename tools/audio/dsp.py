"""Signal helpers: seeded noise, filters, reverb, loudness, limiting and file output.

Filtering happens in the frequency domain with analogue prototype responses. That keeps numpy as the
only dependency, and lets a looping track be filtered *circularly*: its end flows into its start, so
the loop point is seamless by construction rather than by crossfading.
"""

import subprocess
import wave
import zlib

import numpy as np

SR = 44100


def rng_for(name):
    """A generator that depends only on `name`, so every build is identical."""
    return np.random.default_rng(zlib.crc32(name.encode()))


def db(x):
    return 10.0 ** (x / 20.0)


def seconds(t):
    """Time axis of `t` seconds."""
    return np.arange(int(t * SR)) / SR


def fast_len(n):
    """Smallest FFT-friendly length (only factors 2, 3, 5) that is at least `n`."""
    best = 1 << int(np.ceil(np.log2(max(n, 2))))
    five = 1
    while five < best:
        three = five
        while three < best:
            size = three
            while size < n:
                size *= 2
            best = min(best, size)
            three *= 3
        five *= 5
    return best


# --- Filters. Each returns a function from frequency (Hz) to complex gain. -------------------------


def lowpass(cutoff, q=0.707):
    return lambda f: 1 / (1 - (f / cutoff) ** 2 + 1j * f / (cutoff * q))


def highpass(cutoff, q=0.707):
    return lambda f: -((f / cutoff) ** 2) / (1 - (f / cutoff) ** 2 + 1j * f / (cutoff * q))


def bandpass(centre, q=1.0):
    return lambda f: (1j * f / (centre * q)) / (1 - (f / centre) ** 2 + 1j * f / (centre * q))


def bell(centre, gain_db, q=1.0):
    """Parametric EQ boost or cut."""
    a = 10 ** (gain_db / 40)

    def response(f):
        x = f / centre
        return (1 - x**2 + 1j * x * a / q) / (1 - x**2 + 1j * x / (a * q))

    return response


def high_shelf(corner, gain_db):
    g = db(gain_db)
    root = np.sqrt(g)
    return lambda f: (1 + 1j * f * root / corner) / (1 + 1j * f / (corner * root))


def apply(x, *filters, circular=False):
    """Run `x` (last axis is time) through every filter in series. Single precision is ample and twice as fast."""
    n = x.shape[-1]
    size = n if circular else fast_len(n + SR // 5)
    spectrum = np.fft.rfft(np.asarray(x, "f4"), size)
    f = np.fft.rfftfreq(size, 1 / SR).astype("f4")
    for response in filters:
        spectrum = spectrum * response(f)
    return np.fft.irfft(spectrum, size)[..., :n]


# --- Envelopes and small shapes --------------------------------------------------------------------


def smooth(x, width):
    """Smooth with a Hann window of `width` samples, keeping length and position."""
    width = int(width)
    if width < 3:
        return x
    window = np.hanning(width + 2)[1:-1]
    padded = np.pad(x, (width // 2, width - 1 - width // 2), mode="edge")
    size = fast_len(len(padded) + width)
    out = np.fft.irfft(np.fft.rfft(padded, size) * np.fft.rfft(window / window.sum(), size), size)
    return out[width - 1 : width - 1 + len(x)]


def fade(x, start=0.002, end=0.01):
    """Raised-cosine fades (in seconds) so a one-shot sound starts and ends at silence."""
    out = np.array(x, dtype=float)
    n = out.shape[-1]
    a, b = min(int(start * SR), n // 2), min(int(end * SR), n // 2)
    if a:
        out[..., :a] *= 0.5 - 0.5 * np.cos(np.pi * np.arange(a) / a)
    if b:
        out[..., n - b :] *= 0.5 + 0.5 * np.cos(np.pi * (np.arange(b) + 1) / b)
    return out


def loop_lfo(n, rng, low, high, slowest=1, fastest=5):
    """A slow random curve in [low, high] that is periodic over `n` samples."""
    phase = 2 * np.pi * np.arange(n) / n
    curve = sum(
        rng.uniform(0.5, 1) / k**0.5 * np.sin(k * phase + rng.uniform(0, 2 * np.pi))
        for k in range(slowest, fastest + 1)
    )
    curve = (curve - curve.min()) / np.ptp(curve)
    return low + (high - low) * curve


def pan(x, position):
    """Equal-power pan of a mono signal; `position` runs from -1 (left) to 1 (right)."""
    angle = (position + 1) * np.pi / 4
    return np.stack([x * np.cos(angle), x * np.sin(angle)]) * np.sqrt(2)


def mix_into(bus, x, start, circular):
    """Add `x` to `bus` from sample `start`; circular buses wrap the overhang back to the start."""
    n = bus.shape[-1]
    if circular:
        start %= n
    elif start < 0:
        x, start = x[..., -start:], 0
    while x.shape[-1] and start < n:
        room = min(n - start, x.shape[-1])
        bus[..., start : start + room] += x[..., :room]
        x, start = x[..., room:], 0
        if not circular:
            break


# --- Space -----------------------------------------------------------------------------------------


def hall_impulse(name, rt60=1.8, brightness=5200.0, predelay=0.018):
    """Stereo impulse response: sparse early echoes, then noise whose treble dies faster than its bass."""
    rng = rng_for("hall " + name)
    t = seconds(rt60 * 1.15)
    tail = np.zeros((2, len(t)))
    for centre, decay in ((160, 1.05), (450, 1.0), (1200, 0.85), (3000, 0.6), (7000, 0.35)):
        band = apply(rng.standard_normal((2, len(t))), bandpass(centre, 0.7))
        tail += band * np.exp(-6.91 * t / (rt60 * decay))
    tail *= 1 - np.exp(-t / 0.012)
    tail = apply(tail, lowpass(brightness), highpass(140))
    tail /= np.sqrt((tail**2).sum(axis=1, keepdims=True))
    out = np.zeros((2, len(t) + int(predelay * SR)))
    out[:, -len(t) :] = tail
    for side in range(2):
        for _ in range(7):
            delay = rng.uniform(0.006, 0.07)
            out[side, int(delay * SR)] += rng.choice([-1, 1]) * 0.22 * np.exp(-delay / 0.04)
    return fade(out, 0, 0.1)


def convolve(x, impulse, circular):
    n = x.shape[-1]
    size = n if circular else fast_len(n + impulse.shape[-1])
    if circular:  # Fold an impulse longer than the loop back onto itself.
        folded = np.zeros((2, n))
        mix_into(folded, impulse, 0, True)
        impulse = folded
    spectra = [np.fft.rfft(np.asarray(signal, "f4"), size) for signal in (x, impulse)]
    return np.fft.irfft(spectra[0] * spectra[1], size)[..., :n]


# --- Loudness and dynamics -------------------------------------------------------------------------


def k_weight(x):
    """The ear-like weighting of ITU BS.1770: a treble shelf plus a rumble filter."""
    long = x.shape[-1] > 5 * SR  # Wrapping a long signal's edges changes nothing measurable, and is quicker.
    return apply(x, high_shelf(1500, 4.0), highpass(38, 0.5), circular=long and x.shape[-1] == fast_len(x.shape[-1]))


def loudness(x, window=0.4):
    """Gated integrated loudness in LUFS. A mono signal counts as centre-panned stereo."""
    x = np.atleast_2d(x)
    power = (k_weight(x) ** 2).sum(axis=0) * (2 if x.shape[0] == 1 else 1)
    size = min(int(window * SR), len(power))
    total = np.concatenate([[0], np.cumsum(power)])
    starts = np.arange(0, len(power) - size + 1, max(size // 4, 1))
    blocks = (total[starts + size] - total[starts]) / size
    to_lufs = lambda p: -0.691 + 10 * np.log10(np.maximum(p, 1e-12))
    loud = blocks[to_lufs(blocks) > -70]
    if not len(loud):
        return -70.0
    loud = loud[to_lufs(loud) > to_lufs(loud.mean()) - 10]
    return float(to_lufs(loud.mean()))


def peak_loudness(x, window=0.1):
    """Loudest short moment, in LUFS. The useful measure for short sounds."""
    power = 2 * k_weight(x) ** 2
    size = min(int(window * SR), len(power))
    total = np.concatenate([[0], np.cumsum(power)])
    return float(-0.691 + 10 * np.log10(max((total[size:] - total[:-size]).max() / size, 1e-12)))


def limit(x, ceiling=db(-1.5), window=0.03, circular=False):
    """Look-ahead limiter: the gain is smoothed over `window` and never lets a sample over `ceiling`."""
    peaks = np.abs(np.atleast_2d(x)).max(axis=0)
    if peaks.max() <= ceiling:
        return x
    size = int(window * SR) | 1
    padded = np.pad(peaks, size, mode="wrap" if circular else "constant")
    held = _sliding_max(padded, size)
    gain = smooth(np.minimum(1, ceiling / np.maximum(held, 1e-9)), size)
    return x * gain[size : size + len(peaks)]


def _sliding_max(x, size):
    """Maximum over a centred window, by the van Herk block method."""
    half = size // 2
    padded = np.pad(x, (half, half + size - (len(x) + 2 * half) % size))
    blocks = padded.reshape(-1, size)
    forward = np.maximum.accumulate(blocks, axis=1).ravel()
    backward = np.maximum.accumulate(blocks[:, ::-1], axis=1)[:, ::-1].ravel()
    return np.maximum(backward[: len(x)], forward[size - 1 : size - 1 + len(x)])


def master(x, target_lufs, circular):
    """Gentle EQ, then level to `target_lufs` with peaks held under the ceiling."""
    x = apply(x, highpass(32), bell(280, -1.5, 0.8), bell(3200, -1.0, 0.7), high_shelf(9000, 1.5), circular=circular)
    for _ in range(3):  # Limiting costs a little loudness, so close in on the target.
        x = limit(x * db(target_lufs - loudness(x)), circular=circular)
    return x


# --- Files -----------------------------------------------------------------------------------------


def write_wav(path, x):
    """Mono 16-bit wav with a touch of dither."""
    dither = rng_for(path.name).uniform(-0.5, 0.5, len(x)) + rng_for("b" + path.name).uniform(-0.5, 0.5, len(x))
    samples = np.clip(np.round(x * 32767 + dither * (np.abs(x) > 0)), -32768, 32767).astype("<i2")
    with wave.open(str(path), "wb") as out:
        out.setnchannels(1)
        out.setsampwidth(2)
        out.setframerate(SR)
        out.writeframes(samples.tobytes())


def write_ogg(path, x, quality):
    """Stereo Ogg Vorbis. The bitexact flags keep encoder versions and random serials out of the file."""
    command = ["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(SR), "-ac", "2", "-i", "-"]
    command += ["-c:a", "libvorbis", "-q:a", str(quality), "-map_metadata", "-1"]
    command += ["-fflags", "+bitexact", "-flags:a", "+bitexact", str(path)]
    subprocess.run(command, input=x.T.astype("<f4").tobytes(), check=True)


def read_audio(path):
    """Decode any audio file to an array of shape (channels, samples)."""
    probe = ["ffprobe", "-v", "error", "-show_entries", "stream=channels", "-of", "csv=p=0", str(path)]
    channels = int(subprocess.run(probe, capture_output=True, check=True, text=True).stdout.split()[0])
    command = ["ffmpeg", "-v", "error", "-i", str(path), "-f", "f32le", "-ar", str(SR), "-"]
    raw = subprocess.run(command, capture_output=True, check=True).stdout
    return np.frombuffer(raw, "<f4").reshape(-1, channels).T.astype(float)
