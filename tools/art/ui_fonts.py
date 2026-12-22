"""Fetches the interface fonts and fits them to whole pixels: python3 tools/art/ui_fonts.py

The Jersey and Jacquard families have odd em sizes (18.67 px, 27 px, 43 px), so no whole font size is
crisp. Changing only units-per-em moves the crisp sizes to 16, 24 and 40 (and their multiples). The OFL
allows this; the results carry our own names. Needs `pip install fonttools`; the output is checked in.
"""

import io
import urllib.request
from pathlib import Path

from fontTools.ttLib import TTFont

SOURCE = "https://raw.githubusercontent.com/google/fonts/main/ofl/"
OUT = Path(__file__).resolve().parents[2] / "game" / "assets" / "fonts"
# output name: (upstream path, units per em or None to keep the file as it is)
FONTS = {
    "HearthmoorBody": ("jersey10/Jersey10-Regular.ttf", 1200),
    "HearthmoorHeading": ("jersey15/Jersey15-Regular.ttf", 1200),
    "HearthmoorDisplay": ("jacquard24/Jacquard24-Regular.ttf", 1200),
    "PixelifySans": ("pixelifysans/PixelifySans%5Bwght%5D.ttf", None),
}


def fetch(path):
    with urllib.request.urlopen(SOURCE + path) as r:
        return r.read()


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for name, (path, upm) in FONTS.items():
        data = fetch(path)
        out = OUT / f"{name}.ttf"
        if upm is None:
            out.write_bytes(data)
        else:
            font = TTFont(io.BytesIO(data), recalcTimestamp=False)
            font["head"].unitsPerEm = upm
            for rec in font["name"].names:
                if rec.nameID in (1, 4, 16):
                    rec.string = name.replace("Hearthmoor", "Hearthmoor ")
                elif rec.nameID in (3, 6):
                    rec.string = name
            font.save(out)
        (OUT / f"{name}-OFL.txt").write_bytes(fetch(path.split("/")[0] + "/OFL.txt"))
        print(out.name)


if __name__ == "__main__":
    main()
