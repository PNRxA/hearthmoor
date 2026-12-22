"""Ground decorations drawn by hand as character maps, and the places a scout can find."""

import math
import random

import palette as P
from features_kit import SHADOW, Brush, outline

KEY = {
    "a": P.FOLIAGE[1], "b": P.FOLIAGE[2], "c": P.FOLIAGE[3], "e": P.FOLIAGE[4], "f": P.FOLIAGE[5],
    "w": P.SNOW[5], "v": P.SNOW[3], "u": P.SNOW[2], "U": P.SNOW[1],
    "y": P.GOLD[4], "o": P.GOLD[3], "O": P.GOLD[2],
    "q": P.CLOTH_RED[1], "r": P.CLOTH_RED[2], "R": P.CLOTH_RED[3], "k": P.CLOTH_RED[5],
    "p": P.BLOSSOM[2], "Q": P.BLOSSOM[3], "l": P.MAGIC[2], "L": P.MAGIC[4],
    "i": P.ROOF_BLUE[2], "I": P.ROOF_BLUE[4],
    "0": P.STONE[0], "1": P.STONE[1], "2": P.STONE[2], "3": P.STONE[3], "4": P.STONE[4], "5": P.STONE[5],
    "A": P.WOOD[0], "B": P.WOOD[1], "C": P.WOOD[2], "D": P.WOOD[3], "E": P.WOOD[4], "F": P.WOOD[5],
    "S": P.SAVANNA[1], "T": P.SAVANNA[2], "t": P.SAVANNA[4],
    "n": P.SAND[5], "N": P.SAND[2], "J": P.SAND[1],
    "m": P.MARSH[4], "M": P.MARSH[2], "g": P.MARSH[1],
    "x": P.WATER[5], "X": P.WATER[4], "z": P.WATER[2],
    "j": P.AUTUMN[3], "h": P.AUTUMN[2], "H": P.AUTUMN[4],
    "#": SHADOW,
}

