"""Buttons of game controllers for prompts: `icon/pad/<brand>/<button>`, 16x16 art pixels.

Buttons are named by place, as in `game/ui/pad/bindings.gd`: `south east west north`, `l1 r1 l2 r2 l3 r3`, `back start guide`,
`up down left right dpad`, the sticks `lstick rstick`, and `misc p1 p2 p3 p4 touch`.
"""

import palette as P
from ui_kit import Pix, outline

W, M, S = P.SNOW, P.METAL, P.STONE
FACE = M[1]
INKY = P.INK

# 3x5 and 5x5 letters, only those that appear on buttons.
SMALL = {
    "L": "#../#../#../#../###", "R": "##./#.#/##./#.#/#.#", "Z": "###/..#/.#./#../###", "B": "##./#.#/##./#.#/##.", "T": "###/.#./.#./.#./.#.",
    "1": ".#./##./.#./.#./###", "2": "##./..#/.#./#../###", "3": "##./..#/.#./..#/##.", "4": "#.#/#.#/###/..#/..#", "P": "##./#.#/##./#../#..",
    "5": "###/#../##./..#/##.",
}
LARGE = {
    "A": ".###./#...#/#####/#...#/#...#", "B": "####./#...#/####./#...#/####.", "X": "#...#/.#.#./..#../.#.#./#...#", "Y": "#...#/.#.#./..#../..#../..#..",
    "cross": "#...#/.#.#./..#../.#.#./#...#", "circle": ".###./#...#/#...#/#...#/.###.", "square": "#####/#...#/#...#/#...#/#####",
    "triangle": "..#../..#../.#.#./.#.#./#####",
}


def put(p, art, x, y, c):
    for j, row in enumerate(art.split("/")):
        for i, ch in enumerate(row):
            if ch == "#":
                p.dot(x + i, y + j, c)


def done(p):
    out = Pix(16, 16)
    out.paste(outline(p.img))
    return out.img


def disc(face, rim, ink, letter):
    """A face button seen from above, with a darker edge below."""
    p = Pix(16, 16)
    p.ell(7.5, 8.5, 6.2, 5.8, rim)
    p.ell(7.5, 7.0, 6.2, 5.8, face)
    put(p, LARGE[letter], 5, 5, ink)
    return done(p)


def tag(text, trigger):
    """A shoulder button. Triggers bulge at the top."""
    p = Pix(16, 16)
    top = 2 if trigger else 4
    p.rect(1, top + 1, 14, 13 - top, M[1])
    p.rect(2, top, 12, 1, M[1])
    if trigger:
        p.rect(4, 1, 8, 1, M[1])
    p.rect(1, 12, 14, 2, M[0])
    for x, y in ((1, 13), (14, 13)):
        p.dot(x, y, P.CLEAR)
    x = 8 - (len(text) * 4 - 1) // 2 - (1 if len(text) == 1 else 0)
    for ch in text:
        put(p, SMALL[ch], x, 6, W[4])
        x += 4
    return done(p)


def pill(kind):
    """The small buttons in the middle."""
    p = Pix(16, 16)
    p.ell(7.5, 8.5, 6.2, 4.6, M[0])
    p.ell(7.5, 7.5, 6.2, 4.6, M[1])
    c = W[4]
    if kind == "menu":
        for y in (5, 7, 9):
            p.rect(5, y, 6, 1, c)
    elif kind == "view":
        p.rect(4, 5, 5, 4, c)
        p.rect(5, 6, 3, 2, M[1])
        p.rect(7, 7, 5, 4, c)
        p.rect(8, 8, 3, 2, M[1])
    elif kind == "plus":
        p.rect(7, 4, 2, 7, c)
        p.rect(4, 7, 8, 1, c)
        p.rect(4, 7, 8, 2, c)
        p.rect(7, 4, 2, 8, c)
    elif kind == "minus":
        p.rect(4, 7, 8, 2, c)
    elif kind == "create":
        for x, y in ((7, 4), (7, 5), (4, 5), (5, 6), (11, 5), (10, 6)):
            p.dot(x, y, c)
        p.rect(5, 8, 6, 2, c)
    elif kind == "home":
        put(p, "..#../.###./#####/.###./.#.#.", 5, 5, c)
    elif kind == "more":
        for x in (4, 7, 10):
            p.rect(x, 7, 2, 2, c)
    elif kind == "touch":
        p.rect(4, 5, 8, 5, c)
        p.rect(5, 6, 6, 3, M[1])
    return done(p)


