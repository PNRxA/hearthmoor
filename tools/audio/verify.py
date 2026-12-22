"""Objective checks on the finished files, standing in for a pair of ears, and spectrograms to look at."""

import re
import subprocess
from functools import partial

import numpy as np

import dsp
from dsp import SR

SIZE_LIMIT_MB = 18
TARGET_LUFS = {"music": -18.0, "ambience": -28.0, "stinger": -16.0}


def ebur128(path):
    """Integrated loudness and true peak as ffmpeg measures them."""
    command = ["ffmpeg", "-hide_banner", "-nostats", "-i", str(path), "-af", "ebur128=peak=true", "-f", "null", "-"]
    summary = subprocess.run(command, capture_output=True, text=True, check=True).stderr.rsplit("Summary:", 1)[1]
    return float(re.search(r"I:\s+(\S+) LUFS", summary)[1]), float(re.search(r"Peak:\s+(\S+) dBFS", summary)[1])


def loop_smoothness(x):
    """How unusual the loop point is, as (sample step, spectral flux) relative to the rest of the track.

    One matches the liveliest moments of the track itself, such as a harp attack; a click would score higher.
    """
    looped = np.concatenate([x[:, -SR:], x[:, :SR]], axis=1).mean(axis=0)
    steps = np.abs(np.diff(x.mean(axis=0)))
    seam_step = np.abs(np.diff(looped))[SR - 3 : SR + 2].max() / np.percentile(steps, 99.9)
    flux = _flux(x.mean(axis=0))
    seam = _flux(looped)
    middle = len(seam) // 2
    return seam_step, seam[middle - 3 : middle + 4].max() / np.percentile(flux, 99.8)


def _spectrum(x, size=1024, hop=512):
    frames = np.lib.stride_tricks.sliding_window_view(x, size)[::hop]
    return np.abs(np.fft.rfft(frames * np.hanning(size), axis=1))


def _flux(x):
    """Rise in the treble from frame to frame, where clicks show most."""
    return np.maximum(np.diff(_spectrum(x)[:, 24:], axis=0), 0).sum(axis=1)


def check_music(root, item):
    name, entry = item
    path = root / entry["file"]
    x = dsp.read_audio(path)
    lufs, peak = ebur128(path)
    length = x.shape[1] / SR
    problems = []
    target = TARGET_LUFS.get(entry["mood"], TARGET_LUFS["music"])
    if abs(lufs - target) > 1:
        problems.append(f"loudness {lufs} is far from {target}")
    if peak > -0.5:
        problems.append(f"true peak {peak} dB")
    if np.abs(x.mean(axis=1)).max() > 1e-3:
        problems.append("DC offset")
    low, high = {"ambience": (20, 30), "stinger": (7, 15)}.get(entry["mood"], (60, 110))
    if not low <= length <= high:
        problems.append(f"length {length:.1f} s")
    step, flux = loop_smoothness(x) if entry["loop"] else (0, 0)
    if step > 1.5 or flux > 1.5:
        problems.append("rough loop point")
    detail = f"{length:6.1f} s {lufs:6.1f} LUFS {peak:5.1f} dBTP  seam {step:.2f}/{flux:.2f}"
    return name, detail, problems


def check_sfx(root, file):
    x = dsp.read_audio(root / file)[0]
    peak = 20 * np.log10(np.abs(x).max())
    problems = []
    if peak > -0.5:
        problems.append("clipping")
    if abs(x.mean()) > 2e-3:
        problems.append("DC offset")
    if max(np.abs(x[:4]).max(), np.abs(x[-4:]).max()) > 0.01:
        problems.append("starts or ends abruptly")
    if len(x) / SR > 5:
        problems.append("too long")
    return file, f"{len(x) / SR:6.2f} s {dsp.peak_loudness(x):6.1f} LUFS peak {peak:5.1f} dB", problems


def verify(root, manifest, pool, report=None):
    """Check every file in the manifest; prints a table and returns the number of failures."""
    files = [f for entry in manifest["sfx"].values() for f in entry["files"]]
    results = [
        *pool.map(partial(check_music, root), {e["file"]: (n, e) for n, e in reversed(manifest["music"].items())}.values()),  # Once a file.
        *pool.map(partial(check_sfx, root), files),
    ]
    for name, detail, problems in results:
        print(f"{name:32} {detail}  {'; '.join(problems) or 'ok'}")
    size = sum(f.stat().st_size for f in root.rglob("*") if f.suffix in (".ogg", ".wav")) / 1e6
    failures = sum(bool(problems) for _, _, problems in results) + (size > SIZE_LIMIT_MB)
    print(f"{len(results)} files, {size:.1f} MB of {SIZE_LIMIT_MB} MB, {failures} failures")
    if report:
        report.mkdir(parents=True, exist_ok=True)
        spectrogram_sheet(root, [e["file"] for e in manifest["music"].values()], report / "music.png", 1100, 2)
        spectrogram_sheet(root, files, report / "sfx.png", 260, 8)
    return failures


def spectrogram(x, width, height):
    """Log-frequency spectrogram, 40 Hz to 16 kHz, 80 dB range, as an RGB array."""
    size = 4096 if len(x) > 6 * SR else 1024
    x = np.pad(x, (size // 2, size))
    starts = np.linspace(0, len(x) - size, width).astype(int)
    power = np.abs(np.fft.rfft(np.stack([x[s : s + size] for s in starts]) * np.hanning(size), axis=1))
    bins = np.geomspace(40, 16000, height) * size / SR
    image = np.stack([np.interp(bins, np.arange(power.shape[1]), row) for row in power], axis=1)[::-1]
    shade = np.clip(1 + 20 * np.log10(image / image.max() + 1e-9) / 80, 0, 1)
    return (np.stack([shade**0.8, shade**2, 0.35 * np.sin(np.pi * shade) + shade**5 * 0.6], axis=-1) * 255).astype("u1")


def spectrogram_sheet(root, files, target, width, columns, height=170):
    from PIL import Image, ImageDraw

    rows = -(-len(files) // columns)
    sheet = Image.new("RGB", (columns * (width + 8), rows * (height + 20)), "#181818")
    draw = ImageDraw.Draw(sheet)
    for i, file in enumerate(files):
        x, y = i % columns * (width + 8), i // columns * (height + 20)
        sheet.paste(Image.fromarray(spectrogram(dsp.read_audio(root / file).mean(axis=0), width, height)), (x, y + 16))
        draw.text((x + 4, y + 2), file, fill="white")
    sheet.save(target)
