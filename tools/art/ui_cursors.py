"""Mouse cursors, 16x16. `HOTSPOTS` are in art pixels."""

import ui_parts as parts
from ui_kit import Icon


def arrow():
    return Icon().art("""
    p..........
    pp.........
    ppp........
    pppp.......
    ppppp......
    pppppp.....
    ppppppp....
    pppppppp...
    pppppppppg.
    ppppppgg...
    ppggppg....
    gg..ppp....
    ....gppg...
    .....gg....
    """, 1, 1)


def hand(grab=False):
    if grab:
        return Icon().art("""
        ..hh.hh.hh..
        .hhhhhhhhhhh
        .hhhhhhhhhhh
        hhhhhhhhhhhh
        hhhhhhhhhhhh
        .hhhhhhhhhh.
        ..hhhhhhhh..
        ..hhhhhhhh..
        ..rrrrrrrr..
        ..gggggggg..
        """, 2, 4)
    return Icon().art("""
    ...hh.......
    ...hh.......
    ...hh.......
    ...hh.......
    ...hhhhh....
    ...hhhhhhhh.
    hh.hhhhhhhhh
    hhhhhhhhhhhh
    .hhhhhhhhhhh
    ..hhhhhhhhh.
    ..hhhhhhhhh.
    ...rrrrrrr..
    ...ggggggg..
    """, 2, 1)


def cursors():
    """name: (icon, hotspot)"""
    return {
        "default": (arrow(), (1, 1)),
        "pointer": (hand(), (5, 1)),
        "grab": (hand(True), (8, 8)),
        "build": (Icon().art(parts.HAMMER, 1, 2, flip=True, cut=True), (3, 5)),
        "demolish": (Icon().art(parts.PICK, 1, 1, flip=True, cut=True), (13, 2)),
        "attack": (Icon().art(parts.SWORD, 1, 1, flip=True, cut=True), (1, 1)),
        "move": (Icon().art("""
        ....ffff....
        ....ffff....
        ....ffff....
        ....ffff....
        ffffffffffff
        .ffffffffff.
        ..ffffffff..
        ...ffffff...
        ....ffff....
        .....ff.....
        """, 2, 1).art("ggg....ggg\n.ggggggg..", 3, 12), (8, 12)),
        "target": (Icon().ring("r", 7.5, 7.5, 5.4, 2).rect("r", 7, 1, 2, 4).rect("r", 7, 11, 2, 4).rect("r", 1, 7, 4, 2).rect("r", 11, 7, 4, 2).dot(
            "y", (7, 7), (8, 7), (7, 8), (8, 8)), (8, 8)),
        "forbidden": (Icon().ring("r", 7.5, 7.5, 6.4, 2).line("r", 3, 3, 12, 12, 3), (8, 8)),
    }


def add_all(atlas, scale2):
    for name, (icon, (x, y)) in cursors().items():
        atlas.add(f"cursor/{name}", scale2(icon.image()), ox=2 * x, oy=2 * y)
