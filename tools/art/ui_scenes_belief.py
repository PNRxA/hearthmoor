"""Dilemma vignettes about faiths and agents, with the settings and the cast of `ui_scenes_more.py`."""

import palette as P
from ui_scenes import G, H, W, WD, lantern, light, person
from ui_scenes_more import B, GR, PL, R, TH, V, chamber, crowd, draw, meadow, square, table


def two_hymns():
    """Two choirs in one hall, each facing the other down."""
    p = chamber(P.PLASTER, windowed=False)
    # A tall coloured window between them.
    p.ell(47.5, 12, 9, 9, P.INK), p.rect(38, 12, 20, 26, P.INK)
    p.ell(47.5, 12, 7.6, 7.6, B[4]), p.rect(40, 12, 16, 24, B[4])
    p.poly([(40, 36), (40, 24), (48, 18), (55, 24), (55, 36)], P.MEADOW[4]), p.ell(47.5, 13, 3.4, 3.4, G[4])
    p.rect(47, 5, 1, 31, P.INK), p.rect(40, 22, 16, 1, P.INK)
    light(p, 48, 56, 22, {WD[2]: WD[4], WD[1]: WD[3]}, 0.4)
    for x, y in ((8, 45), (17, 46), (26, 45)):
        person(p, x, y + 6, R, hair=P.HAIR[(x // 9) % 5], h=20, face=1)
    for x, y in ((12, 53), (23, 54)):
        person(p, x, y + 6, R, skin=P.SKIN[1], hair=P.HAIR[0], h=20, face=1, arm=(5, -2))
    for x, y in ((69, 45), (78, 46), (87, 45)):
        person(p, x, y + 6, B, hair=P.HAIR[(x // 8) % 5], h=20, face=-1)
    for x, y in ((73, 53), (84, 54)):
        person(p, x, y + 6, B, skin=P.SKIN[2], hair=P.HAIR[0], h=20, face=-1, arm=(-6, -2))
    # Notes of two minds.
    for x, y, c in ((33, 22, R[3]), (36, 14, R[3]), (31, 9, R[4]), (62, 20, B[2]), (59, 12, B[2]), (65, 8, B[3])):
        p.rect(x, y, 2, 2, c), p.rect(x + 1, y - 4, 1, 5, c), p.dot(x + 2, y - 4, c)
    return p


def forty_pilgrims():
    """A very long queue behind a very small kettle."""
    p = meadow(12)
    p.poly([(0, 64), (30, 64), (60, 47), (96, 43), (96, 47), (66, 52), (54, 64)], P.EARTH[4])
    for i, (x, y) in enumerate(((92, 46), (86, 47), (80, 48), (74, 50), (67, 52), (59, 55))):
        person(p, x, y, [PL, TH, P.SAND, PL, P.EARTH, PL][i], hood=i % 2 == 0, h=11 + i * 2, face=-1, hair=P.HAIR[i % 6], legs=i > 2)
    person(p, 48, 60, PL, skin=P.SKIN[1], hood=True, h=22, face=-1, arm=(-7, 1))

    def kettle(t):
        t.line(16, 62, 24, 34, WD[3]), t.line(32, 62, 24, 34, WD[3]), t.line(24, 34, 24, 45, P.STONE[1])
        t.ell(24, 50, 6, 5, P.STONE[2]), t.rect(18, 46, 13, 2, P.STONE[3]), t.rect(20, 45, 9, 1, P.AUTUMN[3])
    draw(p, kettle)
    p.dots([(21, 59), (23, 58), (25, 58), (27, 59), (24, 57)], P.FIRE[3]), p.dots([(23, 60), (24, 59), (25, 60), (22, 60), (26, 60)], P.FIRE[4])
    for x, y in ((22, 40), (25, 37), (21, 33), (26, 30)):
        p.rect(x, y, 2, 2, P.SNOW[4])
    person(p, 8, 61, P.CLOTH_RED, h=21, face=1, arm=(8, -2))
    return p


def honest_spy():
    """A candid conversation, with hat."""
    p = chamber(seed=2)
    p.rect(40, 9, 16, 23, P.DEEP[1]), p.rect(40, 24, 16, 8, P.DEEP[0]), p.ell(51, 13, 2, 2, G[5]), p.rect(47, 9, 2, 23, WD[0]), p.rect(40, 19, 16, 1, WD[0])
    light(p, 48, 48, 26, {WD[1]: WD[2], WD[2]: WD[4], WD[0]: WD[1]}, 0.9)
    coat = [P.INK, P.INK_SOFT, P.STONE[1], P.STONE[2]]
    person(p, 27, 60, coat, h=24, face=1, arm=(7, 0))
    draw(p, lambda t: [t.rect(20, 37, 14, 2, P.STONE[1]), t.rect(23, 32, 8, 5, P.STONE[1]), t.rect(23, 35, 8, 1, R[3])])
    person(p, 71, 60, V, skin=P.SKIN[1], hair=P.HAIR[5], h=24, face=-1, arm=(-6, -2))
    draw(p, lambda t: [t.poly([(67, 35), (67, 31), (69, 33), (71, 30), (73, 33), (75, 31), (75, 35)], G[4])])
    table(p, 37, 48, 24, R)
    # A candle, and a neat stack of everything written down since spring.
    lantern(p, 49, 42)
    draw(p, lambda t: [t.rect(40, 45, 6, 3, PL[4]), t.rect(41, 43, 6, 2, PL[5]), t.rect(41, 44, 4, 1, PL[2]), t.rect(54, 46, 5, 2, PL[5])])
    return p


def loose_talk():
    """The tavern, leaning in."""
    p = chamber(seed=4, windowed=False)
    # Shelves, barrels and a landlord with excellent hearing.
    p.rect(58, 10, 34, 2, WD[4]), p.rect(58, 21, 34, 2, WD[4])
    for i, x in enumerate(range(60, 90, 5)):
        c = [P.FOLIAGE, R, G, B, P.AUTUMN, P.FOLIAGE][i]
        p.rect(x, 5, 3, 5, c[2]), p.rect(x, 5, 1, 5, c[3]), p.rect(x, 16, 3, 5, PL[3]), p.rect(x + 2, 16, 1, 5, PL[1])
    lantern(p, 30, 10), lantern(p, 52, 14)
    light(p, 30, 26, 24, {WD[1]: WD[2], WD[0]: WD[1], WD[2]: WD[3]})
    person(p, 74, 50, PL, hair=P.HAIR[4], h=25, face=-1, arm=(-5, -6))
    draw(p, lambda t: [t.rect(54, 42, 42, 4, WD[4]), t.rect(54, 46, 42, 18, WD[3]), t.rect(54, 42, 42, 1, WD[5])])
    for x in range(58, 96, 8):
        p.rect(x, 47, 1, 17, WD[1])
    crowd(p, [(12, 58, 20), (42, 58, 21)], 2)
    person(p, 27, 53, P.PINE, hair=P.HAIR[2], h=18, legs=False)
    table(p, 14, 48, 26)

    def mugs(t):
        for x, y in ((18, 44), (28, 43), (35, 44), (60, 38), (86, 38)):
            t.rect(x, y, 3, 4, WD[4]), t.rect(x, y - 1, 3, 1, PL[5]), t.dot(x + 3, y + 1, WD[3])
    draw(p, mugs)
    # What was said at noon, by supper.
    for x, y, w in ((8, 22, 12), (33, 20, 14)):
        p.rect(x, y, w, 7, PL[5]), p.rect(x + 1, y - 1, w - 2, 9, PL[5]), p.dot(x + 4, y + 8, PL[5]), p.dot(x + 4, y + 9, PL[5])
        for i in range(3):
            p.rect(x + 3 + i * 3, y + 3, 2, 1, P.INK)
    return p


SCENES = {f.__name__: f for f in (two_hymns, forty_pilgrims, honest_spy, loose_talk)}


def add_all(atlas, scale2):
    for name, scene in SCENES.items():
        atlas.add(f"dilemma/{name}", scale2(scene().img))
