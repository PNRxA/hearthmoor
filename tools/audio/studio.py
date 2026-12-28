#!/usr/bin/env python3
"""Studio audio made with ElevenLabs, layered over the synthesised set. See docs/AUDIO.md.

    python3 tools/audio/studio.py                          # dry run: what is missing and what it would cost
    python3 tools/audio/studio.py --generate [id ...]      # ask for the missing raw files; this spends credits
    python3 tools/audio/studio.py --master [id ...]        # cut, loop, level and encode; costs nothing
    python3 tools/audio/studio.py --verify [--report DIR]  # measure the finished files
    python3 tools/audio/studio.py --zip                    # pack everything into dist/

Raw downloads stay in dist/studio_raw, which git ignores, and are never asked for twice. Every request and the
account's counter are noted in dist/studio_raw/log.jsonl. The key is read from ELEVENLABS_API_KEY when it is set;
otherwise requests go out without one, for setups where a proxy adds it. It is never printed.
Needs numpy and ffmpeg (Pillow too for --report).
"""

import argparse
import json
import os
import subprocess
import sys
import time
import urllib.error
import urllib.request
import uuid
import zipfile
from pathlib import Path

import numpy as np

import dsp
import looping
import verify
from dsp import SR
from instruments import HARP
from studio_prompts import AGES, AMBIENCE, AVOID, EFFECTS, FLOWING, MUSIC, MUSIC_MODEL, NO_ENDING, PALETTE, PLAYLISTS, REFERENCE, SOUND_MODEL, STINGERS, SWELLING, TITLE
from theory import hertz, midi

API = "https://api.elevenlabs.io"
ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "dist" / "studio_raw"
ASSETS = ROOT / "game" / "assets"
BASE = ASSETS / "audio"
OUT = ASSETS / "audio_studio"
ZIP = ROOT / "dist" / "hearthmoor_studio_audio.zip"

CREDITS_PER_SECOND = {"music": 13.75, "upload": 13.75, "sound": 11.5}  # Estimates; the log has the account's own counter.
MUSIC_LUFS, STINGER_LUFS, AMBIENCE_LUFS = -18.0, -16.5, -28.0
QUALITY = 5
LEAN = {"forest", "desert", "snowfield", "market", "harbour", *(n for n in MUSIC if n.startswith("people_")), "journey", "disaster", "faith"}  # Encoded a little smaller: together they are many.
SIZE_LIMIT_MB = 65
TITLE_SECONDS = 90
MUSIC_MINUTES_A_MONTH = 250  # The Creator plan's download limit in ElevenLabs' music terms.


# --- Requests --------------------------------------------------------------------------------------


def call(path, body=None, content_type="application/json"):
    """Return (headers, bytes). Waits when told to slow down. Errors show the service's message, never what was sent."""
    headers = {"User-Agent": "game-audio-builder"}
    if body is not None:
        headers["Content-Type"] = content_type
    if os.environ.get("ELEVENLABS_API_KEY"):
        headers["xi-api-key"] = os.environ["ELEVENLABS_API_KEY"]
    for wait in (15, 30, 60, 0):
        try:
            with urllib.request.urlopen(urllib.request.Request(API + path, body, headers), timeout=600) as answer:
                return answer.headers, answer.read()
        except urllib.error.HTTPError as error:
            if error.code != 429 or not wait:
                raise SystemExit(f"{path}: HTTP {error.code} {error.read()[:600].decode(errors='replace')}") from None
            time.sleep(wait)


def account():
    return json.loads(call("/v1/user/subscription")[1])


def music_minutes(state):
    """Minutes of music the whole account has made this month. Other projects may share it."""
    span = f"start_unix={(state['next_character_count_reset_unix'] - 31 * 86400) * 1000}&end_unix={int(time.time() * 1000)}"
    usage = json.loads(call(f"/v1/usage/character-stats?{span}&breakdown_type=model&aggregation_interval=day")[1])["usage"]
    return sum(sum(days) for model, days in usage.items() if model.startswith("music_v")) / CREDITS_PER_SECOND["music"] / 60


