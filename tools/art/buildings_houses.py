"""Houses: four tiers of three variants on the same 2x2 plot, each tier taller and richer."""

import palette as P
from buildings_kit import (BLUE, BRICK, LOGS, MOSSY, RED, RUBBLE, SLATE, SMOOTH, STUCCO, THATCH, WOODEN, Pic, beams, chimney,
                           cone, contact, door, emit, gable_wall, lantern, patch, quoins, roof_ew, roof_ns, tiles, tower, wall, window)
from buildings_props import barrel, basket, bush, crate, flowers, hedge, log_pile, pot, sack

PURPLE = tiles(P.MAGIC)


def _path(p, x, y, n=4):
    """Stepping stones from a door to the plot edge."""
    for i in range(n):
        p.hl(x + (i % 2), x + 2 + (i % 2), y + i, P.STONE[4] if i % 2 == 0 else P.STONE[3])


# ---- tier 1: huts

def hut_round():
    p = Pic()
    patch(p, 16, 26, 13, 5, seed=1)
    contact(p, 6, 26, 28)
    tower(p, 15, 9, 13, 26, STUCCO, 3, curve=1, even=True)
    for x, y in ((8, 21), (9, 21), (23, 24), (22, 20), (8, 25), (24, 18)):
        p.dot(x, y, P.PLASTER[1])
    door(p, 13, 26, 5, 8, i=1, jamb=P.WOOD[3], step=False)
    window(p, 21, 19, 2, 2, frame=P.WOOD[2], sill=None)
    cone(p, 15, 13, -5, 13, THATCH, 3, curve=4, power=0.8, even=True)
    p.art(13, -9, ".4..3.\n3.45.4\n.3443.\n..32..\n.0110.", P.ROOF_THATCH)
    log_pile(p, 1, 29, 2, 2)
    return p, None


def hut_log():
    p = Pic()
    patch(p, 13, 27, 12, 4, seed=2)
    contact(p, 4, 27, 28)
    wall(p, 4, 15, 24, 12, LOGS, 3)
    for y in (16, 19, 22, 25):
        p.dots([(4, y), (27, y)], P.WOOD[5])
        p.dots([(4, y + 1), (27, y + 1)], P.WOOD[2])
    door(p, 8, 26, 5, 8, i=1, jamb=P.WOOD[4], step=False)
    window(p, 19, 19, 3, 3, frame=P.WOOD[1], cross=True)
    roof_ew(p, 1, 30, -1, 16, THATCH, 3, back=2, hip=6, hip_back=8)
    for x in range(8, 24, 4):
        p.line(x, -2, x + 2, 1, P.WOOD[2])
        p.line(x + 2, -2, x, 1, P.WOOD[3])
    basket(p, 15, 25)
    pot(p, 23, 25)
    return p, (20, -2)


def hut_gable():
    p = Pic()
    patch(p, 15, 27, 13, 4, seed=3)
    contact(p, 6, 25, 28)
    gable_wall(p, 15, 10, 6, 1.0, 26, STUCCO, 3, even=True)
    beams(p, 6, 17, 20, 10, posts=(0, 5, 14, 19), rails=(0,))
    p.vl(15, 8, 16, P.WOOD[2])
    p.vl(16, 8, 16, P.WOOD[1])
    door(p, 13, 26, 6, 8, i=2, jamb=P.WOOD[1], step=False)
    window(p, 22, 20, 2, 2, frame=P.WOOD[1], sill=None)
    roof_ns(p, 15, 13, 3, 1.0, 13, THATCH, 3, even=True, barge=P.WOOD)
    for x, y in ((12, -10), (19, -10), (13, -11), (18, -11)):
        p.dot(x, y, P.WOOD[3])
    for d in (3, 6, 9):
        p.dots([(15, 3 - d), (16, 3 - d)], P.WOOD[2])
    # lean-to of sticks sheltering a sack
    sack(p, 1, 23)
    crate(p, 24, 23)
    return p, None


# ---- tier 2: cottages