def cross(lit):
    """The D-pad, with the directions in `lit` coloured."""
    p = Pix(16, 16)
    p.rect(5, 1, 6, 14, M[1])
    p.rect(1, 5, 14, 6, M[1])
    p.rect(5, 13, 6, 2, M[0])
    p.rect(1, 10, 4, 1, M[0])
    p.rect(11, 10, 4, 1, M[0])
    arms = {"up": (6, 2, 4, 4), "down": (6, 9, 4, 5), "left": (2, 6, 4, 4), "right": (10, 6, 4, 4)}
    for name, (x, y, w, h) in arms.items():
        if name in lit:
            p.rect(x, y, w, h, P.GOLD[4])
    if len(lit) == 4:
        for x, y in ((7, 7), (8, 7), (7, 8), (8, 8)):
            p.dot(x, y, M[0])
    return done(p)


def stick(text, press):
    """A stick from above, or pressed down from the side."""
    p = Pix(16, 16)
    p.ell(7.5, 7.5, 6.2, 6.2, M[0])
    p.ell(7.5, 7.0 if press else 6.5, 4.8, 4.8, M[1])
    x = 8 - (len(text) * 4 - 1) // 2 - (1 if len(text) == 1 else 0)
    for ch in text:
        put(p, SMALL[ch], x, 5, W[4])
        x += 4
    if not press:
        for a, b in ((7, 1), (8, 1), (7, 14), (8, 14), (1, 7), (1, 8), (14, 7), (14, 8)):
            p.dot(a, b, P.GOLD[4])
    return done(p)


def brands():
    dark, light = M[0], W[4]
    plain = {k: disc(FACE, dark, light, k) for k in "ABXY"}
    xbox = {
        "south": disc(P.FOLIAGE[3], P.FOLIAGE[1], INKY, "A"), "east": disc(P.CLOTH_RED[3], P.CLOTH_RED[1], INKY, "B"),
        "west": disc(P.ROOF_BLUE[4], P.ROOF_BLUE[2], INKY, "X"), "north": disc(P.GOLD[4], P.GOLD[2], INKY, "Y"),
        "l1": tag("LB", False), "r1": tag("RB", False), "l2": tag("LT", True), "r2": tag("RT", True), "back": pill("view"), "start": pill("menu"),
    }
    ps = {
        "south": disc(dark, INKY, P.ROOF_BLUE[5], "cross"), "east": disc(dark, INKY, P.CLOTH_RED[4], "circle"),
        "west": disc(dark, INKY, P.BLOSSOM[3], "square"), "north": disc(dark, INKY, P.GRASS[4], "triangle"),
        "l1": tag("L1", False), "r1": tag("R1", False), "l2": tag("L2", True), "r2": tag("R2", True), "back": pill("create"), "start": pill("menu"),
    }
    nintendo = {
        "south": plain["B"], "east": plain["A"], "west": plain["Y"], "north": plain["X"],
        "l1": tag("L", False), "r1": tag("R", False), "l2": tag("ZL", True), "r2": tag("ZR", True), "back": pill("minus"), "start": pill("plus"),
    }
    deck = {
        "south": plain["A"], "east": plain["B"], "west": plain["X"], "north": plain["Y"],
        "l1": tag("L1", False), "r1": tag("R1", False), "l2": tag("L2", True), "r2": tag("R2", True), "back": pill("view"), "start": pill("menu"),
    }
    paddles = {"xbox": ("P1", "P2", "P3", "P4"), "deck": ("R4", "L4", "R5", "L5")}
    every = ("up", "down", "left", "right")
    out = {}
    for name, own in (("xbox", xbox), ("playstation", ps), ("nintendo", nintendo), ("deck", deck)):
        out[name] = own | {d: cross((d,)) for d in every} | {
            "dpad": cross(every), "lstick": stick("L", False), "rstick": stick("R", False),
            "l3": stick("L3", True), "r3": stick("R3", True), "guide": pill("home"), "misc": pill("more"), "touch": pill("touch"),
        } | {f"p{i + 1}": tag(t, False) for i, t in enumerate(paddles.get(name, paddles["xbox"]))}
    return out


def add_all(atlas, scale2):
    for brand, buttons in brands().items():
        for name, img in buttons.items():
            atlas.add(f"icon/pad/{brand}/{name}", scale2(img))