_DECORATIONS = {
    "flowers_white": """
..w......
.wyw..w..
..w..wyw.
..b...w..
.eb.w.b..
...wywbe.
..e.w....
....b....""",
    "flowers_yellow": """
.y.......
yOy...y..
.y...yOy.
.b.y..y..
eb.O..be.
..eb..b..""",
    "flowers_blue": """
..I......
.IiI..I..
..I..Iyi.
.eb...i..
..b.I.be.
...IyI...
....ie...
....b....""",
    "flowers_pink": """
.Q....Q..
QpQ..QyQ.
.Q.Q..p..
.bQyQ.b..
eb.p.eb..
...b.....""",
    "flowers_violet": """
...L.....
..Ll..L..
..lL.Ll..
.Lb..lL..
.lL..bl..
..be.b...
..b..be..""",
    "poppies": """
..rR.....
..qrr.R..
...b.rrR.
rR.b..q..
qr.be.b..
.b.b.eb..
.be......""",
    "tuft": """
..e...e..
.eb..eb..
..be.b.e.
e.bb.bbe.
.bbabab..
..#abb##.""",
    "tall_grass": """
...f.....
f..e...f.
e.fe..fe.
be.e.fe..
.b.bebe.f
ebebbb.be
.bbababb.
.##abab#.""",
    "tuft_dry": """
..t...t..
t.T..tT..
.T.t.T.t.
.TT.TTT..
..TSTST#.
...##.#..""",
    "clover": """
.c.f.c...
ce.c.ecf.
.cbf.b.c.
f.ec.cf..
.cb.ce...""",
    "fern": """
...f..f..
f.e.e.e.f
.ee.b.ee.
c..eae..c
.ccbabcc.
c.babab.c
..b.a.b#.""",
    "bush": """
...ffee...
..feeecec.
.eececcbca
.ecebcbbba
acbcbbabaa
.abbabaa##
..aaaaa##.""",
    "pebbles": """
.44....
4332...
.22#.45
...4.32
..432##
...##..""",
    "rock": """
...4555..
..455443.
.45443332
.43333221
443322210
0322211#0
.000000##""",
    "rock_mossy": """
...mm5...
..mmm443.
.4mm44332
.34333221
4333mm210
03mmm21#0
.000000##""",
    "log": """
.DDDDDDDD....
DEEEEDEEEFFD.
CDDmmDDDFDDFD
BCmCCCCCFDEFD
.BBBBBBBBFFD#
..##########.""",
    "stump": """
..DFFFD..
.DFEDEFD.
.CEDFEDC.
.BDFFFCB.
.BCDCBCA.
BBCDCBCAA
.A.###.##""",
    "mushrooms": """
..DEE....
.DEFED...
.CDDDC.D.
...n..DED
...N..CDC
..#n#..n#""",
    "mushrooms_red": """
...rR.....
..rwRr....
.qrrrwq...
..qnnq..R.
...nN..rwr
..bnN#.qnq
...##.b.n#""",
    "driftwood": """
.......n...
F....FF....
.FFFFEEFF..
..CEEDDDEFF
...DC.CCDD#
..F..#####.""",
    "shells": """
.nn......
nQnn.....
.pQn...n.
..#...nEn
.......N#""",
    "starfish": """
..j....
..j..j.
jjHjj..
.jHjh..
.jhj...
jh..h#.""",
    "seaweed": """
a..b...
b.ab.a.
.bb..b.
.ab.ba.
..bba..""",
    "snow_lump": """
...www....
..wwwwv...
.wwwwvvu..
wwwvvvuuU.
.uuuuUUU##""",
    "snow_tufts": """
..t....t.
.T..t.T..
.TtT..Tt.
wwTTwwTww
.vwwvwwv.""",
    "ice_patch": """
..xxxwwx..
.xwwxxxxx.
xxwxxxxwxx
XxxxxxwxxX
.XXxxxxXX.
...XXXX...""",
    "lily_pads": """
.ee....
eeec..w
cec..wQw
.c.ee.w.
..eeec..
..cecc..
...cc...""",
    "cattails": """
...C.....
.C.D..C..
.D.D..D.C
.D.e..D.D
.e.e.fe.D
.efe.ec.e
.cec.cc.e
.gcg#gcgc""",
    "dead_bush": """
.D....D..
..C.D.C..
D.CC.CC.D
.C.CBC.C.
..CBBBC..
...BA###.""",
    "cactus": """
...ff....
..fecb...
..eecb.f.
f.fecb.cb
eb.ecb.cb
ecbecbccb
.bbecbbb.
..aecba#.
..#aaa##.""",
    "bones": """
.nn......
n.n..n.n.
nnn.n.n.n
.nN.N.N.N
..nnnnnnN
....#####""",
    "fallen_leaves": """
.j....h..
jh..H....
...hj..j.
.H....hH.
...j.....
.h..hj.H.""",
    "ant_hill": """
...D.....
..DED....
.DEEDC...
.CEDDCB..
CDDCDCBB.
BBCBCBBA#""",
}
DECORATIONS = {name: (rows.strip("\n").split("\n"), KEY) for name, rows in _DECORATIONS.items()}


# --- places -----------------------------------------------------------------------------------------------------------

W, H = 48, 46
CX, CY = 24, 32  # centre of the place on the ground


def trodden(seed, rx=21, ry=11, tones=None):
    """Bare ground with a ragged rim that everything else stands on."""
    b = Brush(W, H)
    rng = random.Random(f"ground{seed}")
    e = tones or (P.EARTH[3], P.EARTH[4], P.EARTH[2])
    a1, a2 = rng.uniform(0, 6), rng.uniform(0, 6)
    for y in range(H):
        for x in range(W):
            ang = math.atan2((y - CY) / ry, (x - CX) / rx)
            d = math.hypot((x - CX) / rx, (y - CY) / ry)
            rim = 0.9 + 0.07 * math.sin(3 * ang + a1) + 0.06 * math.sin(7 * ang + a2)
            if d < rim:
                b.dot(x, y, e[0])
            elif d < rim + 0.06 and (x * 5 + y * 3) % 7 < 3 and (b.at(x - 1, y) or b.at(x, y - 1)):
                b.dot(x, y, e[0])
    for _ in range(12):
        x, y = rng.randint(6, W - 8), rng.randint(CY - 7, CY + 7)
        for i in range(rng.randint(1, 3)):
            if b.at(x + i, y):
                b.dot(x + i, y, rng.choice(e[1:]))
    return b