def note(**entry):
    RAW.mkdir(parents=True, exist_ok=True)
    with (RAW / "log.jsonl").open("a") as log:
        log.write(json.dumps({"time": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())} | entry) + "\n")


def reference_song():
    """Upload the title excerpt once; its id lets every track be steered by it."""
    saved = RAW / "reference.json"
    if saved.exists():
        return json.loads(saved.read_text())["song_id"]
    start, end = REFERENCE["start"], REFERENCE["end"]
    cut = ["ffmpeg", "-v", "error", "-ss", str(start), "-t", str(end - start), "-i", str(RAW / "title.mp3")]
    clip = subprocess.run([*cut, "-b:a", "192k", "-f", "mp3", "-"], capture_output=True, check=True).stdout
    mark = uuid.uuid4().hex
    head = f'--{mark}\r\nContent-Disposition: form-data; name="file"; filename="theme.mp3"\r\nContent-Type: audio/mpeg\r\n\r\n'
    _, answer = call("/v1/music/upload", head.encode() + clip + f"\r\n--{mark}--\r\n".encode(), f"multipart/form-data; boundary={mark}")
    song = json.loads(answer)["song_id"]
    saved.write_text(json.dumps({"song_id": song}))
    return song


def music_request(name):
    if name == "title":
        return {"prompt": TITLE, "music_length_ms": TITLE_SECONDS * 1000, "force_instrumental": True, "model_id": MUSIC_MODEL}
    entry = MUSIC[name]
    if "prompt" in entry:
        return {"prompt": entry["prompt"], "music_length_ms": entry["seconds"] * 1000, "force_instrumental": True, "model_id": MUSIC_MODEL}
    looped = "loop" in entry
    guide = entry.get("guide", (0, REFERENCE["end"] - REFERENCE["start"], "medium"))
    steer = {}
    if guide:
        start, end, strength = guide
        span = {"start_ms": int(start * 1000), "end_ms": int(end * 1000)}
        steer = {"conditioning_ref": {"song_id": reference_song(), "range": span}, "condition_strength": strength}
    chunks = []
    for i, piece in enumerate(entry["parts"]):
        styles = [*piece["styles"], *(entry.get("flow", FLOWING) if looped else [])]
        chunks.append({
            "text": f"[{piece['name']}]\n{{instrumental}}",
            "duration_ms": piece["seconds"] * 1000,
            "positive_styles": [*entry.get("palette", PALETTE), *styles] if i == 0 else ["instrumental", *styles],
            "negative_styles": [*entry.get("avoid", [*AVOID, *(NO_ENDING if looped else [])]), *piece["avoid"]],
            "context_adherence": "high",
        } | steer)
    return {"composition_plan": {"chunks": chunks}, "model_id": MUSIC_MODEL}


def sound_request(name):
    text, seconds = (AMBIENCE.get(name) or EFFECTS[name])[:2]
    return {"text": text, "duration_seconds": seconds, "loop": name in AMBIENCE, "prompt_influence": 0.5, "model_id": SOUND_MODEL}


def kind(name):
    return "music" if name == "title" or name in MUSIC else "sound"


def raw_file(name, take=0):
    """Effects have numbered takes; everything else is one file."""
    return RAW / ("title.mp3" if name == "title" else f"{kind(name)}/{name}{f'_{take}' if take else ''}.mp3")


def takes(name):
    return range(1, EFFECTS[name][2] + 1) if name in EFFECTS else [0]


def seconds_asked(name):
    if name == "title":
        return TITLE_SECONDS
    if name in MUSIC:
        return MUSIC[name].get("seconds") or sum(piece["seconds"] for piece in MUSIC[name]["parts"])
    return (AMBIENCE.get(name) or EFFECTS[name])[1]