def cottage_side():
    p = Pic()
    contact(p, 3, 28, 28)
    _path(p, 9, 28)
    wall(p, 3, 12, 26, 15, STUCCO, 4, foot=(RUBBLE, 3), foot_h=3)
    beams(p, 3, 12, 26, 12, posts=(0, 5, 12, 18, 25), rails=(11, 3), braces=((13, 10, 17, 4), (24, 10, 19, 4)))
    door(p, 9, 26, 5, 9, R=P.PINE, i=2, jamb=P.WOOD[1], lamp=False)
    window(p, 23, 17, 3, 3, box=True)
    window(p, 17, 17, 3, 3, box=True)
    chimney(p, 22, -13, 12, mat=RUBBLE, b=3)
    roof_ew(p, 1, 30, -5, 12, WOODEN, 3, back=2)
    return p, (24, -14)


def cottage_gable():
    p = Pic()
    contact(p, 4, 27, 28)
    _path(p, 14, 28)
    chimney(p, 22, -8, 14, mat=BRICK, b=2)
    gable_wall(p, 15, 11, 3, 1.0, 26, STUCCO, 4, even=True, foot=(RUBBLE, 3), foot_h=3)
    beams(p, 5, 14, 22, 10, posts=(0, 6, 15, 21), rails=(0, 9), braces=((1, 8, 5, 1), (20, 8, 16, 1)))
    p.vl(15, 5, 13, P.WOOD[1])
    window(p, 14, 7, 4, 4, cross=True)
    door(p, 13, 26, 6, 9, R=P.CLOTH_RED, i=1, jamb=P.WOOD[1])
    window(p, 7, 18, 2, 3, frame=P.WOOD[1])
    window(p, 23, 18, 2, 3, frame=P.WOOD[1])
    roof_ns(p, 15, 14, 0, 1.0, 14, MOSSY, 3, even=True)
    bush(p, 1, 23, 7, 6, dots=P.BLOSSOM[3], seed=2)
    bush(p, 24, 23, 7, 6, dots=P.GOLD[4], seed=5)
    return p, (24, -9)


def cottage_ell():
    p = Pic()
    contact(p, 1, 14, 28)
    contact(p, 14, 29, 26)
    _path(p, 20, 26, 6)
    chimney(p, 3, -10, 12, mat=RUBBLE, b=3)
    wall(p, 9, 10, 21, 15, STUCCO, 4, foot=(RUBBLE, 3), foot_h=2)
    beams(p, 9, 10, 21, 13, posts=(8, 14, 20), rails=(12,), braces=((15, 11, 19, 4),))
    window(p, 25, 16, 3, 3)
    door(p, 18, 24, 5, 8, R=P.ROOF_BLUE, i=2, jamb=P.WOOD[1])
    roof_ew(p, 6, 31, -4, 10, RED, 3, back=2)
    gable_wall(p, 8, 6, 7, 1.0, 26, STUCCO, 4, foot=(RUBBLE, 3), foot_h=2)
    beams(p, 2, 14, 13, 11, posts=(0, 12), rails=(0, 10), braces=((1, 9, 4, 1), (11, 9, 8, 1)))
    window(p, 7, 17, 3, 4, cross=True, box=True)
    p.vl(8, 9, 13, P.WOOD[1])
    roof_ns(p, 8, 9, 4, 1.0, 11, RED, 3)
    barrel(p, 26, 21)
    return p, (5, -11)


# ---- tier 3: townhouses

def _dormer(p, cx, apex, mat, w=4):
    gable_wall(p, cx, w - 1, apex + 2, 1.0, apex + 10, STUCCO, 4)
    window(p, cx - 1, apex + 5, 3, 3)
    roof_ns(p, cx, w, apex, 1.0, 4, mat, 3, shadow=1)


