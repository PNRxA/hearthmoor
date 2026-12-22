"""Drawing and packing helpers shared by every art script."""

import json
import sys
from pathlib import Path

from PIL import Image

sys.path.insert(0, str(Path(__file__).parent))
import palette as P  # noqa: E402

OUT = Path(__file__).resolve().parents[2] / "game" / "assets" / "atlas"


def canvas(w, h):
    return Image.new("RGBA", (w, h), P.CLEAR)


def strip(frames):
    """Join equally sized frames side by side."""
    w, h = frames[0].size
    out = canvas(w * len(frames), h)
    for i, f in enumerate(frames):
        assert f.size == (w, h), "frames differ in size"
        out.paste(f, (i * w, 0))
    return out


class Atlas:
    """Collects sprites and writes `<name>.png` and `<name>.json`."""

    def __init__(self, name, width=1024):
        self.name, self.width, self.sprites = name, width, {}

    def add(self, sprite_id, frames, ox=0, oy=0, fps=0, **extra):
        """`frames` is one image or a list of equally sized animation frames."""
        frames = frames if isinstance(frames, list) else [frames]
        assert sprite_id not in self.sprites, f"duplicate sprite {sprite_id}"
        meta = {"ox": ox, "oy": oy, "n": len(frames), "fps": fps, **extra}
        self.sprites[sprite_id] = (strip(frames), frames[0].size, meta)

    def save(self, check_palette=True):
        legal = P.all_colors()
        x = y = row = 0
        placed = {}
        for sid, (img, _, _) in sorted(self.sprites.items(), key=lambda kv: (-kv[1][0].height, kv[0])):
            w, h = img.width + 1, img.height + 1
            assert w <= self.width, f"{sid} is wider than the atlas"
            if x + w > self.width:
                x, y, row = 0, y + row, 0
            placed[sid] = (x, y)
            x, row = x + w, max(row, h)
            if check_palette:
                bad = {c for _, c in img.getcolors(1 << 24) if c[3] == 255 and c not in legal}
                assert not bad, f"{sid} uses colours outside the palette: {list(bad)[:3]}"
        sheet = canvas(self.width, y + row)
        frames = {}
        for sid, (img, (fw, fh), meta) in sorted(self.sprites.items()):
            px, py = placed[sid]
            sheet.paste(img, (px, py))
            frames[sid] = {"x": px, "y": py, "w": fw, "h": fh, **meta}
        OUT.mkdir(parents=True, exist_ok=True)
        sheet.save(OUT / f"{self.name}.png", optimize=True)
        (OUT / f"{self.name}.json").write_text(json.dumps({"frames": frames}, separators=(",", ":"), sort_keys=True) + "\n")
        print(f"{self.name}: {len(frames)} sprites, {sheet.width}x{sheet.height}")