def generate(names, limit, keep, cap):
    """Ask for missing files one by one, within `limit` credits and `cap` minutes of music, leaving `keep` credits."""
    if any(n in MUSIC for n in names) and not raw_file("title").exists():
        raise SystemExit("Make the title first: the other tracks take their sound from it.")
    state, spent, asked = account(), 0, 0
    minutes = music_minutes(state) if any(kind(n) == "music" for n in names) else 0
    for name, take in [(n, t) for n in names for t in takes(n)]:
        file, seconds = raw_file(name, take), seconds_asked(name)
        cost = round(seconds * CREDITS_PER_SECOND[kind(name)])
        if file.exists():
            continue
        # The account's counter lags, so our own running sums count as well.
        left = state["character_limit"] - state["character_count"]
        if spent + cost > limit:
            raise SystemExit(f"Stopped before {file.stem}: it would pass the limit of {limit} credits.")
        if left - cost < keep:
            raise SystemExit(f"Stopped before {file.stem}: the account has {left} credits left and must keep {keep}.")
        if kind(name) == "music":
            if asked + seconds / 60 > cap:
                raise SystemExit(f"Stopped before {name}: it would pass the {cap} minutes of music allowed for this run.")
            if minutes + seconds / 60 > MUSIC_MINUTES_A_MONTH:
                raise SystemExit(f"Stopped before {name}: {minutes:.1f} of {MUSIC_MINUTES_A_MONTH} minutes of music are used this month.")
            asked, minutes = asked + seconds / 60, minutes + seconds / 60
            path, body = "/v1/music", music_request(name)
        else:
            path, body = "/v1/sound-generation?output_format=mp3_44100_128", sound_request(name)
        headers, audio = call(path, json.dumps(body).encode())
        charged = headers.get("character-cost")  # Sent with sounds, not always with music.
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_bytes(audio)
        spent += cost
        state = account()
        note(id=file.stem, seconds=seconds, credits=cost, charged=charged, account_counter=state["character_count"])
        print(f"{file.stem:20} {seconds:4} s, {cost} credits (charged {charged}); account at {state['character_count']}", flush=True)


LOOP_POINTS = {}  # File to the second its loop goes back to; kept in the manifest.


# --- Mastering -------------------------------------------------------------------------------------


def level(x, target, circular=False):
    """Bring to `target` LUFS with only a rumble filter and a safety limiter: the mix itself is left alone."""
    x = dsp.apply(x, dsp.highpass(28), circular=circular)
    for _ in range(4):
        x = dsp.limit(x * dsp.db(target - dsp.loudness(x)), ceiling=dsp.db(-2.0), circular=circular)
    return x


def trim(x, floor=-50, before=0.01, after=0.05):
    """Cut silence off both ends, `floor` dB below the peak."""
    loud = np.flatnonzero(np.abs(x).max(axis=0) > np.abs(x).max() * dsp.db(floor))
    return x[:, max(loud[0] - int(before * SR), 0) : loud[-1] + int(after * SR)]


def stereo(x):
    return np.repeat(x, 2, axis=0) if len(x) == 1 else x


def master_music(name):
    x = stereo(dsp.read_audio(raw_file(name)))
    back = 0.0
    if name == "title":
        # It ends by itself, so it loops through a breath of silence.
        x = dsp.fade(np.pad(trim(x, -55, 0.02, 0.6), ((0, 0), (0, SR))), 0.4, 0.5)
        x, detail = level(x, MUSIC_LUFS), "ends and restarts"
    elif "loop" in MUSIC[name]:
        entry = MUSIC[name]
        spans, target = entry.get("cut") or looping.best_cut(x, entry["bpm"], entry["beats"], entry["loop"])
        x, back, detail = looping.assemble(x, spans, target, entry.get("blend", 0.3))
        if "harp" in entry:
            x = add_harp(x, entry["harp"])
        x = level(dsp.fade(x, 1.5 if entry.get("blend", 0) > 1 else 0.005, 0), MUSIC_LUFS)
    else:
        skip = MUSIC[name].get("skip", 0)
        x = dsp.fade(trim(x[:, int(skip * SR) :], -50, 0.02, 0.3), 1.2 if skip else 0.002, min(1.5, x.shape[1] / SR / 6))
        x = level(x, STINGER_LUFS if name in STINGERS else MUSIC_LUFS)
        detail = f"{x.shape[1] / SR:.1f} s, ends by itself"
    dsp.write_ogg(OUT / "music" / f"{name}.ogg", x, QUALITY - (name in LEAN))
    LOOP_POINTS[f"music/{name}.ogg"] = round(back, 6)
    return detail