def town_brick():
    p = Pic()
    contact(p, 2, 29, 28)
    _path(p, 14, 28)
    chimney(p, 3, -25, 14, b=2, pot=True)
    chimney(p, 25, -25, 14, b=2)
    wall(p, 2, 1, 28, 26, BRICK, 2, foot=(SMOOTH, 3), foot_h=3)
    quoins(p, 2, 1, 24)
    quoins(p, 29, 1, 24, side=-1, i=3)
    p.hl(2, 29, 13, P.PLASTER[4])
    p.hl(2, 29, 14, P.PLASTER[1])
    for x in (6, 14, 23):
        window(p, x, 5, 3, 5, frame=P.PLASTER[4], sill=P.PLASTER[5], shutters=P.PINE if x != 14 else None, box=x == 14)
    window(p, 6, 17, 3, 5, frame=P.PLASTER[4], sill=P.PLASTER[5], shutters=P.PINE)
    window(p, 23, 17, 3, 5, frame=P.PLASTER[4], sill=P.PLASTER[5], shutters=P.PINE)
    door(p, 13, 26, 5, 9, R=P.PINE, i=2, jamb=P.PLASTER[4], arch=True, lamp=True)
    roof_ew(p, 0, 31, -17, 1, BLUE, 3, back=2)
    _dormer(p, 8, -13, BLUE)
    _dormer(p, 23, -13, BLUE)
    return p, (5, -26)


def town_twin():
    p = Pic()
    contact(p, 2, 29, 28)
    _path(p, 21, 28)
    chimney(p, 14, -27, 16, b=2)
    wall(p, 3, 12, 26, 15, BRICK, 2, foot=(SMOOTH, 3), foot_h=2)
    window(p, 6, 17, 7, 5, frame=P.WOOD[1], cross=True, box=True)
    door(p, 20, 26, 5, 9, R=P.ROOF_BLUE, i=2, jamb=P.WOOD[1], lamp=True)
    for cx, hw in ((8, 7), (23, 7)):
        gable_wall(p, cx, hw, -9, 1.2, 12, STUCCO, 4)
        beams(p, cx - hw, 0, 2 * hw + 1, 13, posts=(0, 2 * hw), rails=(0, 12), braces=((1, 11, 4, 1), (2 * hw - 1, 11, 2 * hw - 4, 1)))
        p.vl(cx, -6, 0, P.WOOD[1])
        window(p, cx - 1, 3, 3, 5, cross=True, box=True)
        roof_ns(p, cx, hw + 1, -12, 1.2, 12, RED, 3)
    for x in (5, 11, 17, 23, 28):
        p.dots([(x, 13), (x, 14)], P.WOOD[3])
    return p, (16, -28)


def town_shop():
    p = Pic()
    contact(p, 3, 28, 28)
    chimney(p, 23, -26, 16, b=2)
    wall(p, 3, 2, 26, 25, STUCCO, 4, foot=(SMOOTH, 3), foot_h=2)
    quoins(p, 3, 2, 23, R=P.ROOF_RED, i=3)
    quoins(p, 28, 2, 23, R=P.ROOF_RED, i=2, side=-1)
    for x in (8, 14, 21):
        window(p, x, 5, 3, 5, arch=True, frame=P.ROOF_RED[2], sill=P.PLASTER[5])
    window(p, 7, 19, 9, 4, frame=P.WOOD[1])
    for x in (9, 12):
        p.vl(x, 19, 22, P.WOOD[1])
    door(p, 20, 26, 5, 8, R=P.WOOD, i=2, jamb=P.WOOD[1])
    r = Pic()
    for i in range(22):
        for j in range(4):
            c = P.CLOTH_RED if i // 2 % 2 == 0 else P.PLASTER
            r.dot(5 + i, 13 + j, c[(3 if j < 3 else 2) + (c is P.PLASTER)])
    p.stamp(r)
    p.shade([(x, y) for x in range(5, 27) for y in (18, 19)])
    roof_ew(p, 1, 30, -16, 2, SLATE, 3, back=0, hip=8, hip_back=7)
    gable_wall(p, 15, 3, -9, 1.0, -1, STUCCO, 4, even=True)
    window(p, 15, -6, 2, 3)
    roof_ns(p, 15, 5, -12, 1.0, 4, SLATE, 3, even=True, shadow=1)
    crate(p, 2, 24)
    basket(p, 8, 26, P.GOLD[3], P.GOLD[4])
    return p, (25, -27)


