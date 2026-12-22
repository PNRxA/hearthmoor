"""Military and infrastructure: barracks to siege works, walls, gates, docks and the trading post."""

import math

import palette as P
from buildings_kit import (BOARDS, BRICK, COBBLE, LOGS, RUBBLE, SMOOTH, STUCCO, THATCH, WOODEN, Pic, at, battlement, beams, cone,
                           contact, door, emit, flag, gable_wall, hanging, lantern, nz, patch, quoins, roof_ew, roof_ns, tiles, tower,
                           wall, window, yard)
from buildings_props import (barrel, crate, fence_h, fence_v, fire, hay, log_pile, plank_stack, pot, sack, wheel)
from buildings_work import dark, posts

MAROON = tiles(P.CLOTH_RED)
STEEL = tiles(P.METAL)


def dummy(p, x, y):
    """Straw training dummy; (x, y) is the foot."""
    r = Pic()
    r.art(x - 4, y - 13, "...44...\n..4543..\n..3432..\n...11...\n22222222\n.144431.\n..5443..\n..4432..\n..3422..\n...11...\n...11...\n...11...\n..1111..", P.ROOF_THATCH, **{"1": P.WOOD[1], "2": P.WOOD[3]})
    p.stamp(r)


def shield(p, x, y, R=P.TEAM):
    r = Pic()
    k = len(R) > 4
    r.art(x, y, ".222.\n22321\n23431\n22321\n.211.", [at(R, i + k) for i in range(4)], **{"4": P.GOLD[4]})
    p.stamp(r)


def weapon_rack(p, x, y, n=4):
    for i in range(n):
        q = x + 1 + i * 3
        p.vl(q, y - 11, y, P.WOOD[4])
        p.vl(q + 1, y - 10, y, P.WOOD[1])
        p.dots([(q, y - 13), (q, y - 12), (q + 1, y - 12)], P.METAL[5])
        p.dot(q + 1, y - 11, P.METAL[3])
    r = Pic()
    r.hl(x, x + n * 3, y - 3, P.WOOD[4])
    r.hl(x, x + n * 3, y - 2, P.WOOD[2])
    p.stamp(r)


# ---------------------------------------------------------------- barracks and friends

def barracks(f):
    p = Pic()
    yard(p, 0, 20, 48, 28, seed=201, b=3)
    patch(p, 24, 37, 14, 7, P.SAND, 2, seed=9)
    contact(p, 1, 46, 23)
    wall(p, 8, 2, 38, 21, STUCCO, 3, foot=(RUBBLE, 3), foot_h=5)
    beams(p, 8, 2, 38, 16, posts=(10, 19, 28, 37), rails=(15,))
    door(p, 24, 22, 8, 12, R=P.WOOD, i=1, jamb=P.STONE[4])
    p.vl(27, 12, 22, P.WOOD[0])
    for x in (20, 41):
        window(p, x, 7, 3, 4, cross=True)
    shield(p, 33, 8)
    roof_ew(p, 6, 48, -15, 2, MAROON, 2, back=2)
    for x in (26, 36):      # roof vents
        gable_wall(p, x, 2, -9, 1.0, -4, BOARDS, 2)
        roof_ns(p, x, 4, -12, 1.0, 3, MAROON, 2, shadow=0)
    # keep at the west end
    wall(p, 0, -12, 17, 36, RUBBLE, 3, foot=(SMOOTH, 2), foot_h=2, east=2)
    quoins(p, 0, -12, 34)
    r = Pic()
    r.rect(-1, -20, 19, 9, P.STONE[2])
    r.fill(-1, -13, 19, 4, SMOOTH, 4)
    p.stamp(r)
    p.rect(1, -18, 15, 5, P.STONE[1])
    battlement(p, -1, 17, -20, step=4, h=3, tooth=3)
    battlement(p, -1, 17, -13, step=4, h=4, tooth=3)
    for x in (3, 12):
        p.vl(x, 3, 8, P.INK)
        p.hl(x - 1, x + 1, 5, P.INK)
    hanging(p, 6, -5, 5, 16)
    door(p, 6, 23, 5, 8, R=P.METAL, i=1, jamb=P.STONE[5])
    flag(p, 8, -15, f, h=18, w=9, tall=6)
    # drill yard
    dummy(p, 14, 43)
    dummy(p, 24, 45)
    dummy(p, 34, 42)
    weapon_rack(p, 36, 34, 3)
    barrel(p, 1, 27)
    crate(p, 1, 34)
    for x in range(0, 48, 4):   # palisade
        if 18 < x < 29:
            continue
        r = Pic()
        r.art(x, 41, ".5.\n454\n443\n443\n443\n332\n332", P.WOOD)
        p.stamp(r)
    return p


