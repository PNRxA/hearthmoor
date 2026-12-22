"""Rebuilds every atlas and fails if the result differs from the files that were there: python3 tools/art/check.py

The new files stay in place, so a failure is fixed by committing them. Images are compared by pixels: the bytes of a
PNG may depend on the machine that packed it.
"""

import io
import sys

from PIL import Image

import build
import lib

APP_ICON = lib.OUT.parents[1] / "icon.png"


def snapshot():
    files = [p for p in lib.OUT.iterdir() if p.suffix in (".png", ".json")] + [APP_ICON]
    return {p: p.read_bytes() for p in files if p.exists()}


def same(a, b, suffix):
    if a is None or b is None:
        return False
    if a == b or suffix != ".png":
        return a == b
    a, b = (Image.open(io.BytesIO(x)).convert("RGBA") for x in (a, b))
    return a.size == b.size and a.tobytes() == b.tobytes()


def main():
    before = snapshot()
    sys.argv[1:] = []
    build.main()
    after = snapshot()
    stale = [p.name for p in sorted({*before, *after}) if not same(before.get(p), after.get(p), p.suffix)]
    if stale:
        sys.exit(f"out of date: {', '.join(stale)}. Run python3 tools/art/build.py and commit the result.")
    print("the committed art is up to date")


if __name__ == "__main__":
    main()
