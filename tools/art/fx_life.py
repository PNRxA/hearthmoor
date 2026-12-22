"""World sprites for the life of towns: signs of what a town is known for, finer halls, festival decorations, laurels
and the torches of troops at night. Part of atlas `fx`."""

import math

import palette as P
from ui_kit import Pix, outline

G, W, M, S = P.GOLD, P.WOOD, P.METAL, P.STONE
BAYER = ((0, 8, 2, 10), (12, 4, 14, 6), (3, 11, 1, 9), (15, 7, 13, 5))
EMBLEMS = {
    "farming": ("""
    ...y...
    .y.y.y.
    .yyyyy.
    ..yyy..
    .y.y.y.
    ..yyy..
    ...w...
    """, {"y": G[4], "w": W[3]}, P.FOLIAGE),
    "crafts": ("""
    .mmmm..
    mmmmmn.
    .mmmm..
    ...w...
    ...w...
    ...w...
    ...w...
    """, {"m": M[4], "n": M[2], "w": W[4]}, P.ROOF_RED),
    "trade": ("""
    ..ggg..
    .gyyyg.
    gyygyyg
    gyygyyg
    gyygyyg
    .gyyyg.
    ..ggg..
    """, {"g": G[2], "y": G[4]}, P.PINE),
    "learning": ("""
    .......
    pp...pp
    pppkppp
    piikiip
    pppkppp
    piikiip
    .ppkpp.
    """, {"p": P.PLASTER[5], "i": P.PLASTER[2], "k": P.PLASTER[1]}, P.ROOF_BLUE),
    "fortress": ("""
    m.mmm.m
    mmmmmmm
    mmnnnmm
    mmnknmm
    .mnknm.
    .mmnmm.
    ...m...
    """, {"m": M[4], "n": M[3], "k": P.INK}, S),
    "arts": ("""
    y.....y
    yy...yy
    y.ppp.y
    y.ppp.y
    .yppp.y
    .yyyyy.
    ...y...
    """, {"y": G[4], "p": P.BLOSSOM[4]}, P.MAGIC),
}


def sign(focus, rank):
    """A board on a post, with a gold stud for every rank."""
    art, key, cloth = EMBLEMS[focus]
    p = Pix(17, 26)
    p.rect(7, 12, 3, 13, W[2]), p.rect(7, 12, 1, 13, W[4])
    p.rect(2, 2, 13, 12, W[3]), p.rect(2, 2, 13, 1, W[5]), p.rect(2, 13, 13, 1, W[1]), p.rect(14, 2, 1, 12, W[2])
    p.rect(3, 3, 11, 10, cloth[1]), p.rect(3, 3, 11, 1, cloth[0])
    p.art(art, key, 5, 4)
    for i in range(rank):
        x = 9 - rank + i * 2 + (rank % 2 == 0)
        p.dot(x, 14, G[5]), p.dot(x, 15, G[3])
    return outline(p.img)


def finery(level):
    """What a finer hall wears over `b/town_center`: same frame, 58 wide, with 4 rows more below."""
    p = Pix(58, 112)
    # Gold along the ridge and the eaves, lanterns by the door.
    for x in range(8, 48):
        if x % 2:
            p.dot(x, 47, G[4])
    for x in (20, 34):
        p.rect(x, 89, 3, 1, P.INK), p.rect(x, 90, 3, 4, P.WINDOW_LIT[1]), p.dot(x + 1, 91, P.WINDOW_LIT[2]), p.rect(x, 94, 3, 1, P.INK)
    if level >= 3:
        # A broad stair and two fire bowls.
        for j, half in enumerate((9, 11, 13)):
            p.rect(28 - half, 104 + j * 2, half * 2, 1, S[5]), p.rect(28 - half, 105 + j * 2, half * 2, 1, S[3])
        t = Pix(58, 112)
        for x in (9, 43):
            t.rect(x + 1, 100, 3, 7, S[3]), t.rect(x + 1, 100, 1, 7, S[4]), t.rect(x - 1, 97, 7, 3, G[2]), t.rect(x - 1, 97, 7, 1, G[4])
            t.rect(x, 93, 5, 4, P.FIRE[3]), t.rect(x + 1, 91, 3, 4, P.FIRE[4]), t.dot(x + 2, 90, P.FIRE[4]), t.dot(x + 2, 94, P.FIRE[5])
        p.paste(outline(t.img))
    if level >= 4:
        # Long banners down the tower and a gilded spire.
        t = Pix(58, 112)
        for x in (16, 34):
            t.rect(x, 28, 4, 17, P.TEAM[2]), t.rect(x, 28, 1, 17, P.TEAM[3]), t.rect(x + 3, 28, 1, 17, P.TEAM[1])
            t.rect(x - 1, 27, 6, 1, G[4]), t.rect(x + 1, 34, 2, 3, G[4])
            t.dot(x, 45, P.TEAM[2]), t.dot(x + 3, 45, P.TEAM[1])
        t.rect(25, 4, 3, 4, G[4]), t.rect(24, 8, 5, 2, G[3]), t.rect(26, 1, 1, 3, G[5]), t.dot(25, 4, G[5])
        p.paste(outline(t.img))
    return p.img