def add_harp(x, tune):
    """Lay notes of our own harp over a recording. They must have died away before the end."""
    rng = dsp.rng_for("studio harp")
    dry = np.zeros((2, x.shape[1] + 8 * SR))
    for at, note, strength in tune:
        sound = HARP.render(hertz(midi(note)), 4.0, strength, rng) * strength
        dsp.mix_into(dry, dsp.pan(sound, 0.15), int(at * SR), False)
    harp = dry + 0.6 * dsp.convolve(dry, dsp.hall_impulse("studio harp", 3.0, 4200), False)
    tail = harp[:, x.shape[1] :].copy()
    harp = harp[:, : x.shape[1]]
    if np.abs(tail).max() > 1e-4:
        raise SystemExit("The last harp notes still ring at the loop point: place them earlier.")
    harp *= dsp.db(dsp.loudness(x) + 5 - dsp.peak_loudness(harp.mean(axis=0)))
    return x + harp


def master_ambience(name):
    x = stereo(dsp.read_audio(raw_file(name)))
    x, found = looping.close_loop(x)
    x = dsp.apply(x, dsp.highpass(AMBIENCE[name][2]), dsp.highpass(AMBIENCE[name][2]), circular=True)
    dsp.write_ogg(OUT / "music" / f"{name}.ogg", level(x, AMBIENCE_LUFS, True), QUALITY - (name in LEAN))
    return found