def cast(b, thing, ink, dx=0, dy=0, shadow=None):
    """Outline `thing`, lay its ground shadow and put it onto `b`."""
    outline(thing, ink)
    if shadow:
        cx, cy, rx, ry = shadow
        for y in range(math.floor(cy - ry), math.ceil(cy + ry) + 1):
            for x in range(math.floor(cx - rx), math.ceil(cx + rx) + 1):
                if ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2 <= 1:
                    under = b.at(x, y)
                    b.dot(x, y, SHADE.get(under, under) if under else SHADOW)
    b.over(thing, dx, dy)


SHADE = {P.EARTH[3]: P.EARTH[2], P.EARTH[4]: P.EARTH[2], P.EARTH[2]: P.EARTH[1], P.STONE[3]: P.STONE[2], P.STONE[4]: P.STONE[2],
         P.SNOW[3]: P.SNOW[1], P.MARSH[3]: P.MARSH[1], P.MARSH[4]: P.MARSH[2]}


def column(b, x, foot, h, broken=True, moss=False):
    s = P.STONE
    c = Brush(W, H)
    for r in range(h):
        y = foot - 2 - r
        for i, tone in enumerate((4, 5, 4, 3, 2)):
            if broken and r >= h - 2 and i > 2 + (r == h - 2):
                continue
            c.dot(x + i, y, s[tone if r % 5 else max(tone - 1, 1)])
    for i in range(-1, 6):
        c.dot(x + i, foot - 1, s[4 if i < 3 else 2])
        c.dot(x + i, foot, s[2 if i < 3 else 1])
        if not broken:
            c.dot(x + i, foot - 2 - h, s[5 if i < 4 else 3])
            c.dot(x + i, foot - 1 - h, s[3 if i < 3 else 2])
    if moss:
        for dx, dy in ((0, 3), (0, 4), (1, 4), (1, 5), (0, 6), (2, 3), (1, 2), (3, 2)):
            c.dot(x + dx, foot - dy, P.FOLIAGE[3 if dx < 2 else 2])
    cast(b, c, s[0], shadow=(x + 5, foot, 5, 1.6))


