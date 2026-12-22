"""Buildings for living with the wild: cistern, fire watch, hunting lodge, forester's lodge and levee."""

import palette as P
from buildings_kit import (BOARDS, COBBLE, LOGS, RED, RUBBLE, THATCH, WOODEN, Pic, at, contact, door, emit, flag, gable_wall, lantern, nz,
                           patch, roof_ew, roof_ns, tiles, tower, wall, window, yard)
from buildings_props import barrel, bush, log_pile, plank_stack, rock


def _posts(p, xs, y0, y1):
    for x in xs:
        r = Pic()
        r.vl(x, y0, y1, P.WOOD[4])
        r.vl(x + 1, y0, y1, P.WOOD[2])
        p.stamp(r)


def cistern(f):
    """A round stone basin under a tiled canopy, fed by the gutters of a well house."""
    p = Pic()
    yard(p, 0, 12, 32, 20, COBBLE, 3, seed=61, rag=3)
    contact(p, 2, 14, 13)
    # well house with a gutter
    wall(p, 2, 1, 12, 13, RUBBLE, 3)
    door(p, 5, 13, 5, 8, R=P.ROOF_BLUE, i=2, jamb=P.STONE[1], step=False)
    roof_ew(p, 0, 16, -11, 1, tiles(P.ROOF_BLUE), 3, back=2)
    r = Pic()
    r.line(15, 3, 21, 9, P.METAL[4])
    r.line(15, 4, 21, 10, P.METAL[2])
    p.stamp(r)
    # basin
    r = Pic()
    r.ellipse(20, 20, 11, 6.5, P.STONE[5])
    for x in range(9, 32):
        for y in range(20, 29):
            dx = (x - 20) / 11.3
            if abs(dx) <= 1 and y <= 24 + 4.2 * (1 - dx * dx) ** 0.5:
                r.dot(x, y, RUBBLE(x, y, 4 if dx < -0.4 else 3 if dx < 0.4 else 2))
    p.stamp(r)
    r = Pic()
    r.ellipse(20, 20, 9.4, 5, lambda dx, dy: P.STONE[1] if dy < -0.55 else P.WATER[2] if dy < -0.25 else P.WATER[3])
    p.blit(r)
    for i, (x, y, w) in enumerate(((14, 21, 4), (21, 19, 5), (17, 23, 5), (24, 22, 3))):
        k = (i + f) % 4
        if k < 3:
            p.hl(x + k, x + k + w - 1 - (k == 2), y, P.WATER[5 if k == 1 else 4])
    # falling water and its ring
    for y in range(10, 18):
        p.dot(21 + (y + f) % 2, y, P.WATER[5 if (y + f) % 3 else 4])
    p.dots([(19, 18), (24, 18), (20 + f % 2, 17), (23 - f % 2, 17)], P.WATER[5])
    # steps and a pail
    p.art(27, 27, "4555\n3444\n2333", P.STONE)
    p.art(3, 23, ".K..K.\nK....K\nK4543K\nK3432K\nK4332K\n.KKKK.", P.WOOD)
    return p


