"""The shipyard: a boat shed, a slip with a hull taking shape on it, and everything that goes into one."""

import palette as P
from buildings_kit import (BOARDS, COBBLE, RUBBLE, Pic, beams, contact, door, emit, flag, hanging, lantern, nz, roof_ew, tiles, wall, window,
                           yard)
from buildings_props import barrel, crate, fire, log_pile, plank_stack, pot, wheel

SLATE = tiles(P.WATER)


def frames_on_slip(p, f):
    """Keel, ribs and the first strakes of a ship, bow to the west."""
    # Greased timbers under the keel.
    for x in range(6, 42, 6):
        for y in range(38, 45):
            p.dot(x, y, P.WOOD[2])
            p.dot(x + 1, y, P.WOOD[1])
        p.dot(x, 38, P.WOOD[4])
    ribs = Pic()
    for i, x in enumerate(range(9, 40, 3)):
        u = (x - 9) / 30
        top = 23 - round(4 * max(0, 0.3 - u) / 0.3) - round(2 * max(0, u - 0.8) / 0.2)
        # The far side is open; daylight shows between the ribs.
        for y in range(top, 40):
            ribs.dot(x, y, P.WOOD[5 if y == top else 4 if i % 2 else 3])
            ribs.dot(x + 1, y, P.WOOD[1])
    p.stamp(ribs)
    keel = Pic()
    for x in range(5, 44):
        u = (x - 5) / 38
        rise = round(9 * max(0, 0.16 - u) / 0.16) if u < 0.16 else 0
        for j in range(2):
            keel.dot(x, 40 - rise + j, P.WOOD[4 - j])
        # Planked from the keel upwards, further along astern.
        high = 4 + (3 if x > 18 else 0) + (3 if x > 30 else 0)
        for y in range(40 - high, 40):
            if u > 0.12:
                keel.dot(x, y, P.WOOD[5 if y == 40 - high else 2 if (40 - y) % 3 == 0 else 4 if nz(x // 6, y // 3, 5) > 0.5 else 3])
    keel.vl(43, 21, 40, P.WOOD[4])
    keel.vl(44, 21, 40, P.WOOD[2])
    p.stamp(keel)
    # A shipwright's hammer, rising and falling.
    x, y = 24, 31
    man = Pic()
    man.rect(x, y - 3, 3, 4, P.ROOF_BLUE[3])
    man.vl(x + 2, y - 3, y, P.ROOF_BLUE[1])
    man.rect(x, y - 6, 3, 3, P.SKIN[0][2])
    man.hl(x, x + 2, y - 7, P.ROOF_THATCH[4])
    p.stamp(man)
    swing = ((4, -8), (5, -6), (5, -3), (5, -5))[f]
    p.line(x + 3, y - 3, x + swing[0], y + swing[1], P.WOOD[4])
    p.dots([(x + swing[0], y + swing[1] - 1), (x + swing[0] + 1, y + swing[1] - 1)], P.METAL[4])
    if f == 2:
        p.dots([(x + 7, y - 4), (x + 6, y - 6)], P.GOLD[5])


def shipyard(f):
    p = Pic()
    yard(p, 0, 14, 48, 34, seed=311, R=P.SAND, b=3)
    for y in range(40, 48):
        for x in range(2, 46):
            if (x + y) % 9 < 7 and nz(x // 3, y, 12) > 0.35:
                p.dot(x, y, BOARDS(y, x, 3))
    # shed along the north side
    contact(p, 1, 34, 17)
    wall(p, 1, -2, 33, 19, BOARDS, 3, foot=(RUBBLE, 3), foot_h=3)
    beams(p, 1, -2, 33, 16, posts=(0, 11, 22, 32), rails=())
    # The wide doors stand open on ropes and spars.
    r = Pic()
    for y in range(4, 17):
        for x in range(14, 23):
            r.dot(x, y, P.WOOD[0] if (x - 14) % 4 else P.WOOD[1])
    p.stamp(r)
    p.dots([(x, 9) for x in range(15, 22)] + [(x, 12) for x in range(16, 21)], P.ROOF_THATCH[3])
    window(p, 5, 5, 4, 4, cross=True)
    window(p, 27, 5, 4, 4, cross=True)
    roof_ew(p, -1, 36, -18, -2, SLATE, 2, back=2)
    hanging(p, 23, 0, 4, 8, emblem=False, rod=False)
    flag(p, 3, -18, f, h=9, w=7, tall=4)
    lantern(p, 12, 4)
    # sheer-legs crane with a plank on its hook
    r = Pic()
    r.line(37, 22, 41, -12, P.WOOD[4])
    r.line(38, 22, 42, -12, P.WOOD[2])
    r.line(46, 22, 42, -12, P.WOOD[3])
    p.stamp(r)
    p.vl(41, -10, 4 + f % 2, P.PLASTER[2])
    q = Pic()
    q.rect(35, 5 + f % 2, 12, 2, P.WOOD[4])
    q.hl(35, 46, 6 + f % 2, P.WOOD[2])
    p.stamp(q)
    frames_on_slip(p, f)
    plank_stack(p, 1, 27, 9, 3)
    barrel(p, 1, 40)
    # pitch pot over a fire
    fire(p, 41, 47, f, 4)
    pot(p, 39, 43, P.METAL)
    crate(p, 33, 15)
    return p


def add(atlas):
    emit(atlas, "b/shipyard", [shipyard(f) for f in range(4)], 3, 5, smoke=(43, 38))