def ruins(spent):
    s = P.STONE
    b = trodden("ruins", tones=(P.MARSH[4], P.MARSH[3], P.MARSH[3]))
    for j, (y, x0, x1) in enumerate(((27, 12, 36), (31, 8, 38), (35, 11, 40), (39, 18, 34))):  # old paving
        for x in range(x0, x1, 6):
            if (x * 7 + j * 5) % 11 < 3:
                continue
            for dy in range(3):
                for dx in range(5):
                    b.dot(x + dx + j % 2 * 2, y + dy, s[4 if dy == 0 or dx == 0 else 3])
            b.dot(x + 4 + j % 2 * 2, y + 2, s[2])
    wall = Brush(W, H)  # broken back wall with a doorway arch
    tops = [14, 13, 13, 12, 12, 11, 9, 8, 7, 7, 6, 6, 6, 6, 7, 7, 8, 9, 11, 12, 13, 15, 17, 18]
    for i, top in enumerate(tops):
        x = 12 + i
        for y in range(top, 27):
            arch = 7 <= i <= 14 and (y > 15 or math.hypot(i - 10.5, (y - 16) * 1.1) < 4.4)
            if arch:
                wall.dot(x, y, P.INK_SOFT if y < 24 else s[1])
                continue
            row = (y - 6) // 4
            joint = (y - 6) % 4 == 3 or (x + row * 3) % 6 == 0
            c = s[2] if joint else s[4 if (x + row * 5) % 6 == 1 or (y - 6) % 4 == 0 else 3]
            if y - top < 1:
                c = s[5]
            if 6 <= i <= 15 and y < 27 and not joint and math.hypot(i - 10.5, (y - 16) * 1.1) < 6.2 and y <= 16:
                c = s[5] if i < 11 else s[4]
            wall.dot(x, y, c)
    for x, y, n in ((13, 14, 6), (14, 13, 9), (15, 13, 5), (16, 12, 3), (29, 13, 6), (30, 12, 8), (31, 14, 4)):  # ivy
        for k in range(n):
            wall.dot(x + (k % 3 == 1), y + k, P.FOLIAGE[(4, 3, 2)[k % 3]])
    cast(b, wall, s[0], shadow=(27, 27, 15, 2.4))
    column(b, 5, 30, 15, moss=True)
    column(b, 38, 31, 9)
    column(b, 34, 39, 5, moss=True)
    drum = Brush(W, H)  # fallen column
    for i in range(11):
        for k, tone in enumerate((5, 4, 3, 2)):
            drum.dot(9 + i, 36 + k + i // 5, s[tone if i % 4 else max(tone - 1, 1)])
    drum.rect(19, 38, 2, 4, s[2])
    cast(b, drum, s[0], shadow=(16, 41, 8, 1.6))
    if not spent:
        relic = Brush(W, H)
        relic.draw(["ECCCF", "DOyOD", "CDODB"], 21, 30, KEY)
        relic.draw(["E.y.F"], 21, 29, KEY)
        cast(b, relic, P.WOOD[0], shadow=(25, 33, 4, 1.4))
    else:
        for x, y in ((22, 32), (24, 33), (26, 31)):
            b.dot(x, y, P.WOOD[2]), b.dot(x + 1, y, P.WOOD[1])
    return b


def tent(w, h, cloth, stripe):
    """An A-frame tent seen from the front, its ridge running north."""
    t = Brush(W, H)
    mid = w / 2
    for r in range(h):
        half = mid * (r + 1) / h
        for x in range(round(mid - half), round(mid + half) + 1):
            u = (x - mid) / max(half, 1)
            c = cloth[4] if u < -0.55 else cloth[3] if u < 0.1 else cloth[2] if u < 0.65 else cloth[1]
            if (r + abs(x - round(mid)) // 2) % 6 == 5:
                c = stripe[2 if u < 0.1 else 1]
            if abs(x - mid) < (r - h * 0.35) * 0.36:
                c = P.WOOD[0] if abs(x - mid) < (r - h * 0.35) * 0.36 - 1 else cloth[1]
            t.dot(x, r + 3, c)
    for k in range(3):
        t.dot(round(mid) - k + 1, 1 + k, P.WOOD[3]), t.dot(round(mid) + k - 1, 1 + k, P.WOOD[2])
    return t


FLAMES = [
    ["...r....", "..rR.r..", "..RjrR..", ".rjHjR..", ".RHyHjr.", ".jHyyHR.", "..jyyj.."],
    ["....r...", "..r.Rr..", ".rRjR...", ".RjHjr..", ".RHyHR..", ".jHyHjr.", "..jyyj.."],
    ["..r.....", "...Rr...", "..rjRr..", "..RHjR..", ".rjyHjr.", ".RHyyHj.", "..jyyj.."],
    [".....r..", "..rr....", "..Rjr...", ".rjHRr..", ".RHyjR..", ".jyyHHr.", "..jyyj.."],
]


def raider_camp(frame):
    """`frame` 0..3 animates the fire; None is the camp after it was cleared."""
    b = trodden("camp")
    spent = frame is None
    hide = [P.EARTH[0], P.EARTH[1], P.EARTH[2], P.EARTH[4], P.EARTH[5], P.SAND[5]]
    fence = Brush(W, H)  # sharpened stakes behind the tents
    for i, x in enumerate(range(5, 44, 3)):
        if spent and i % 3 == 1:
            continue
        top = 17 - round(5 * math.sin((x - 3) / 42 * math.pi)) + i % 2 + (4 if spent and i % 2 else 0)
        for y in range(top, top + 10):
            fence.dot(x, y, P.WOOD[4 if y > top else 5])
            fence.dot(x + 1, y + (y == top), P.WOOD[2])
    cast(b, fence, P.WOOD[0])
    if spent:
        for x, y, w in ((4, 25, 16), (27, 26, 15)):
            rag = Brush(W, H)
            for i in range(w):
                for k in range(3 + round(2.5 * math.sin(i * 0.9) + 1.5)):
                    rag.dot(x + i, y + 4 - k, (hide[1], hide[2], hide[3], P.CLOTH_RED[1])[(i // 3 + k) % 4])
            rag.line(x + 2, y + 2, x + 7, y - 4, P.WOOD[2])
            cast(b, rag, P.WOOD[0], shadow=(x + w // 2 + 1, y + 5, w // 2, 1.6))
    else:
        cast(b, tent(18, 15, hide, P.CLOTH_RED), P.WOOD[0], 2, 12, shadow=(13, 30, 10, 2))
        cast(b, tent(16, 13, hide, P.CLOTH_RED), P.WOOD[0], 28, 13, shadow=(38, 29, 9, 2))
        pole = Brush(W, H)  # skull banner
        for y in range(5, 28):
            pole.dot(24, y, P.WOOD[3 if y % 5 else 2])
        sway = (0, 1, 1, 0)[frame]
        for r, row in enumerate(("rrrrrrR", "rwwwrrr", "rw0wrRq", "qwwwrq.", "rrwrq..", "qrq....")):
            pole.draw([row], 25, 6 + r + (sway if r > 2 else 0), KEY)
        pole.draw(["5w5", "0w0", ".4."], 23, 3, KEY)
        cast(b, pole, P.INK_SOFT, shadow=(26, 28, 3, 1))
    pit = Brush(W, H)
    for a in range(9):
        x, y = CX + 5.6 * math.cos(a * 0.7), 37 + 2.8 * math.sin(a * 0.7)
        pit.dot(round(x), round(y), P.STONE[4]), pit.dot(round(x) + 1, round(y), P.STONE[2])
    pit.rect(21, 36, 7, 3, P.EARTH[0])
    pit.line(21, 38, 27, 36, P.WOOD[2]), pit.line(21, 36, 27, 38, P.WOOD[1])
    cast(b, pit, P.STONE[0])
    if spent:
        b.dot(23, 37, P.STONE[3]), b.dot(25, 37, P.STONE[2]), b.dot(26, 36, P.STONE[3])
    else:
        b.draw(FLAMES[frame], 20, 31, KEY)
        for x, y in ((18, 36), (30, 36), (19, 39), (29, 39)):
            b.dot(x, y, P.EARTH[5 if frame % 2 else 4])
        spark = ((21, 29), (26, 28), (23, 27), (27, 30))[frame]
        b.dot(*spark, P.FIRE[4])
        loot = Brush(W, H)
        loot.draw(["FEEEF", "EDDDC", "DCDCB", "CBBBB"], 36, 34, KEY)
        loot.draw([".tt.", "tTTS", "TTSS"], 32, 36, KEY)
        cast(b, loot, P.WOOD[0], shadow=(38, 38, 5, 1.4))
        axe = Brush(W, H)
        axe.line(10, 40, 14, 33, P.WOOD[3])
        axe.draw(["455", "343"], 13, 32, KEY)
        cast(b, axe, P.INK_SOFT)
    return b


def standing_stone(b, x, foot, w, h, lean=0, rune=None, spent=False):
    s = P.STONE
    t = Brush(W, H)
    for r in range(h):
        shift = round(lean * r / h)
        inset = 1 if r >= h - 2 else 0
        if r == h - 1:
            inset = 2 if w > 4 else 1
        for i in range(inset, w - (r >= h - 3) - inset // 2):
            u = i / w
            c = s[4] if u < 0.25 else s[3] if u < 0.62 else s[2] if u < 0.85 else s[1]
            if r == h - 1 or (i == inset and r > h - 4):
                c = s[5]
            if (i * 5 + r * 3 + x) % 17 == 0:
                c = s[2]
            t.dot(x + i + shift, foot - r, c)
    for i in range(w - 1):  # moss at the foot
        for k in range((i * 3 + x) % 4):
            t.dot(x + i, foot - k, P.FOLIAGE[3 - (i > w // 2)])
    if rune:
        for px, py in rune:
            t.dot(x + px, foot - py, "rune")
    outline(t, s[0])
    cast(b, t, s[0], shadow=(x + w * 0.8, foot, w * 0.9, 1.8))


RUNE = [(3, 17), (3, 16), (3, 15), (3, 14), (3, 13), (3, 12), (4, 16), (5, 15), (4, 14), (2, 12), (4, 12), (3, 9), (2, 8), (4, 8), (3, 7)]


def ancient_shrine(frame):
    spent = frame is None
    b = trodden("shrine", tones=(P.MARSH[4], P.MARSH[3], P.GRASS[4]))
    s, m = P.STONE, P.MAGIC
    dais = Brush(W, H)
    for rx, ry, dy, top, side in ((14, 7, 0, 3, 2), (10, 4.6, -2, 4, 3)):
        dais.ellipse(CX, CY + 2 + dy, rx, ry, s[side - 1])
        dais.ellipse(CX, CY + dy, rx, ry, s[top])
        for a in range(10):
            ang = a * math.pi / 5 + 0.3
            dais.line(round(CX + rx * 0.72 * math.cos(ang)), round(CY + dy + ry * 0.72 * math.sin(ang)),
                      round(CX + rx * 0.92 * math.cos(ang)), round(CY + dy + ry * 0.92 * math.sin(ang)), s[side])
    cast(b, dais, s[0], shadow=(CX + 2, CY + 4, 15, 7))
    glow = [m[3], m[4], m[5], m[4]][frame] if not spent else s[1]
    halo = [m[1], m[2], m[3], m[2]][frame] if not spent else None
    standing_stone(b, 7, 26, 5, 9, 1)
    standing_stone(b, 36, 26, 5, 10, -1)
    standing_stone(b, 20, 31, 8, 25, 0, RUNE)
    for (x, y), c in b.pixels():
        if c == "rune":
            b.dot(x, y, glow)
            if halo:
                for q in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
                    if b.at(*q) in (s[3], s[4], s[2]):
                        b.dot(*q, halo)
    standing_stone(b, 4, 36, 5, 7, 0)
    standing_stone(b, 39, 36, 5, 8, 0)
    for x, y in ((17, 36), (30, 36), (21, 38), (27, 38)):  # candles
        b.dot(x, y, P.SAND[4]), b.dot(x, y - 1, P.SAND[5]), b.dot(x + 1, y, P.SAND[2])
        if not spent:
            b.dot(x, y - 2 , P.FIRE[4 if (frame + x) % 2 else 3])
    if not spent:
        b.draw(["Q.y", "bpb"], 23, 35, KEY)
        for k in range(4):  # motes drifting up
            x = 13 + (k * 7 + 3) % 24
            y = 26 - (frame * 3 + k * 5) % 14
            b.dot(x, y, m[4 if k % 2 else 5])
    return b


def hermit_hut(spent):
    b = trodden("hut", rx=20, ry=10)
    th, w, pl = P.ROOF_THATCH, P.WOOD, P.PLASTER
    for i in range(3):  # vegetable rows
        for x in range(5, 13):
            b.dot(x, 34 + i * 3, P.EARTH[1])
            if x % 3 == i % 3 and not spent:
                b.dot(x, 33 + i * 3, P.FOLIAGE[4]), b.dot(x + 1, 33 + i * 3, P.FOLIAGE[3])
                if x % 2:
                    b.dot(x, 34 + i * 3, P.AUTUMN[3])
    hut = Brush(W, H)
    for y in range(21, 33):  # wattle wall, rounded
        half = 10 if y < 31 else 9
        for x in range(CX - half, CX + half + 1):
            u = (x - CX) / half
            c = pl[4] if u < -0.6 else pl[3] if u < 0.35 else pl[2] if u < 0.8 else pl[1]
            if (x - CX) % 7 == 0:
                c = w[2]
            if y > 30:
                c = P.STONE[3 if u < 0 else 2]
            hut.dot(x, y, c)
    hut.rect(22, 24, 5, 9, w[1])
    hut.rect(23, 25, 3, 8, w[3] if not spent else w[2])
    hut.dot(24, 28, w[2]), hut.dot(25, 29, P.GOLD[3])
    hut.rect(23, 24, 3, 1, w[4])
    hut.rect(29, 25, 3, 3, P.WINDOW_LIT[1] if not spent else P.INK_SOFT)
    hut.dot(30, 25, P.WINDOW_LIT[2] if not spent else P.STONE[1])
    hut.rect(29, 28, 4, 1, w[2])
    for r in range(18):  # thatch cone with layered eaves
        half = 1.5 + 12.5 * (r / 17) ** 0.85
        for x in range(round(CX - half), round(CX + half) + 1):
            u = (x - CX) / half
            tone = 4 if u < -0.35 else 3 if u < 0.25 else 2 if u < 0.7 else 1
            if (r + abs(x - CX) // 5) % 5 == 4:
                tone -= 1
            elif (x * 3 + r * 5) % 7 == 0:
                tone += 1
            if r == 17 and x % 3 == 0:
                continue
            hut.dot(x, 6 + r, th[min(max(tone, 0), 5)])
    hut.rect(23, 4, 3, 3, w[2]), hut.dot(23, 4, w[4])
    for x, y in ((15, 19), (16, 18), (17, 18), (16, 20), (18, 16)):
        hut.dot(x, y, P.FOLIAGE[4 if y < 19 else 3])
    hut.rect(30, 6, 3, 7, P.STONE[3]), hut.rect(32, 6, 1, 7, P.STONE[1]), hut.rect(30, 5, 3, 1, P.STONE[4])
    cast(b, hut, w[0], shadow=(27, 33, 13, 2.6))
    pile = Brush(W, H)
    for x, y in ((37, 34), (41, 34), (39, 31)):
        pile.draw(["DEEC", "EFDB", "CDBB"], x, y, KEY)
    cast(b, pile, w[0], shadow=(42, 36, 5, 1.6))
    if not spent:
        lamp = Brush(W, H)
        lamp.line(17, 27, 17, 37, w[2]), lamp.line(17, 27, 19, 27, w[2])
        lamp.rect(19, 28, 2, 3, P.WINDOW_LIT[1]), lamp.dot(19, 28, P.WINDOW_LIT[2])
        cast(b, lamp, w[0])
    return b


def sunken_hoard(frame):
    spent = frame is None
    b = trodden("hoard", rx=18, ry=10)
    e = P.EARTH
    mound = Brush(W, H)
    for x in range(8, 41):
        t = (x - 24) / 17
        top = 34 - 11 * (1 - t * t) ** 0.6 + math.sin(x * 0.9)
        for y in range(round(top), 36):
            u = t + (y - 28) * 0.03
            mound.dot(x, y, e[4] if y - top < 2 and u < 0.2 else e[3] if u < 0 else e[2] if u < 0.6 else e[1])
    for x, y in ((12, 32), (17, 28), (31, 27), (35, 33), (20, 25)):
        mound.dot(x, y, P.STONE[3]), mound.dot(x + 1, y, P.STONE[2])
    cast(b, mound, e[0], shadow=(27, 35, 17, 3))
    b.ellipse(24, 33, 10, 5 if spent else 4.4, e[1])
    b.ellipse(24, 33 + 0.6, 9, 4 if spent else 3.6, e[0])
    if spent:
        chest = Brush(W, H)
        chest.draw(["qrrrrrrrq", "BAAAAAAAB", "BAAAAAAAB", "OoooyoooO", "rRRRoRRRq", "qrrrOrrrq"], 20, 29, KEY)
        chest.draw(["RRRRyRRRr", "rrrrOrrrq"], 20, 26, KEY)
        cast(b, chest, P.WOOD[0])
        b.dot(31, 35, P.GOLD[3])
    else:
        chest = Brush(W, H)
        chest.draw([".rRRRyRRRr.", "rRRRRyRRRRr", "qrrrryrrrrq", "OOoooyoooOO", "rRRRoyoRRrq", "qrrrrOrrrqq"], 18, 28, KEY)
        cast(b, chest, P.WOOD[0])
        for x in range(17, 31):  # earth still covers the foot
            for k in range(2 + (x * 5) % 3 // 2):
                b.dot(x, 35 - k, e[4 if x < 22 else 3 if k else 2])
        for x, y in ((14, 36), (16, 37), (31, 37), (33, 35), (22, 37)):
            b.dot(x, y, P.GOLD[4]), b.dot(x + 1, y, P.GOLD[2])
        spots = ((21, 29), (24, 31), (33, 35))
        x, y = spots[frame // 2 % 3]
        arm = 2 if frame % 2 else 1
        for d in range(-arm, arm + 1):
            b.dot(x + d, y, P.GOLD[5]), b.dot(x, y + d, P.GOLD[5])
        b.dot(x, y, P.SNOW[5])
    spade = Brush(W, H)
    spade.line(37, 18, 35, 28, P.WOOD[4]), spade.line(35, 17, 39, 18, P.WOOD[3])
    spade.draw(["454", "343", ".3."], 34, 29, KEY)
    cast(b, spade, P.INK_SOFT)
    marker = Brush(W, H)
    marker.draw(["..D..", "..E..", "DEFED", "..D..", "..C..", "..C..", "..C.."], 9, 18, KEY)
    cast(b, marker, P.WOOD[0])
    return b


def pirate_cove(frame):
    """A wreck turned over for a roof, a black flag and a fire on the beach. None is the cove after it burnt."""
    spent = frame is None
    b = trodden("cove", tones=(P.SAND[3], P.SAND[4], P.SAND[2]))
    hull = Brush(W, H)
    for x in range(4, 35):  # the keel runs along the top
        u = (x - 4) / 30
        arch = math.sin(min(1.0, u * 1.25) * math.pi / 2) * (1 if u < 0.8 else math.cos((u - 0.8) / 0.2 * 1.2))
        top = round(27 - 13 * arch)
        for y in range(top, 29):
            k = y - top
            tone = 4 if k < 2 else 3 if (k + round(u * 4)) % 4 else 1
            c = P.WOOD[max(0, tone - (x > 26))]
            if spent and (x * 7 + y * 5) % 11 < 4 + (x > 18) * 3:
                c = P.INK_SOFT if (x + y) % 3 else P.WOOD[0]
            if spent and x > 20 and k < 5 + (x * 3) % 4:
                continue
            hull.dot(x, y, c)
    if not spent:
        for y in range(20, 29):  # a door sawn into the planks
            for x in range(15, 21):
                if not (y == 20 and x in (15, 20)):
                    hull.dot(x, y, P.WOOD[0] if x > 15 else P.WOOD[1])
        hull.dot(18, 24, P.GOLD[4])
        hull.rect(24, 21, 3, 3, P.WOOD[0])
        hull.dot(25, 22, P.GOLD[4]), hull.dot(24, 22, P.GOLD[3])
    cast(b, hull, P.INK, shadow=(20, 29, 17, 2.4))
    if spent:
        for x, y in ((12, 24), (24, 27), (30, 35), (17, 37)):
            b.dot(x, y, P.STONE[3]), b.dot(x + 1, y, P.STONE[2])
    else:
        pole = Brush(W, H)
        for y in range(3, 30):
            pole.dot(36, y, P.WOOD[3 if y % 5 else 2])
        sway = (0, 1, 1, 0)[frame]
        for r, row in enumerate(("1111111110", "1155555100", "1150505100", "115555510.", "111555110.", "115111510.", "11111110..")):
            pole.draw([row], 25, 4 + r + (sway if r > 3 else 0), KEY)
        cast(b, pole, P.INK, shadow=(38, 30, 3, 1))
    pit = Brush(W, H)
    pit.rect(13, 37, 7, 2, P.EARTH[0])
    pit.line(13, 39, 19, 37, P.WOOD[2]), pit.line(13, 37, 19, 39, P.WOOD[1])
    cast(b, pit, P.STONE[0])
    loot = Brush(W, H)
    loot.draw(["FEEEF", "EDDDC", "DCDCB", "CBBBB"], 30, 33, KEY)
    loot.draw(["BDDB", "DEED", "0110", "DEDC", "BCCB"], 26, 33, KEY)
    if not spent:
        b.draw(FLAMES[frame], 12, 32, KEY)
        loot.draw([".yoy.", "yoyoO", "OoOoO"], 31, 37, KEY)
    cast(b, loot, P.WOOD[0], shadow=(33, 38, 7, 1.6))
    return b


def places():
    """Kind -> (animation frames, spent picture)."""
    return {
        "ruins": ([ruins(False).image()], ruins(True).image()),
        "raider_camp": ([raider_camp(f).image() for f in range(4)], raider_camp(None).image()),
        "ancient_shrine": ([ancient_shrine(f).image() for f in range(4)], ancient_shrine(None).image()),
        "hermit_hut": ([hermit_hut(False).image()], hermit_hut(True).image()),
        "pirate_cove": ([pirate_cove(f).image() for f in range(4)], pirate_cove(None).image()),
        "sunken_hoard": ([sunken_hoard(f).image() for f in range(6)], sunken_hoard(None).image()),
    }