def garland(season, wide):
    """Hung across the front of a house (30 wide) or a hall (46). The middle hangs lowest."""
    p = Pix(wide + 2, 13)
    dip = 4 if wide < 40 else 5
    look = {
        "spring": [P.BLOSSOM[3], P.BLOSSOM[5], P.BLOSSOM[4], P.FOLIAGE[4]],
        "summer": [P.FIRE[3], G[4], P.FIRE[4], P.CLOTH_RED[3]],
        "autumn": [P.AUTUMN[3], P.AUTUMN[2], G[3], P.AUTUMN[4]],
        "winter": [P.WINDOW_LIT[1], P.CLOTH_RED[3], P.WINDOW_LIT[2], P.PINE[4]],
    }[season]
    line = {"spring": P.FOLIAGE[3], "summer": W[1], "autumn": W[2], "winter": P.PINE[2]}[season]
    t = Pix(wide + 2, 13)
    for x in range(1, wide + 1):
        u = (x - 1) / (wide - 1)
        y = round(1 + dip * 4 * u * (1 - u))
        t.dot(x, y, line)
        if season in ("spring", "winter"):
            t.dot(x, y + 1, line)
        n = (x - 1) // 4
        c = look[n % 4]
        k = (x - 1) % 4
        if season == "spring" and k in (1, 2):
            t.rect(x, y, 1, 3, c), t.dot(x, y + 1, G[4] if k == 1 else c)
        elif season == "winter" and k == 1:
            t.rect(x, y + 1, 2, 4, c), t.dot(x, y + 2, P.WINDOW_LIT[2])
        elif season in ("summer", "autumn") and k < 3:
            t.rect(x, y + 1, 1, 5 - 2 * abs(k - 1), c)
    p.paste(outline(t.img))
    return p.img


def laurel():
    """The wreath of an era, for the front of the winner's hall."""
    p = Pix(19, 17)
    p.art("""
    ..ll.......rr..
    .lll.......rrr.
    llll.......rrrr
    lll..l...r..rrr
    ll.lll...rrr.rr
    .llll.....rrrr.
    llll..l.r..rrrr
    lll.lll.rrr.rrr
    .l.llll.rrrr.r.
    ..llll...rrrr..
    ...ll.lrr.rr...
    .....llrrr.....
    ......yyy......
    """, {"l": G[4], "r": G[3], "y": P.CLOTH_RED[3]}, 2, 2)
    return outline(p.img)


def torch(frame):
    p = Pix(9, 17)
    t = Pix(9, 17)
    t.rect(4, 8, 1, 7, W[3]), t.rect(3, 8, 3, 2, W[1])
    sway = [0, 1, 0, -1][frame]
    tall = [6, 5, 6, 7][frame]
    for scale, c in ((1.0, P.FIRE[2]), (0.75, P.FIRE[3]), (0.5, P.FIRE[4]), (0.25, P.FIRE[5])):
        n = max(1, round(tall * scale))
        for j in range(n):
            half = 1.9 * scale * (1 - j / n) + 0.3
            cx = 4 + sway * j / tall
            for x in range(9):
                if abs(x - cx) <= half:
                    t.dot(x, 8 - j, c)
    p.paste(outline(t.img))
    return p.img


def glow(rx=26, ry=17):
    """A dithered pool of torchlight on the ground, translucent."""
    p = Pix(rx * 2 + 2, ry * 2 + 2)
    c = P.WINDOW_LIT[0]
    for y in range(p.h):
        for x in range(p.w):
            d = math.hypot((x + 0.5 - rx - 1) / rx, (y + 0.5 - ry - 1) / ry)
            level = (1 - d) * 4 + (BAYER[y % 4][x % 4] + 0.5) / 16 - 0.5
            if d < 1 and level > 0:
                p.dot(x, y, c[:3] + (min(4, int(level) + 1) * 26,))
    return p.img


def sprites():
    """Every sprite as (id, frames, ox, oy, fps)."""
    for focus in EMBLEMS:
        yield f"fx/sign/{focus}", [sign(focus, r) for r in range(6)], 8, 25, 0
    for level in (2, 3, 4):
        yield f"fx/hall/{level}", finery(level), 2, 60, 0       # anchored like `b/town_center`
    for season in ("spring", "summer", "autumn", "winter"):
        yield f"fx/garland/{season}/house", garland(season, 28), 15, 0, 0
        yield f"fx/garland/{season}/hall", garland(season, 44), 23, 0, 0
    yield "fx/laurel", laurel(), 9, 8, 0
    yield "fx/torch", [torch(i) for i in range(4)], 4, 14, 9
    yield "fx/glow", glow(), 27, 18, 0