def target(p, x, y):
    """Straw butt with a painted target; (x, y) is its foot."""
    p.line(x - 4, y, x - 2, y - 8, P.WOOD[2])
    p.line(x + 4, y, x + 2, y - 8, P.WOOD[1])
    r = Pic()

    def ring(dx, dy):
        d = math.hypot(dx, dy)
        return P.GOLD[4] if d < 0.28 else P.CLOTH_RED[3] if d < 0.52 else P.PLASTER[5] if d < 0.75 else P.ROOF_BLUE[2] if d < 0.9 else P.ROOF_THATCH[3]
    r.ellipse(x, y - 8, 4.5, 4.5, ring)
    p.stamp(r)


def arrow(p, x, y, long=True):
    p.line(x, y, x + 2, y - 2, P.WOOD[4])
    p.dots([(x + 3, y - 3), (x + 2, y - 3), (x + 3, y - 2)], P.PLASTER[5])


def archery_range(f):
    p = Pic()
    for y in range(4, 47):
        for x in range(0, 48):
            if min(x, 47 - x) + min(y - 4, 46 - y) < 3:
                continue
            n = nz(x, y, 71)
            p.dot(x, y, at(P.MEADOW, 3 + (n > 0.93) - (n < 0.07) - (x // 8 % 2 == 0 and n < 0.5 and y > 18)))
    # backstop
    for x in range(0, 48, 4):
        r = Pic()
        r.art(x, -2, ".5.\n454\n443\n443\n443\n443\n442\n332\n332\n221", P.WOOD)
        p.stamp(r)
    r = Pic()
    r.rect(0, 2, 48, 2, P.WOOD[2])
    r.hl(0, 47, 2, P.WOOD[4])
    p.stamp(r)
    target(p, 23, 18)
    target(p, 42, 18)
    target(p, 32, 15)
    arrow(p, 30, 7)
    arrow(p, 42, 10)
    arrow(p, 27, 24)
    arrow(p, 36, 21)
    # shooting line
    for x in range(18, 46, 2):
        p.dot(x, 34, P.PLASTER[4])
        p.dot(x + 1, 34, P.PLASTER[3])
    # fletcher's lodge
    contact(p, 1, 15, 36)
    gable_wall(p, 7, 7, 6, 1.0, 34, LOGS, 3, even=True, foot=(RUBBLE, 3), foot_h=3)
    window(p, 6, 13, 4, 4, cross=True)
    door(p, 5, 34, 6, 10, R=P.PINE, i=1, jamb=P.WOOD[4])
    hanging(p, 1, 20, 3, 9, emblem=False)
    hanging(p, 13, 20, 3, 9, emblem=False)
    roof_ns(p, 7, 10, 3, 1.0, 16, tiles(P.PINE), 3, even=True)
    # bow stand and quivers
    posts(p, (20, 42), 28, 41)
    r = Pic()
    r.rect(18, 31, 28, 2, P.WOOD[4])
    r.hl(18, 45, 32, P.WOOD[2])
    p.stamp(r)
    for x in (24, 30, 36):
        p.art(x, 27, "5...\n.4..\n..4.\n..4.\n..4.\n..4.\n..4.\n.4..\n5...", P.WOOD)
        p.vl(x, 28, 34, P.PLASTER[3])
    barrel(p, 26, 38)
    for i, x in enumerate((27, 29, 31)):
        p.vl(x, 34 + i % 2, 38, P.WOOD[4])
        p.dots([(x, 33 + i % 2), (x, 34 + i % 2)], (P.CLOTH_RED[3], P.PLASTER[5], P.GOLD[4])[i])
    hay(p, 5, 38)
    flag(p, 45, 45, f, h=20, w=8, tall=5)
    return p


def horse_head(p, x, y, R, flip=False, nod=0):
    r = Pic()
    r.art(x, y + nod, "..1.1.\n.13431\n1344K1\n1334431\n12344455\n1233.55\n12332..", R, **{"5": R[5] if len(R) > 5 else R[-1]}, flip=flip)
    p.stamp(r)


def stable(f):
    p = Pic()
    yard(p, 0, 18, 48, 30, seed=211)
    contact(p, 1, 46, 24)
    wall(p, 1, 0, 46, 24, BOARDS, 3, foot=(RUBBLE, 3), foot_h=2)
    for i, x in enumerate((3, 14, 36)):
        r = Pic()
        r.rect(x, 5, 8, 18, P.INK_SOFT)
        p.stamp(r, P.PLASTER[4])
        coat = (P.AUTUMN, P.ROOF_THATCH, P.PLASTER)[i]
        horse_head(p, x + 1, 9, coat, flip=i == 1, nod=(f == i))
        r = Pic()
        r.rect(x, 16, 8, 8, P.WOOD[3])
        r.line(x, 17, x + 7, 23, P.WOOD[5])
        r.line(x + 7, 17, x, 23, P.WOOD[5])
        r.hl(x, x + 7, 16, P.WOOD[5])
        p.stamp(r)
    # carriage gable in the middle
    gable_wall(p, 28, 6, -9, 1.0, 23, BOARDS, 3, even=True)
    r = Pic()
    r.rect(24, 8, 10, 16, P.INK_SOFT)
    r.rect(24, 8, 10, 6, P.INK)
    p.stamp(r, P.PLASTER[4])
    p.art(24, 19, "..34443...\n.3454443..\n3443443432\n2343332321\n1232221211", P.ROOF_THATCH)
    roof_ew(p, -1, 48, -15, 0, THATCH, 3, back=2)
    lantern(p, 24, 9)
    lantern(p, 33, 9)
    gable_wall(p, 28, 6, -8, 1.0, 7, BOARDS, 3, even=True)
    r = Pic()    # horseshoe
    r.art(26, -2, ".444.\n44.33\n4...3\n4...3\n33.22", P.METAL)
    p.stamp(r)
    roof_ns(p, 28, 9, -11, 1.0, 7, THATCH, 3, even=True)
    # paddock
    fence_h(p, 0, 16, 46)
    fence_h(p, 32, 46, 46)
    fence_v(p, 0, 30, 45)
    fence_v(p, 46, 30, 45)
    hay(p, 4, 31)
    hay(p, 9, 34)
    hay(p, 6, 27)
    r = Pic()
    r.rect(33, 33, 11, 2, P.WATER[4])
    r.hl(33, 43, 33, P.WATER[2])
    r.rect(33, 35, 11, 3, P.WOOD[3])
    p.stamp(r)
    # a saddled jump rail
    for i in range(12):
        p.dot(19 + i, 37, P.CLOTH_RED[3] if i // 3 % 2 else P.PLASTER[5])
        p.dot(19 + i, 38, P.CLOTH_RED[1] if i // 3 % 2 else P.PLASTER[2])
    posts(p, (18, 31), 34, 42)
    flag(p, 2, -14, f, h=12, w=8, tall=5)
    flag(p, 45, -14, f + 1, h=12, w=8, tall=5)
    return p


def catapult(p, x, y, f=0):
    """Half-built catapult; (x, y) is the south-west wheel."""
    r = Pic()
    r.rect(x, y - 6, 20, 3, P.WOOD[3])
    r.hl(x, x + 19, y - 6, P.WOOD[5])
    p.stamp(r)
    r = Pic()
    r.line(x + 6, y - 6, x + 11, y - 18, P.WOOD[4], 2)
    r.line(x + 15, y - 6, x + 11, y - 18, P.WOOD[2], 2)
    p.stamp(r)
    r = Pic()
    r.line(x + 17, y - 5, x - 1, y - 20, P.WOOD[5])
    r.line(x + 17, y - 4, x - 1, y - 19, P.WOOD[3])
    r.art(x - 5, y - 24, ".444.\n45554\n33333\n.222.", P.WOOD)
    p.stamp(r)
    p.dots([(x + 15, y - 7), (x + 16, y - 7), (x + 17, y - 7), (x + 15, y - 5), (x + 17, y - 5)], P.PLASTER[4])
    wheel(p, x + 3, y - 1, 4)
    wheel(p, x + 17, y - 1, 4)


def siege_workshop(f):
    p = Pic()
    yard(p, 0, 14, 48, 34, seed=221)
    contact(p, 1, 46, 26)
    # great open hall
    dark(p, 3, -2, 42, 26)
    r = Pic()     # drawing board and gear inside
    r.rect(33, 6, 9, 7, P.ROOF_BLUE[2])
    p.stamp(r, P.WOOD[3])
    p.art(34, 7, "5.555.5\n.5...5.\n5.5.5.5\n.55555.", P.WATER)
    g = Pic()
    for k in range(8):
        a = math.pi / 4 * (k + f / 4)
        g.dot(round(10 + math.cos(a) * 5), round(9 + math.sin(a) * 5), P.METAL[3])
    g.ellipse(10, 9, 4, 4, lambda dx, dy: P.METAL[3] if dx * dx + dy * dy > 0.3 else P.METAL[1])
    g.dot(10, 9, P.METAL[5])
    p.stamp(g)
    plank_stack(p, 31, 23, 12, 3)
    lantern(p, 20, 3)
    lantern(p, 31, 3)
    posts(p, (1, 45), -4, 25)
    p.stamp(_beam(2, -2, 46, 3))
    p.vl(26, 1, 6, P.METAL[3])
    p.art(25, 7, "bcc\nb.c\n..c\nbc.", P.METAL)
    gable_wall(p, 23, 22, -24, 0.75, -4, BOARDS, 2, even=True)
    for x in (12, 35):
        p.rect(x - 1, -11, 3, 5, P.INK)
    roof_ns(p, 23, 26, -26, 0.75, 13, STEEL, 2, even=True)
    gear = Pic()   # gable crest: a cog
    for k in range(8):
        a = math.pi / 4 * k + 0.39
        gear.dot(round(23.5 + math.cos(a) * 5), round(-15 + math.sin(a) * 5), P.GOLD[3])
    gear.ellipse(23.5, -15, 3.6, 3.6, lambda dx, dy: P.GOLD[4] if dx + dy < 0 else P.GOLD[3])
    gear.rect(23, -16, 2, 2, P.WOOD[0])
    p.stamp(gear)
    catapult(p, 11, 40)
    # cannon barrel, shot and wheels
    r = Pic()
    r.art(33, 36, "..cdddddd.\nbcddddddeb\nabcccccccb\naabbbbbbba\n..aaaaaa..", P.METAL)
    p.stamp(r)
    for x, y in ((36, 44), (40, 44), (38, 41)):
        p.art(x, y, ".KK.\nKecK\nKcaK\n.KK.", P.METAL, e=P.METAL[4])
    wheel(p, 3, 34, 4)
    wheel(p, 5, 42, 4)
    log_pile(p, 14, 47, 3, 1)
    flag(p, 2, -8, f, h=16, w=9, tall=5)
    flag(p, 45, -8, f, h=16, w=9, tall=5)
    return p


def _beam(x0, y, x1, h):
    r = Pic()
    r.rect(x0, y, x1 - x0, h, P.WOOD[3])
    r.hl(x0, x1 - 1, y, P.WOOD[5])
    r.hl(x0, x1 - 1, y + h - 1, P.WOOD[2])
    return r


# ---------------------------------------------------------------- walls

H = 12      # wall height


def _block(x0, x1, y0, y1, h, seed=0, cren="nswe", south=True):
    """Raised stone block over plan [x0..x1] x [y0..y1]; `cren` lists crenellated sides."""
    p = Pic()
    r = Pic()
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            n = nz(x % 16, y % 16, seed, 5)
            r.dot(x, y - h, P.STONE[4 if n > 0.18 else 3])
    if south:
        for x in range(x0, x1 + 1):
            for j in range(h):
                r.dot(x, y1 - h + 1 + j, RUBBLE(x % 16, j, 3 - (j == 0) - (x == x1 and "e" in cren)))
    p.blit(r)
    if "n" in cren:
        for x in range(x0, x1 + 1):
            p.dot(x, y0 - h, P.STONE[2])
            if (x + 1) % 4 < 3:
                p.dots([(x, y0 - h - 1), (x, y0 - h - 2)], P.STONE[3])
                p.dot(x, y0 - h - 3, P.STONE[5])
    for side, x in (("w", x0), ("e", x1)):
        if side in cren:
            inner = x + (1 if side == "w" else -1)
            for y in range(y0, y1 + 1):
                k = y % 4
                p.dots([(x, y - h - 1), (inner, y - h - 1)], P.STONE[1 if k == 3 else 3 if k == 2 else 5])
                p.dot(inner + (1 if side == "w" else -1), y - h - 1, P.STONE[2 if side == "w" and k < 3 else 3])
    if "s" in cren:
        for x in range(x0, x1 + 1):
            if (x + 1) % 4 < 3:
                p.dot(x, y1 - h - 2, P.STONE[5])
                p.dots([(x, y1 - h - 1), (x, y1 - h)], P.STONE[4 if (x + 1) % 4 < 2 else 3])
            else:
                p.dot(x, y1 - h, P.STONE[1])
    return p.outline()


def _crop(p, x0=-99, x1=99, y0=-99, y1=99):
    for q in list(p.p):
        if not (x0 <= q[0] <= x1 and y0 <= q[1] <= y1):
            p.erase(*q)
    return p


def wall_tile(mask):
    n, e, s, w = (mask >> i & 1 for i in range(4))
    p = Pic()
    straight = mask in (5, 10)
    if mask == 5:
        return _crop(_block(4, 11, -8, 24, H, 1, "we", south=False), y0=-H, y1=15 - H)
    if n:
        p.blit(_crop(_block(4, 11, -8, 8, H, 1, "we", south=False), y0=-H, y1=8 - H))
    if e or w:
        p.blit(_crop(_block(-8 if w else 7, 23 if e else 8, 4, 11, H, 2, "ns"), x0=0, x1=15))
    if not straight:
        p.blit(_block(2, 13, 2, 13, H + 3, 3))
    if s:
        p.blit(_crop(_block(4, 11, 11, 24, H, 1, "we", south=False), y0=-99, y1=15 - H))
    return p


def gate_h():
    """Gate in an east-west wall; the road runs north-south through it."""
    p = Pic()
    r = Pic()
    top = -13
    r.fill(0, top, 16, 25, RUBBLE, 3)
    r.rect(0, top - 7, 16, 8, P.STONE[4])
    p.stamp(r)
    p.hl(0, 15, top + 1, P.STONE[5])
    p.hl(0, 15, top + 2, P.STONE[1])
    battlement(p, 0, 15, top - 7, step=4, h=2, tooth=3)
    battlement(p, 0, 15, top, step=4, h=3, tooth=3)
    for x in range(3, 13):
        for y in range(-4, 13):
            d = math.hypot(x - 7.5, min(0, y - 1))
            if d < 4:
                p.dot(x, y, P.INK if y < 6 else P.INK_SOFT)
            elif d < 5.3:
                p.dot(x, y, P.STONE[5] if (x + y) % 2 else P.STONE[4])
    for x in (4, 6, 9, 11):         # raised portcullis
        p.vl(x, -2, 2, P.METAL[3])
        p.dot(x, 3, P.METAL[4])
    p.hl(4, 11, 0, P.METAL[2])
    for x in (3, 12):       # open doors
        for y in range(2, 13):
            p.dot(x, y, P.WOOD[3 if y % 4 else 1])
            p.dot(x + (1 if x == 3 else -1), y, P.WOOD[2 if y % 4 else 1])
    for y in range(12, 16):
        for x in range(4, 12):
            p.dot(x, y, COBBLE(x, y, 3))
    hanging(p, 6, -11, 4, 7, emblem=False)
    return p


def gate_v():
    """Gate in a north-south wall; the road runs east-west beneath it."""
    p = Pic()
    for y in range(3, 14):
        for x in range(-1, 17):
            p.dot(x, y, COBBLE(x, y, 3))
    b = _block(1, 14, 0, 14, H + 8, 4)
    p.blit(b)
    for x0, s in ((-1, 1), (16, -1)):       # doors thrown open against the tower
        r = Pic()
        for i in range(2):
            r.vl(x0 + i * s, -1, 11, P.WOOD[3 - i])
        r.hl(min(x0, x0 + s), max(x0, x0 + s), 2, P.METAL[3])
        r.hl(min(x0, x0 + s), max(x0, x0 + s), 8, P.METAL[3])
        p.stamp(r)
    # wooden hoarding roof with the owner's colours
    roof_ew(p, 2, 13, -20, -12, tiles(P.WOOD), 2, back=1, hip=3, hip_back=3)
    hanging(p, 5, -4, 6, 10)
    return p


def watchtower(f):
    p = Pic()
    yard(p, 0, 9, 16, 7, seed=231, rag=2)
    contact(p, 2, 14, 15)
    tower(p, 7, 6, -14, 13, RUBBLE, 3, curve=1, even=True, taper=1)
    door(p, 6, 13, 4, 7, R=P.WOOD, i=1, jamb=P.STONE[5], step=False)
    p.vl(7, -7, -3, P.INK)
    p.vl(8, -7, -3, P.INK)
    p.vl(4, 1, 4, P.INK)
    # timber fighting platform
    for x in (1, 14):
        p.line(x, -14, 4 if x == 1 else 11, -9, P.WOOD[2])
    r = Pic()
    r.rect(0, -27, 16, 9, P.INK_SOFT)
    p.stamp(r)
    c = P.FIRE[4 + f % 2]
    fire(p, 5, -20, f)
    p.dots([(8, -24 - f % 2)], c, c)
    r = Pic()
    r.fill(-1, -19, 18, 6, BOARDS, 3, 0, 0)
    r.hl(-1, 16, -19, P.WOOD[5])
    r.hl(-1, 16, -14, P.WOOD[1])
    p.stamp(r)
    posts(p, (0, 14), -28, -18)
    hanging(p, 6, -17, 4, 8, emblem=False, rod=False)
    cone(p, 7, 10, -41, -28, WOODEN, 3, curve=1, even=True)
    flag(p, 8, -40, f, h=9, w=6, tall=4)
    return p


# ---------------------------------------------------------------- infrastructure

def _water(p, x0, y0, x1, y1, f, seed=0):
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            n = nz((x + f) // 3, y, seed)
            p.dot(x, y, P.WATER[5] if n > 0.95 else P.WATER[4] if n > 0.8 else P.WATER[3])


def dock(f):
    p = Pic()
    bob = (0, 0, 1, 1)[f]
    # stone quay framing a berth
    r = Pic()
    for y in range(2, 48):
        for x in range(0, 48):
            if x > 18 and y > 23 and x < 45:
                continue
            r.dot(x, y, COBBLE(x, y, 4))
    p.stamp(r)
    _water(p, 19, 24, 44, 47, f)
    for x in range(19, 45):
        for j in range(4):
            p.dot(x, 24 + j, RUBBLE(x, j, 2 - (j == 3)))
        if x % 5 != f:
            p.dot(x, 28, P.WATER[5])
    p.hl(18, 45, 23, P.STONE[5])
    # harbour house
    contact(p, 1, 20, 20)
    wall(p, 1, -1, 20, 20, BRICK, 2, foot=(RUBBLE, 3), foot_h=3)
    window(p, 4, 5, 3, 5, frame=P.PLASTER[4], sill=P.PLASTER[5])
    window(p, 15, 5, 3, 5, frame=P.PLASTER[4], sill=P.PLASTER[5])
    door(p, 9, 18, 4, 9, R=P.ROOF_BLUE, i=2, jamb=P.PLASTER[4])
    roof_ew(p, -1, 22, -14, -1, tiles(P.WATER), 2, back=2, hip=5, hip_back=5)
    r = Pic()       # lookout cupola with a lamp
    r.rect(8, -23, 6, 8, P.PLASTER[4])
    p.stamp(r)
    p.dots([(x, y) for x in range(9, 13) for y in range(-21, -17)], P.GOLD[4], P.WINDOW_LIT[2])
    cone(p, 10, 5, -30, -23, tiles(P.CLOTH_RED), 3, curve=1, even=True, shadow=0)
    crate(p, 24, 5)
    crate(p, 39, 4)
    barrel(p, 40, 11)
    # moored ship
    s = Pic()
    s.art(20, 34, "4......................4\n34....................43\n234444444444444444444432\n233333333333333333333321\n.2222222222222222222221.\n..11111111111111111111..\n...000000000000000000...", P.WOOD)
    s.hl(23, 40, 35, P.WOOD[5])
    for x in range(24, 40, 4):
        s.dot(x, 38, P.GOLD[3])
    b = Pic()
    b.vl(33, 9, 35, P.WOOD[4])
    b.vl(34, 9, 35, P.WOOD[2])
    b.outline()
    b.blit(s.outline())
    sail = Pic()
    for y in range(14, 30):
        w = 7 + (y > 15) + (y > 18) - (y > 27)
        for x in range(34 - w, 34 + w):
            k = (y - 14) // 4 % 2
            light = (x < 30) - (x > 38)
            sail.dot(x, y, P.TEAM[2 + (light if light < 0 or y % 4 == 2 else 0)] if k else P.PLASTER[4 + (light > 0) - (light < 0)])
    sail.art(31, 19, ".454.\n45554\n45554\n.454.", P.GOLD)
    b.stamp(sail)
    b.stamp(_beam(25, 13, 43, 2))
    p.blit(b, 0, bob)
    for x in range(21, 44):
        if nz(x, f) > 0.4:
            p.dot(x, 42 + bob, P.WATER[5])
    # treadwheel crane on the west quay
    r = Pic()
    r.vl(8, 17, 41, P.WOOD[4])
    r.vl(9, 17, 41, P.WOOD[2])
    r.line(9, 26, 21, 17, P.WOOD[4])
    r.line(9, 27, 21, 18, P.WOOD[2])
    p.stamp(r)
    p.line(9, 17, 20, 17, P.PLASTER[2])
    p.vl(21, 19, 25 + f % 2, P.PLASTER[2])
    q = Pic()
    q.art(18, 26 + f % 2, "0454540\n0432340\n0343430\n0333320", P.WOOD)
    p.stamp(q)
    wheel(p, 8, 37, 5)
    barrel(p, 1, 28)
    sack(p, 2, 36)
    crate(p, 11, 40)
    crate(p, 2, 41)
    # bollards
    for x, y in ((16, 30), (16, 44), (46, 30), (46, 43)):
        p.art(x - 1, y - 2, ".K.\nK4K\nK2K\n.K.", P.METAL)
    return p


def trading_post(f):
    p = Pic()
    yard(p, 0, 12, 32, 20, seed=241)
    contact(p, 1, 21, 24)
    # striped pavilion
    r = Pic()
    for x in range(1, 22):
        for y in range(5, 25):
            k = (x - 1) // 3 % 2
            r.dot(x, y, P.TEAM[2 - (x > 16)] if k else P.PLASTER[4 - (x > 16)])
    p.stamp(r)
    for y in range(9, 25):
        half = 1 + (y - 9) // 4
        for x in range(11 - half, 12 + half):
            p.dot(x, y, P.INK if y < 18 else P.INK_SOFT)
        p.dots([(11 - half - 1, y), (12 + half, y)], P.GOLD[3])
    r = Pic()
    for y in range(-14, 6):
        half = 1 + round((y + 14) ** 1.12 * 0.42)
        for x in range(11 - half, 12 + half):
            k = round((x - 11) / max(1, half) * 3.4) % 2 == 0
            sh = x > 11 + half * 0.4
            r.dot(x, y, P.TEAM[2 + (x < 11 - half * 0.45) - sh] if k else P.PLASTER[5 - sh])
    for x in range(-1, 24):
        drop = 2 if x % 4 in (1, 2) else 1
        for j in range(drop):
            r.dot(x, 6 + j, P.GOLD[3 if j else 4])
    p.stamp(r)
    flag(p, 11, -14, f, h=9, w=8, tall=4)
    # covered wagon
    r = Pic()
    r.rect(17, 19, 15, 5, P.WOOD[3])
    r.hl(17, 31, 19, P.WOOD[5])
    r.hl(17, 31, 23, P.WOOD[2])
    p.stamp(r)
    r = Pic()
    for x in range(18, 32):
        d = abs(x - 24.5) / 7
        top = 7 + round(5 * d ** 3)
        for y in range(top, 19):
            r.dot(x, y, P.PLASTER[3 if (x - 18) % 4 == 3 else 5 if y < top + 4 else 4])
    p.stamp(r)
    wheel(p, 20, 26, 3)
    wheel(p, 29, 26, 3)
    # wares on a rug
    r = Pic()
    for x in range(3, 15):
        for y in range(26, 31):
            r.dot(x, y, P.CLOTH_RED[2] if x in (3, 14) or y in (26, 30) else P.GOLD[3] if (x + y) % 3 == 0 else P.CLOTH_RED[3])
    p.stamp(r)
    lantern(p, 11, 11)
    pot(p, 5, 24, P.WATER)
    sack(p, 9, 23)
    crate(p, 0, 21)
    lantern(p, 16, 22)
    return p


def add(atlas):
    def four(fn):
        return [fn(i) for i in range(4)]
    emit(atlas, "b/barracks", four(barracks), 3, 6)
    emit(atlas, "b/archery_range", four(archery_range), 3, 6)
    emit(atlas, "b/stable", four(stable), 3, 4)
    emit(atlas, "b/siege_workshop", four(siege_workshop), 3, 6)
    emit(atlas, "b/watchtower", four(watchtower), 1, 6)
    for m in range(16):
        emit(atlas, f"b/wall/{m}", wall_tile(m), 1)
    emit(atlas, "b/wall", wall_tile(10), 1)
    emit(atlas, "b/gate/h", gate_h(), 1)
    emit(atlas, "b/gate/v", gate_v(), 1)
    emit(atlas, "b/gate", gate_h(), 1)
    emit(atlas, "b/dock", four(dock), 3, 4)
    emit(atlas, "b/trading_post", four(trading_post), 2, 6)
