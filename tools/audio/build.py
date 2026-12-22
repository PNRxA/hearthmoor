#!/usr/bin/env python3
"""Regenerate all of Hearthmoor's music and sound: `python3 tools/audio/build.py [id ...]`.

With no arguments everything is rebuilt, the manifest is written and the result is verified. Naming ids
rebuilds only those, which is handy while working on one piece. Add `--report DIR` for spectrograms.
Needs numpy and ffmpeg (Pillow too for spectrograms). The same input always gives the same output.
"""

import argparse
import json
import os
import time
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

for threads in ("OMP_NUM_THREADS", "OPENBLAS_NUM_THREADS"):  # Parallelism is one process per piece.
    os.environ.setdefault(threads, "1")

import dsp
import verify
from ambience import AMBIENCES
from sfx import SFX
from songs import BORROWED, SONGS

OUT = Path(__file__).resolve().parents[2] / "game" / "assets" / "audio"
MUSIC_QUALITY, AMBIENCE_QUALITY = 2.8, 1.0
STINGERS = {name for name, (_, mood) in SONGS.items() if mood == "stinger"}


def build_song(name):
    song = SONGS[name][0]()
    song.check()
    dsp.write_ogg(OUT / "music" / f"{name}.ogg", song.render(), MUSIC_QUALITY)


def build_ambience(name):
    dsp.write_ogg(OUT / "music" / f"{name}.ogg", AMBIENCES[name](), AMBIENCE_QUALITY)


def sfx_files(name):
    return [f"sfx/{name}_{i}.wav" for i in range(1, SFX[name].variants + 1)]


def build_sfx(name):
    for variant, file in enumerate(sfx_files(name)):
        dsp.write_wav(OUT / file, SFX[name].render(variant))


def manifest():
    music = {n: {"file": f"music/{n}.ogg", "volume_db": -5 if n in STINGERS else -8, "mood": mood} for n, (_, mood) in SONGS.items()}
    music |= {n: {"file": f"music/{n}.ogg", "volume_db": -6, "mood": "ambience"} for n in AMBIENCES}
    music |= {n: music[song] | {"mood": mood} for n, (song, mood) in BORROWED.items()}
    for name, entry in music.items():
        entry["loop"] = entry["mood"] != "stinger"
    sfx = {n: {"files": sfx_files(n), "volume_db": effect.volume_db} for n, effect in SFX.items()}
    return {"music": music, "sfx": sfx}


def remove_stale(listing):
    """Delete generated files that the manifest no longer names."""
    wanted = {e["file"] for e in listing["music"].values()} | {f for e in listing["sfx"].values() for f in e["files"]}
    for path in [*OUT.glob("music/*.ogg"), *OUT.glob("sfx/*.wav")]:
        if str(path.relative_to(OUT)) not in wanted:
            path.unlink()


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("ids", nargs="*", help="only these pieces, ambiences or effects")
    parser.add_argument("--report", type=Path, help="also draw spectrograms into this directory")
    parser.add_argument("--verify-only", action="store_true", help="check the existing files")
    args = parser.parse_args()

    started = time.time()
    for folder in ("music", "sfx"):
        (OUT / folder).mkdir(parents=True, exist_ok=True)
    jobs = [(build, name) for build, names in ((build_song, SONGS), (build_ambience, AMBIENCES), (build_sfx, SFX)) for name in names]
    unknown = set(args.ids) - {name for _, name in jobs}
    if unknown:
        parser.error(f"unknown ids: {', '.join(sorted(unknown))}")
    if args.ids:
        jobs = [job for job in jobs if job[1] in args.ids]

    listing = manifest()
    with ProcessPoolExecutor() as pool:
        if not args.verify_only:
            for job in [pool.submit(build, name) for build, name in jobs]:
                job.result()
            remove_stale(listing)
            (OUT / "manifest.json").write_text(json.dumps(listing, indent=2) + "\n")
            print(f"Built {len(jobs)} items in {time.time() - started:.0f} s")
        failures = verify.verify(OUT, listing, pool, args.report)
    raise SystemExit(1 if failures else 0)


if __name__ == "__main__":
    main()