def fire_watch(f):
    """A bell on a lattice tower, a ladder and forty buckets, of which one can see four."""
    p = Pic()
    yard(p, 0, 7, 16, 9, seed=71, rag=2)
    contact(p, 2, 13, 14)
    r = Pic()
    for x, lean in ((3, 0.09), (11, -0.09)):
        for y in range(-16, 14):
            o = round((13 - y) * lean * 0.7)
            r.dot(x + o, y, P.WOOD[4])
            r.dot(x + 1 + o, y, P.WOOD[2])
    for y0 in (-12, 0):
        r.line(5, y0, 11, y0 + 10, P.WOOD[3])
        r.line(11, y0, 5, y0 + 10, P.WOOD[2])
    for y in (-2, 9):
        r.hl(4, 12, y, P.WOOD[4])
    p.stamp(r)
    # ladder
    r = Pic()
    r.vl(13, -14, 14, P.WOOD[5])
    r.vl(15, -14, 14, P.WOOD[3])
    for y in range(-13, 14, 3):
        r.dot(14, y, P.WOOD[4])
    p.stamp(r)
    # platform with a rail, the watchman and the bell
    r = Pic()
    r.rect(1, -17, 14, 2, P.WOOD[4])
    r.hl(1, 14, -15, P.WOOD[2])
    p.stamp(r)
    r = Pic()
    r.art(4, -27, ".33.\n3443\n.pp.\n4334\n4334\n.22.", P.CLOTH_RED, p=P.SKIN[0][3])
    p.stamp(r)
    swing = (0, 1, 0, -1)[f]
    r = Pic()
    r.art(9 + swing, -26, ".44.\n3543\n3543\n34432", P.GOLD)
    r.dot(11 + swing * 2, -22, P.WOOD[1])
    p.stamp(r)
    for x in (1, 14):
        p.vl(x, -28, -18, P.WOOD[3])
    p.hl(1, 14, -19, P.WOOD[4])
    roof_ew(p, -1, 17, -36, -29, RED, 3, back=1)
    flag(p, 8, -36, f, h=7, w=5, tall=3)
    # buckets in a row
    for i, x in enumerate((0, 4, 8)):
        q = Pic()
        q.art(x, 11 + (i == 1), "555\n343\n343", P.WOOD, **{"5": P.WATER[4]})
        p.stamp(q)
    return p