# ---- tier 4: manors

def _finial(p, x, y):
    p.dots([(x, y - 1), (x, y - 3)], P.GOLD[3])
    p.dot(x, y - 2, P.GOLD[5])
    p.dot(x, y, P.GOLD[2])


def manor_classic():
    p = Pic()
    contact(p, 1, 30, 28)
    _path(p, 14, 28)
    chimney(p, 1, -31, 14, mat=SMOOTH, b=4)
    chimney(p, 27, -31, 14, mat=SMOOTH, b=4)
    wall(p, 1, -7, 30, 34, STUCCO, 4, foot=(SMOOTH, 3), foot_h=4)
    for y in (4, 14):
        p.hl(1, 30, y, P.STONE[5])
        p.hl(1, 30, y + 1, P.STONE[3])
    for x in (5, 24):
        window(p, x, -4, 3, 6, frame=P.STONE[2], shutters=P.ROOF_BLUE)
        window(p, x, 7, 3, 5, frame=P.STONE[2], shutters=P.ROOF_BLUE)
        window(p, x, 17, 3, 5, frame=P.STONE[2], arch=True)
    roof_ew(p, -1, 32, -26, -7, BLUE, 3, back=0, hip=9, hip_back=9)
    # projecting central bay under its own pediment
    gable_wall(p, 15, 6, -14, 0.8, 26, STUCCO, 5, even=True, foot=(SMOOTH, 4), foot_h=4)
    window(p, 14, -7, 4, 7, frame=P.STONE[2], arch=True, cross=True)
    window(p, 14, 5, 4, 6, frame=P.STONE[2], cross=True)
    p.rect(11, 13, 10, 1, P.STONE[5])
    p.hl(11, 20, 14, P.STONE[1])
    for x in range(11, 21, 2):
        p.dot(x, 12, P.STONE[5])
        p.dot(x, 11, P.STONE[4])
    door(p, 13, 26, 6, 10, R=P.CLOTH_RED, i=1, jamb=P.STONE[4], lamp=False)
    for x in (10, 21):
        p.vl(x, 15, 25, P.STONE[5])
        p.vl(x + 1, 15, 25, P.STONE[3])
    lantern(p, 11, 18)
    lantern(p, 20, 18)
    roof_ns(p, 15, 8, -17, 0.8, 7, BLUE, 3, even=True, barge=P.STONE)
    _finial(p, 8, -27)
    _finial(p, 23, -27)
    hedge(p, 1, 24, 9, 5, seed=1)
    hedge(p, 23, 24, 8, 5, seed=2)
    flowers(p, 2, 24, 7, 1, 3, 0.5)
    flowers(p, 24, 24, 6, 1, 4, 0.5)
    return p, (3, -32)


def manor_turret():
    p = Pic()
    contact(p, 1, 31, 28)
    _path(p, 9, 28)
    chimney(p, 3, -30, 16, b=2)
    wall(p, 1, -4, 24, 31, BRICK, 2, foot=(RUBBLE, 3), foot_h=4)
    quoins(p, 1, -4, 27)
    for y in (6, 7):
        p.hl(1, 24, y, P.PLASTER[4 if y == 6 else 1])
    for x in (4, 11):
        window(p, x, -1, 3, 5, frame=P.PLASTER[4], sill=P.PLASTER[5], cross=False)
        window(p, x, 9, 3, 5, frame=P.PLASTER[4], sill=P.PLASTER[5], box=True)
    window(p, 3, 19, 2, 4, frame=P.PLASTER[4], sill=P.PLASTER[5])
    door(p, 8, 26, 6, 9, R=P.WOOD, i=2, jamb=P.STONE[4], lamp=True)
    roof_ew(p, -1, 26, -22, -4, RED, 3, back=2)
    gable_wall(p, 8, 4, -14, 1.2, -5, BRICK, 2)
    window(p, 7, -10, 3, 4, frame=P.PLASTER[4], sill=P.PLASTER[5], arch=True)
    roof_ns(p, 8, 6, -18, 1.2, 5, RED, 3, shadow=1)
    # corner turret
    tower(p, 24, 6, -14, 26, RUBBLE, 4, curve=2)
    p.hl(18, 30, 5, P.STONE[5])
    p.hl(18, 30, 6, P.STONE[1])
    for y in (-9, 9):
        window(p, 23, y, 3, 6, arch=True, frame=P.STONE[1], sill=P.STONE[5])
        p.dots([(20, y + 1), (20, y + 2), (20, y + 3)], P.DEEP[2], P.WINDOW_LIT[1])
    cone(p, 24, 8, -36, -14, RED, 3, curve=2)
    _finial(p, 24, -37)
    hedge(p, 0, 25, 6, 4, seed=4)
    bush(p, 19, 24, 9, 6, P.BLOSSOM, seed=3)
    return p, (5, -31)


