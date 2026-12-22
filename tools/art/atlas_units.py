"""Atlas `units`: soldiers, civilians, wagons, villagers and animals."""

import lib
from units_animals import animals
from units_mounts import mounts
from units_people import cast, unit_sheets, villagers
from units_rig import render
from units_ships import ships

FPS = {"idle": 4, "walk": 9, "attack": 8, "work": 6, "fly": 8}
SHIP_FPS = {"idle": 3, "walk": 6, "attack": 8, "sink": 5}


def sprites():
    """Every sprite as (id, frames, ox, oy, fps)."""
    groups = {name: unit_sheets(name, p) for name, p in cast().items()}
    groups.update(mounts())
    groups.update({f"villager/{k}": v for k, v in villagers().items()})
    groups.update(animals())
    for name, sheets in groups.items():
        frames, ox, oy = render(sheets)
        for anim, images in frames.items():
            fps = FPS[anim.split("/")[0]]
            if anim.startswith("walk") and name in ("horseman", "knight"):
                fps = 12
            if anim == "idle" and name in ("sheep", "deer", "chicken"):
                fps = 2
            yield f"u/{name}/{anim}", images, ox, oy, fps
    # Ships are large and their foam reaches far, so every animation is cropped by itself.
    for name, sheets in ships().items():
        for anim, figs in sheets.items():
            frames, ox, oy = render({anim: figs})
            yield f"u/{name}/{anim}", frames[anim], ox, oy, SHIP_FPS[anim.split("/")[0]]


def build():
    atlas = lib.Atlas("units")
    for sid, images, ox, oy, fps in sprites():
        atlas.add(sid, images, ox, oy, fps)
    atlas.save()