def hunting_lodge():
    """Logs, antlers and a rack of hides. The dog is out."""
    p = Pic()
    yard(p, 0, 16, 32, 16, seed=81)
    contact(p, 2, 21, 24)
    gable_wall(p, 11, 9, 3, 0.9, 23, LOGS, 3, even=True, foot=(RUBBLE, 3))
    door(p, 8, 23, 6, 10, R=P.WOOD, i=1, jamb=P.WOOD[4], lamp=True)
    window(p, 16, 15, 2, 3)
    roof_ns(p, 11, 12, -1, 0.9, 13, THATCH, 2, even=True)
    # a great pair of antlers on the gable
    q = Pic()
    q.art(5, 3, "5...5..5...5\n55.5....5.55\n.555....555.\n..555..555..\n....5445....\n.....33.....", P.PLASTER)
    p.stamp(q)
    # stretched hides
    for x, w, R in ((22, 5, P.WOOD), (28, 4, P.EARTH)):
        r = Pic()
        r.vl(x - 1, 6, 21, P.WOOD[4])
        r.vl(x + w, 6, 21, P.WOOD[2])
        r.hl(x - 1, x + w, 7, P.WOOD[4])
        r.hl(x - 1, x + w, 18, P.WOOD[3])
        p.stamp(r)
        for y in range(9, 17):
            for i in range(w):
                if (y in (9, 16)) and i in (0, w - 1) or y == 12 and i == 0:
                    continue
                p.dot(x + i, y, at(R, 4 - (i > w // 2) - (nz(i, y, 3) > 0.8)))
    # bow against the wall, quiver and a haunch over the fire pit
    r = Pic()
    for y, x in enumerate((1, 0, 0, 0, 0, 0, 0, 1)):
        r.dot(1 + x, 14 + y, P.WOOD[4])
    p.stamp(r)
    p.vl(3, 14, 21, P.PLASTER[4])
    for x, y in ((21, 28), (24, 30), (27, 29), (29, 26), (20, 25)):
        rock(p, x, y - 1, big=False)
    q = Pic()
    q.hl(20, 30, 24, P.WOOD[3])
    q.art(23, 22, ".33..\n34433\n34432\n.22..", P.CLOTH_RED)
    p.stamp(q)
    p.dots([(23, 27), (25, 28), (26, 27)], P.FIRE[3])
    p.dots([(24, 27), (25, 27)], P.FIRE[4])
    log_pile(p, 2, 31, 3, 2)
    return p


def _sapling(p, x, y, R, h=6):
    p.vl(x, y - 2, y, P.WOOD[2])
    for j in range(h):
        w = (0, 1, 0, 1, 2, 1, 2)[j]
        for i in range(-w, w + 1):
            p.dot(x + i, y - h + j - 1, at(R, 4 if i < 0 else 3 if i == 0 else 2))


def forester_lodge():
    """A shingled hut in a nursery of small trees, with a spade that has seen some use."""
    p = Pic()
    # nursery beds
    for y in range(4, 32):
        for x in range(0, 32):
            if min(x, 31 - x) + min(y - 4, 31 - y) < 2:
                continue
            n = nz(x, y, 91)
            row = y % 7
            p.dot(x, y, at(P.EARTH, 3 if row < 2 else 2 if row < 5 else 1) if n > 0.05 else P.EARTH[3])
    for y in (17, 24, 31):
        for i, x in enumerate(range(21, 32, 5)):
            _sapling(p, x + (y % 2), y - 1, (P.FOLIAGE, P.PINE, P.MEADOW)[(i + y) % 3], 5 + (i + y) % 2)
    for i, x in enumerate(range(2, 20, 5)):
        _sapling(p, x, 31, (P.PINE, P.FOLIAGE)[i % 2], 5)
    contact(p, 2, 17, 23)
    wall(p, 2, 9, 16, 14, BOARDS, 3, foot=(RUBBLE, 3))
    door(p, 5, 22, 5, 9, R=P.PINE, i=2, jamb=P.WOOD[4], step=False)
    window(p, 13, 13, 3, 3, box=True)
    roof_ew(p, -1, 20, -7, 9, tiles(P.FOLIAGE, 3, 4), 2, back=2)
    for i in range(9):     # moss, and one birch that came by itself
        x, y = int(nz(i, 4) * 18), int(nz(i, 6) * 13) - 5
        p.dot(x, y, (P.MEADOW[4], P.FOLIAGE[4], P.MEADOW[5])[i % 3])
    q = Pic()
    q.art(4, -17, "..34..\n.3454.\n344543\n244432\n.2332.\n..1b..\n..1b..\n..1b..", P.MEADOW, b=P.PLASTER[4])
    p.stamp(q)
    # spade and watering can
    p.line(18, 14, 20, 23, P.WOOD[4])
    p.art(19, 22, "454\n343\n.2.", P.METAL)
    q = Pic()
    q.art(13, 26, "..44..\n4.5443\n.44332\n..3322", P.METAL)
    p.stamp(q)
    return p


def levee():
    """Packed earth behind stakes, grassed over on the dry side."""
    p = Pic()
    r = Pic()
    for y in range(1, 16):
        for x in range(0, 16):
            d = abs(y - 7)
            edge = min(x, 15 - x)
            if edge == 0 and (y < 4 or y > 12):
                continue
            n = nz(x, y, 101)
            if y <= 5:
                c = at(P.GRASS, 4 if y < 3 else 3 if n > 0.2 else 2)
            elif y <= 8:
                c = at(P.EARTH, 4 if y == 6 else 3 + (n > 0.9) - (n < 0.12))
            else:
                c = at(P.EARTH, 2 - (n < 0.2) if d < 5 else 1)
            r.dot(x, y - 4, c)
    p.stamp(r)
    # stakes with withies between them
    for y in range(5, 11):
        for x in range(1, 15):
            p.dot(x, y, P.WOOD[(4, 3, 2)[(y + (x // 3) % 2) % 3]])
    for x in (1, 5, 9, 13):
        s = Pic()
        s.vl(x, 2, 12, P.WOOD[4])
        s.vl(x + 1, 3, 12, P.WOOD[2])
        s.dot(x, 1, P.WOOD[5])
        p.stamp(s)
    rock(p, 3, 13, big=False)
    rock(p, 10, 14, big=False)
    p.dots([(4, -1), (11, 0), (7, -2)], P.GRASS[5])
    return p


def add(atlas):
    def four(fn):
        return [fn(i) for i in range(4)]
    emit(atlas, "b/cistern", four(cistern), 2, 5)
    emit(atlas, "b/fire_watch", four(fire_watch), 1, 3)
    emit(atlas, "b/hunting_lodge", hunting_lodge(), 2, smoke=(25, 20))
    emit(atlas, "b/forester_lodge", forester_lodge(), 2)
    emit(atlas, "b/levee", levee(), 1)
