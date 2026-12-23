"""Fetches the interface fonts and fits them to whole pixels: python3 tools/art/ui_fonts.py

The Jersey and Jacquard families have odd em sizes (18.67 px, 27 px, 43 px), so no whole font size is
crisp. Changing only units-per-em moves the crisp sizes to 16, 24 and 40 (and their multiples). The OFL
allows this; the results carry our own names. The Jersey fonts have no Cyrillic, so ui_cyrillic.py draws it into them.

Chinese and Japanese come from Fusion Pixel, whose letters are 12 pixels high: one pixel each at size 16. Simplified Chinese and
Japanese write many of the same signs differently, so there is a font for either.

Needs `pip install fonttools`; the output is checked in.
"""

import io
import tarfile
import urllib.request
from pathlib import Path

import ui_cyrillic
from fontTools import subset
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
CYRILLIC = {"HearthmoorBody": ui_cyrillic.BODY, "HearthmoorHeading": ui_cyrillic.HEADING}

FUSION = "https://registry.npmjs.org/@fontsource/fusion-pixel-12px-proportional-{0}/-/fusion-pixel-12px-proportional-{0}-5.3.1.tgz"
# output name: (variant, the encoding with the signs in common use, its rows, units per em)
LARGE = {"HearthmoorSC": ("sc", "gb2312", (0xA1, 0xF8)), "HearthmoorJP": ("jp", "euc_jp", (0xA1, 0xF5))}


def fetch(path):
    with urllib.request.urlopen(SOURCE + path) as r:
        return r.read()


def rename(font, name):
    for rec in font["name"].names:
        if rec.nameID in (1, 4, 16):
            rec.string = name.replace("Hearthmoor", "Hearthmoor ")
        elif rec.nameID in (3, 6):
            rec.string = name


def common(encoding, rows):
    """Every sign of an encoding with two bytes for each."""
    out = set()
    for a in range(*rows):
        for b in range(0xA1, 0xFF):
            try:
                out.add(ord(bytes([a, b]).decode(encoding)))
            except (UnicodeDecodeError, TypeError):
                pass
    return out


def large():
    for name, (variant, encoding, rows) in LARGE.items():
        with urllib.request.urlopen(FUSION.format(variant)) as r:
            pack = tarfile.open(fileobj=io.BytesIO(r.read()))
        file = f"package/files/fusion-pixel-12px-proportional-{variant}-latin-400-normal.woff"
        font = TTFont(io.BytesIO(pack.extractfile(file).read()), recalcTimestamp=False)
        # The fullwidth forms and the marks for quoting are in either.
        wanted = common(encoding, rows) | set(range(0x3000, 0x3100)) | set(range(0xFF01, 0xFFEF)) | {0x2014, 0x2026, 0x30FB}
        cut = subset.Subsetter(subset.Options(name_IDs=["*"], notdef_outline=True, drop_tables=["vhea", "vmtx"]))
        cut.populate(unicodes={c for c in wanted if c > 0x2000})
        cut.subset(font)
        # From 12 units of pixels to 16, so that a letter of size 16 is 12 pixels high.
        font["head"].unitsPerEm = 1600
        rename(font, name)
        font.flavor = None
        font.save(OUT / f"{name}.ttf")
        (OUT / f"{name}-OFL.txt").write_bytes(pack.extractfile("package/LICENSE").read())
        print(name)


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
            rename(font, name)
            if name in CYRILLIC:
                ui_cyrillic.add(font, **CYRILLIC[name])
            font.save(out)
        (OUT / f"{name}-OFL.txt").write_bytes(fetch(path.split("/")[0] + "/OFL.txt"))
        print(out.name)
    large()


if __name__ == "__main__":
    main()