def one_shot(x, longest, single, swelling=False):
    """From the first attack to where the sound has died away. A `single` hit also stops at its first quiet gap."""
    size = SR // 200
    frames = np.abs(x[: len(x) // size * size]).reshape(-1, size).max(axis=1)
    envelope = 20 * np.log10(np.maximum(frames, 1e-6) / frames.max())
    floor = max(-42, float(np.percentile(envelope, 10)) + 6)
    attack = first = int(np.argmax(envelope > -12))
    while first and attack - first < 6 and envelope[first - 1] > max(floor, -36):  # Keep at most 30 ms of approach.
        first -= 1
    if swelling:
        first = int(np.argmax(envelope > max(floor, -36)))
    last = int(np.flatnonzero(envelope > floor)[-1])
    if single:
        peak = int(envelope.argmax())
        quiet = envelope[peak:] < floor + 4
        for i in range(len(quiet) - 16):
            if quiet[i : i + 16].all():
                last = min(last, peak + i + 8)
                break
    last = min(last, first + int(longest * 200))
    return x[first * size : (last + 1) * size]


def master_effect(name, base):
    _, seconds, _, low_cut = EFFECTS[name]
    old = [dsp.read_audio(BASE / f)[0] for f in base["files"]]
    target = float(np.mean([dsp.peak_loudness(o) for o in old]))
    longest = max(len(o) for o in old) / SR
    # Recorded sounds need more room to ring than the synthesised ones had.
    longest = min(max(longest * 2, 0.6), 4.8)
    lengths = []
    for take in takes(name):
        if not raw_file(name, take).exists():
            continue
        x = dsp.apply(dsp.read_audio(raw_file(name, take)).mean(axis=0), dsp.highpass(low_cut), dsp.highpass(low_cut))
        swelling = name in SWELLING
        clip = one_shot(x, longest, seconds < 2, swelling)
        clip = dsp.fade(clip, 0.12 if swelling else 0.003, min(0.3, len(clip) / SR / 3))
        for _ in range(3):  # Limiting costs a little loudness, so close in on the target.
            clip = dsp.limit((clip * dsp.db(target - dsp.peak_loudness(clip)))[None], window=0.004)[0]
        lengths.append(len(clip) / SR)
        dsp.write_wav(OUT / f"sfx/{name}_{take}.wav", dsp.fade(clip, 0.0005, 0.005))
    return f"target {target:.1f} LUFS, " + " ".join(f"{t:.2f}s" for t in lengths)


def master(names):
    if (OUT / "manifest.json").exists():
        for entry in json.loads((OUT / "manifest.json").read_text())["music"].values():
            for track in entry.get("tracks", [entry]):
                LOOP_POINTS[track["file"]] = track.get("loop_from", 0)
    base = json.loads((BASE / "manifest.json").read_text())
    for folder in ("music", "sfx"):
        (OUT / folder).mkdir(parents=True, exist_ok=True)
    for name in names:
        if not any(raw_file(name, take).exists() for take in takes(name)):
            continue
        if name in EFFECTS:
            for old in OUT.glob(f"sfx/{name}_[0-9].wav"):
                old.unlink()
            detail = master_effect(name, base["sfx"][name])
        else:
            detail = (master_music if kind(name) == "music" else master_ambience)(name)
        print(f"{name:20} {detail}")
    write_manifest(base)


def write_manifest(base):
    """List only what is overridden, with the volume and mood of the base manifest."""
    music, used = {}, set()
    for name, sources in (PLAYLISTS | {n: [n] for n in AMBIENCE}).items():
        tracks = []
        for source in sources:
            file = f"music/{source}.ogg"
            if not (OUT / file).exists():
                continue
            track = {"file": file, "loop": source in AMBIENCE or source == "title" or "loop" in MUSIC[source]}
            if LOOP_POINTS.get(file):
                track["loop_from"] = LOOP_POINTS[file]
            if source in AGES:
                track["ages"] = list(AGES[source])
            tracks.append(track)
        used |= {track["file"] for track in tracks}
        if tracks:
            # What only this folder has goes by its own name, at the volume of its kind.
            alone = {"volume_db": -6, "mood": "ambience"} if name in AMBIENCE else {"volume_db": -8, "mood": name}
            entry = {key: base["music"].get(name, alone)[key] for key in ("volume_db", "mood")}
            music[name] = entry | (tracks[0] if len(tracks) == 1 else {"tracks": tracks})
    for old in OUT.glob("music/*.ogg"):
        if f"music/{old.name}" not in used:
            print(f"{old.name} is no longer used by any id; delete it if it is not wanted")
    sfx = {}
    for name in EFFECTS:
        files = sorted(str(f.relative_to(OUT)) for f in OUT.glob(f"sfx/{name}_[0-9].wav"))
        if files:
            sfx[name] = {"files": files, "volume_db": base["sfx"][name]["volume_db"]}
    (OUT / "manifest.json").write_text(json.dumps({"music": music, "sfx": sfx}, indent=2) + "\n")


# --- Checks and packing ----------------------------------------------------------------------------


def check(report):
    """Measure every file the manifest names; returns the number of failures."""
    failures, seen = 0, []
    targets = {"stinger": STINGER_LUFS, "ambience": AMBIENCE_LUFS}
    listing = json.loads((OUT / "manifest.json").read_text())
    for entry in (entry | track for entry in listing["music"].values() for track in entry.get("tracks", [entry])):
        file = entry["file"]
        if file in seen:
            continue
        seen.append(file)
        x = dsp.read_audio(OUT / file)
        lufs, peak = verify.ebur128(OUT / file)
        step, flux = verify.loop_smoothness(x[:, round(entry.get("loop_from", 0) * SR) :]) if entry["loop"] else (0, 0)
        problems = []
        target = MUSIC_LUFS if file == "music/ending.ogg" else targets.get(entry["mood"], MUSIC_LUFS)
        if abs(lufs - target) > 0.7:
            problems.append("loudness")
        if peak > -1:
            problems.append("true peak")
        if step > 1.5 or flux > 1.5:
            problems.append("rough loop point")
        failures += bool(problems)
        print(f"{file:30} {x.shape[1] / SR:6.1f} s {lufs:6.1f} LUFS {peak:5.1f} dBTP  seam {step:.2f}/{flux:.2f}  {', '.join(problems) or 'ok'}")
    tunes = list(seen)
    for file in (f for entry in listing["sfx"].values() for f in entry["files"]):
        seen.append(file)
        _, detail, problems = verify.check_sfx(OUT, file)
        x = dsp.read_audio(OUT / file)[0]
        onset = int(np.argmax(np.abs(x) > 0.2 * np.abs(x).max())) / SR * 1000
        if onset > 60 and not file.startswith(("sfx/fire", *(f"sfx/{name}" for name in SWELLING))):  # Fire crackles from start to end.
            problems.append("late start")
        failures += bool(problems)
        print(f"{file:30} {detail} onset {onset:3.0f} ms  {', '.join(problems) or 'ok'}")
    size = sum(f.stat().st_size for f in OUT.rglob("*") if f.suffix in (".ogg", ".wav")) / 1e6
    failures += size > SIZE_LIMIT_MB
    if report:
        report.mkdir(parents=True, exist_ok=True)
        verify.spectrogram_sheet(OUT, tunes, report / "music.png", 1100, 2)
        verify.spectrogram_sheet(OUT, seen[len(tunes):], report / "sfx.png", 260, 6)
    print(f"{len(seen)} files, {size:.1f} MB of {SIZE_LIMIT_MB} MB, {failures} failures")
    return failures


def pack():
    """A backup of the folder, with paths relative to game/assets, and of the raw downloads. Godot's .import files stay out."""
    ZIP.parent.mkdir(exist_ok=True)
    with zipfile.ZipFile(ZIP, "w", zipfile.ZIP_DEFLATED) as out:
        for file in sorted(OUT.rglob("*")):
            if file.is_file() and file.suffix in (".ogg", ".wav", ".json", ".md"):
                out.write(file, file.relative_to(ASSETS))
        for file in sorted(RAW.rglob("*")):  # Asking for them again would cost credits and give something else.
            if file.is_file() and file.suffix in (".mp3", ".json", ".jsonl"):
                out.write(file, file.relative_to(RAW.parent))
        print(f"{ZIP}: {len(out.namelist())} files")


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("ids", nargs="*")
    parser.add_argument("--generate", action="store_true", help="really ask for missing files; spends credits")
    parser.add_argument("--limit", type=int, default=5000, help="most credits one run may spend (default %(default)s)")
    parser.add_argument("--keep", type=int, default=80000, help="stop when the account has fewer credits left (default %(default)s)")
    parser.add_argument("--minutes", type=float, default=0, help="most minutes of music this run may ask for (default none)")
    parser.add_argument("--seams", action="store_true", help="list the best loop points of the raw music")
    parser.add_argument("--master", action="store_true")
    parser.add_argument("--verify", action="store_true")
    parser.add_argument("--report", type=Path)
    parser.add_argument("--zip", action="store_true")
    args = parser.parse_args()
    known = ["title", *MUSIC, *AMBIENCE, *EFFECTS]
    names = args.ids or known
    if set(names) - set(known):
        parser.error(f"unknown ids: {', '.join(sorted(set(names) - set(known)))}")
    if args.generate:
        generate(names, args.limit, args.keep, args.minutes)
    if args.seams:
        for name in (n for n in names if "loop" in MUSIC.get(n, {}) and raw_file(n).exists()):
            print(name)
            for seam in looping.seams(dsp.read_audio(raw_file(name)), MUSIC[name]["bpm"], MUSIC[name]["beats"], MUSIC[name]["loop"])[:6]:
                print("  {1:6.2f} to {2:6.2f} s, {3:5.2f} bars, harmony {4:.2f}, colour {5:.1f} dB apart".format(*seam))
    if args.master:
        master(names)
    if args.zip:
        pack()
    if args.verify or args.report:
        sys.exit(1 if check(args.report) else 0)
    if not (args.generate or args.master or args.zip or args.seams):
        missing = [(n, t) for n in names for t in takes(n) if not raw_file(n, t).exists()]
        total = 0
        for name, take in missing:
            cost = round(seconds_asked(name) * CREDITS_PER_SECOND[kind(name)])
            total += cost
            print(f"{raw_file(name, take).stem:20} {seconds_asked(name):4} s, about {cost} credits")
        print(f"Dry run: {len(missing)} missing, about {total} credits. Add --generate to spend them.")


if __name__ == "__main__":
    main()