def manor_dutch():
    p = Pic()
    contact(p, 1, 30, 28)
    _path(p, 14, 28)
    chimney(p, 25, -31, 16, mat=SMOOTH, b=4)
    wall(p, 1, 0, 30, 27, STUCCO, 4, foot=(SMOOTH, 3), foot_h=3)
    window(p, 4, 6, 3, 6, frame=P.WOOD[1], shutters=P.CLOTH_RED)
    window(p, 25, 6, 3, 6, frame=P.WOOD[1], shutters=P.CLOTH_RED)
    window(p, 3, 18, 4, 5, frame=P.WOOD[1], cross=True, box=True)
    window(p, 25, 18, 4, 5, frame=P.WOOD[1], cross=True, box=True)
    roof_ew(p, -1, 32, -19, 0, PURPLE, 1, back=2)
    for x in (4, 26):
        _dormer(p, x, -13, tiles(P.MAGIC), 3)
    # stepped brick frontispiece
    r = Pic()
    for i, half in enumerate((2, 2, 4, 4, 4, 6, 6, 6, 8, 8, 8)):
        r.fill(15 - half, -30 + i * 2, half * 2 + 2, 2, BRICK, 2, 0, -60)
    r.fill(7, -8, 18, 35, BRICK, 2, 0, -60)
    p.stamp(r)
    for half, y in ((2, -30), (4, -26), (6, -20), (8, -14)):
        for x in range(15 - half, 17 + half):
            if y == -30 or abs(x - 15.5) > half - 2:
                p.dot(x, y, P.STONE[5])
    window(p, 14, -22, 4, 5, frame=P.PLASTER[4], sill=P.PLASTER[5], arch=True, cross=True)
    for y in (-11, 1):
        for x in (9, 14, 20):
            window(p, x, y, 3 + (x == 14), 7, frame=P.PLASTER[4], sill=P.PLASTER[5], cross=x == 14)
    for y in (-14 + 1, 10, 11):
        p.hl(7, 24, y, P.PLASTER[4] if y != 11 else P.PLASTER[1])
    door(p, 13, 26, 6, 11, R=P.ROOF_BLUE, i=2, jamb=P.STONE[5])
    p.hl(11, 20, 13, P.GOLD[3])
    lantern(p, 10, 17)
    lantern(p, 21, 17)
    _finial(p, 15, -31)
    pot(p, 8, 23)
    pot(p, 20, 23)
    for x in (9, 21):
        bush(p, x - 1, 19, 6, 5, dots=P.BLOSSOM[3], seed=x)
    return p, (27, -32)


VARIANTS = [
    [hut_round, hut_log, hut_gable],
    [cottage_side, cottage_gable, cottage_ell],
    [town_brick, town_twin, town_shop],
    [manor_classic, manor_turret, manor_dutch],
]


def add(atlas):
    for t, row in enumerate(VARIANTS, 1):
        for v, fn in enumerate(row):
            pic, smoke = fn()
            emit(atlas, f"b/house/t{t}/v{v}", pic, 2, smoke=smoke)
    pic, smoke = cottage_side()
    emit(atlas, "b/house", pic, 2, smoke=smoke)
