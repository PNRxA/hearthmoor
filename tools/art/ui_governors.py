"""Portraits of governors, 48x48, opaque: `portrait/governor_<n>`. Dealt from hair, beards, hats and oddments over the
shared face of the leaders."""

import palette as P
from ui_kit import Pix
from ui_portraits import backdrop, face, finish, shoulders, spans

W, G, M = P.WOOD, P.GOLD, P.METAL
HAIR = {
    "black": [P.INK, P.HAIR[0], P.INK_SOFT, P.STONE[1]], "brown": [W[0], W[1], W[2], W[3]], "chestnut": [P.AUTUMN[0], W[1], P.AUTUMN[1], W[3]],
    "blond": [P.ROOF_THATCH[0], P.ROOF_THATCH[1], P.ROOF_THATCH[2], P.ROOF_THATCH[4]], "red": [P.ROOF_RED[0], P.ROOF_RED[1], P.AUTUMN[2], P.AUTUMN[3]],
    "grey": [P.STONE[1], P.STONE[2], P.STONE[3], P.STONE[4]], "white": [P.STONE[3], P.STONE[4], P.STONE[5], P.PLASTER[5]],
}


# --- hair, drawn over the face: crown rows start at y=7, the hairline is at 14 -----------------------------------------

def crown(p, h, rows, y=7):
    spans(p, rows, y, h[2])
    for j, hw in enumerate(rows):
        p.rect(24 - hw, y + j, 3, 1, h[3]) if hw > 4 else None
        p.rect(24 + hw - 3, y + j, 3, 1, h[1]) if hw > 4 else None


def short(p, h):
    crown(p, h, [5, 8, 9, 10, 10, 10, 9])
    p.rect(14, 14, 3, 6, h[2]), p.rect(31, 14, 3, 6, h[1])
    for x in (18, 22, 27):
        p.line(x, 13, x + 2, 9, h[3])


def parted(p, h):
    crown(p, h, [6, 8, 10, 10, 10])
    p.poly([(14, 12), (27, 11), (17, 17), (14, 20)], h[2]), p.poly([(27, 11), (34, 12), (33, 20), (31, 16)], h[1])
    p.line(27, 7, 26, 12, h[0])


def long(p, h):
    short(p, h)
    p.rect(12, 14, 4, 21, h[2]), p.rect(32, 14, 4, 21, h[1]), p.rect(12, 14, 1, 21, h[3])
    p.line(14, 18, 14, 33, h[1]), p.line(34, 18, 34, 33, h[0])


def bun(p, h):
    p.ell(24, 5, 5, 4, h[2]), p.ell(22.5, 4, 2, 1.6, h[3])
    crown(p, h, [6, 8, 9, 10, 10, 10, 9])
    p.rect(14, 14, 2, 5, h[2]), p.rect(32, 14, 2, 5, h[1])


def curls(p, h):
    for x, y, r in ((15, 13, 4), (18, 9, 4), (24, 7, 5), (30, 9, 4), (33, 13, 4), (13, 19, 3), (35, 19, 3), (13, 25, 3), (35, 25, 3)):
        p.ell(x, y, r, r, h[2] if x < 30 else h[1])
        p.ell(x - 1, y - 1, r - 2.4, r - 2.4, h[3])
        p.dot(x + 1, y + 2, h[0])


def fringe(p, h):
    """Bald on top."""
    p.rect(14, 15, 3, 9, h[2]), p.rect(31, 15, 3, 9, h[1]), p.rect(13, 17, 1, 6, h[3]), p.rect(34, 17, 1, 6, h[0])


def bald(p, sk):
    spans(p, [4, 6, 7, 8], 10, sk[2])
    p.rect(19, 11, 5, 2, sk[3]), p.rect(29, 11, 2, 3, sk[1])


def braids(p, h):
    parted(p, h)
    for x in (12, 32):
        for i in range(17):
            o = i % 4
            p.rect(x + (o > 1), 20 + i, 4, 1, h[2] if x < 20 else h[1]), p.dot(x + (o > 1), 20 + i, h[3])
            if o == 3:
                p.rect(x, 20 + i, 5, 1, h[0])
        p.rect(x, 36, 5, 2, P.CLOTH_RED[3])


def tuft(p, h):
    """Straight up, against all advice."""
    p.poly([(15, 14), (17, 5), (20, 10), (23, 2), (26, 9), (30, 4), (33, 14)], h[2])
    p.line(18, 12, 18, 7, h[3]), p.line(23, 12, 23, 5, h[3]), p.line(30, 12, 30, 7, h[1])


# --- beards ------------------------------------------------------------------------------------------------------------

def moustache(p, h):
    p.rect(18, 28, 5, 2, h[2]), p.rect(25, 28, 5, 2, h[1]), p.dot(17, 27, h[2]), p.dot(30, 27, h[1]), p.rect(19, 28, 3, 1, h[3])


def beard(p, h, n=9):
    for j in range(n):
        hw = [8, 8, 8, 8, 7, 7, 6, 5, 4, 3, 2, 2, 1][j]
        p.rect(24 - hw, 28 + j, 2 * hw, 1, h[2]), p.rect(24 + hw - 3, 28 + j, 3, 1, h[1]), p.dot(24 - hw, 28 + j, h[3])
    p.rect(21, 30, 6, 1, P.CLOTH_RED[2]), p.rect(16, 24, 2, 5, h[2]), p.rect(30, 24, 2, 5, h[1])
    moustache(p, h)
    p.line(20, 33, 21, 35, h[0]), p.line(27, 33, 26, 35, h[0])


def great_beard(p, h):
    beard(p, h, 13)
    p.poly([(16, 32), (32, 32), (28, 45), (24, 47), (20, 45)], h[2]), p.line(20, 34, 22, 43, h[3]), p.line(28, 34, 26, 44, h[1]), p.line(24, 35, 24, 45, h[0])
    p.rect(21, 30, 6, 1, P.CLOTH_RED[2]), moustache(p, h)


def goatee(p, h):
    p.rect(22, 32, 4, 4, h[2]), p.rect(23, 36, 2, 1, h[1]), moustache(p, h)


# --- hats and oddments ---------------------------------------------------------------------------------------------------

def hood(p, c):
    p.ell(23.5, 17, 13, 13, c[2])
    p.rect(11, 17, 5, 18, c[2]), p.rect(32, 17, 5, 18, c[1]), p.rect(11, 17, 1, 18, c[3])
    return [(5, 14)]


def cap(p, c):
    crown(p, [c[0], c[1], c[2], c[3]], [5, 8, 10, 11, 11, 12, 12], 5)
    p.rect(11, 12, 26, 2, c[1]), p.rect(11, 12, 26, 1, c[3])


def feathered(p, c):
    p.poly([(10, 12), (15, 5), (32, 4), (38, 11)], c[2]), p.rect(8, 11, 32, 3, c[2]), p.rect(8, 11, 32, 1, c[3]), p.rect(9, 13, 31, 1, c[1])
    p.rect(14, 10, 20, 1, G[3])
    p.poly([(31, 10), (36, 1), (42, 0), (41, 5)], P.PLASTER[4]), p.line(32, 9, 40, 2, P.PLASTER[2])


def straw(p, _):
    t = P.ROOF_THATCH
    p.ell(23.5, 12, 18, 3, t[3]), p.ell(23.5, 8, 9, 5, t[3]), p.rect(15, 10, 18, 2, P.CLOTH_RED[2])
    for x in range(8, 40, 3):
        p.dot(x, 13, t[1]), p.dot(x + 1, 11 if x < 14 or x > 32 else 6, t[4])


def nightcap(p, c):
    p.poly([(13, 13), (16, 6), (24, 2), (38, 8), (41, 17), (35, 13)], c[2]), p.line(17, 7, 25, 3, c[3]), p.ell(41, 18, 2, 2, P.PLASTER[5])
    p.rect(13, 12, 22, 2, P.PLASTER[4]), p.rect(13, 13, 22, 1, P.PLASTER[2])


def board(p, _):
    """A scholar's cap."""
    s = P.STONE
    p.rect(15, 9, 18, 5, s[1]), p.poly([(24, 1), (41, 6), (24, 11), (7, 6)], s[1]), p.line(8, 6, 24, 2, s[2]), p.line(24, 6, 37, 8, G[3]), p.rect(36, 8, 2, 6, G[3])


def helmet(p, _):
    crown(p, [M[1], M[2], M[3], M[5]], [4, 7, 9, 10, 11, 11, 11, 11], 5)
    p.rect(13, 13, 22, 2, M[2]), p.rect(23, 13, 2, 9, M[3]), p.rect(22, 3, 4, 3, G[3])
    for x in range(15, 34, 4):
        p.dot(x, 13, M[5])


def scarf(p, c):
    crown(p, [c[0], c[1], c[2], c[3]], [5, 8, 10, 11, 11, 11, 11, 10], 6)
    p.poly([(33, 12), (41, 16), (39, 20), (33, 15)], c[1])
    for x, y in ((18, 9), (24, 8), (29, 10), (21, 12), (15, 12)):
        p.rect(x, y, 2, 1, P.PLASTER[5])


def turban(p, c):
    p.ell(23.5, 9, 13, 7, c[2])
    p.line(12, 11, 26, 4, c[3]), p.line(14, 13, 32, 5, c[3]), p.line(20, 14, 35, 9, c[1]), p.line(13, 7, 22, 4, c[3]), p.ell(23.5, 10, 1.6, 2, G[4])


def circlet(p, _):
    p.rect(15, 13, 18, 1, G[4]), p.rect(23, 12, 2, 3, P.WATER[4])


HATS = {"hood": hood, "cap": cap, "feathered": feathered, "straw": straw, "nightcap": nightcap, "board": board, "helmet": helmet, "scarf": scarf,
        "turban": turban, "circlet": circlet}


def spectacles(p):
    for x in (17, 26):
        p.rect(x, 21, 6, 1, G[3]), p.rect(x, 26, 6, 1, G[2]), p.rect(x, 21, 1, 6, G[3]), p.rect(x + 5, 21, 1, 6, G[2])
    p.rect(23, 23, 3, 1, G[3])


def monocle(p):
    p.rect(25, 21, 6, 1, G[4]), p.rect(25, 26, 6, 1, G[2]), p.rect(25, 21, 1, 6, G[4]), p.rect(30, 21, 1, 6, G[2]), p.line(31, 26, 33, 38, G[3])


def eyepatch(p):
    p.rect(25, 22, 6, 4, P.INK), p.line(16, 17, 31, 23, P.INK), p.dot(26, 23, P.INK_SOFT)


def goggles(p):
    p.rect(14, 15, 20, 2, W[1])
    for x in (17, 26):
        p.ell(x + 2, 16, 3, 2.4, G[2]), p.ell(x + 2, 16, 1.8, 1.4, P.WATER[4]), p.dot(x + 1, 15, P.WATER[5])


def flower(p):
    for d in ((0, 0), (3, 0), (0, 3), (3, 3)):
        p.rect(13 + d[0], 14 + d[1], 2, 2, P.BLOSSOM[4])
    p.rect(14, 15, 3, 3, G[4])


def soot(p):
    p.dots([(18, 27), (19, 28), (20, 27), (28, 20), (29, 28), (27, 32), (21, 18)], P.STONE[1])


def freckles(p):
    p.dots([(18, 27), (20, 26), (19, 28), (27, 26), (29, 27), (28, 28)], P.SKIN[0][1])


def scar(p):
    p.line(28, 17, 30, 27, P.SKIN[0][3])


def earrings(p):
    for x in (14, 32):
        p.rect(x, 27, 2, 3, G[4]), p.dot(x, 30, G[2])


def ruff(p):
    for x in range(12, 37, 4):
        p.ell(x, 37 + abs(x - 24) // 8, 2.6, 2.2, P.PLASTER[5]), p.dot(x + 1, 38, P.PLASTER[3])


def chain(p):
    for i, x in enumerate(range(14, 35, 2)):
        p.dot(x, 40 + (10 - abs(x - 24)) // 3, G[4 - i % 2])
    p.ell(24, 45, 2, 2, G[3]), p.dot(23, 44, G[5])


def goose(p):
    """Looks over the shoulder. Always the same goose."""
    s = P.PLASTER
    p.rect(41, 33, 4, 15, s[4]), p.rect(44, 34, 1, 14, s[2]), p.ell(42, 31, 4, 3.4, s[5]), p.rect(35, 31, 4, 2, P.FIRE[3]), p.dot(35, 33, P.FIRE[2])
    p.rect(41, 30, 2, 2, P.INK), p.dot(41, 30, s[5]), p.rect(39, 28, 6, 1, s[5])


def cat(p):
    f = P.AUTUMN
    p.ell(8, 38, 7, 6, f[3]), p.poly([(2, 34), (3, 28), (7, 32)], f[3]), p.poly([(9, 32), (13, 28), (14, 34)], f[3])
    p.rect(5, 37, 2, 1, P.INK), p.rect(10, 37, 2, 1, P.INK), p.dot(8, 39, P.BLOSSOM[3]), p.line(4, 34, 6, 35, f[2]), p.line(10, 34, 12, 35, f[2])


def quill(p):
    p.line(34, 24, 42, 8, P.PLASTER[5], 2), p.line(35, 24, 42, 10, P.PLASTER[3])


R, B, F, V = P.CLOTH_RED, P.ROOF_BLUE, P.FOLIAGE, P.MAGIC
# (skin, jaw, mouth, tilt, eyes, hair, style, beard, hat, hat cloth, cloak, backdrop, oddments)
PEOPLE = [
    (0, "round", "smile", 0, F[2], "red", short, None, "straw", None, F, ("leaves", P.PINE), [freckles]),
    (1, "long", "stern", 1, W[1], "black", fringe, moustache, None, None, P.STONE, ("domes", P.SAND), [monocle, chain]),
    (0, "soft", "calm", 0, B[3], "grey", bun, None, None, None, V, ("willow", P.MARSH), [spectacles, quill]),
    (2, "round", "smile", -1, W[1], "black", curls, None, "feathered", R, R, ("stars", P.MAGIC), [earrings]),
    (0, "square", "stern", 1, P.STONE[2], "blond", short, moustache, "helmet", None, B, ("aurora", P.DEEP), [scar]),
    (1, "square", "smirk", 0, W[2], "brown", parted, beard, "cap", W, P.ROOF_THATCH, ("forge", P.ROOF_RED), [goggles]),
    (2, "soft", "smirk", -1, G[1], "black", short, goatee, "turban", P.WATER, P.AUTUMN, ("domes", P.GOLD), [earrings, chain]),
    (0, "long", "calm", -1, V[3], "white", long, None, "circlet", None, V, ("stars", P.DEEP), []),
    (1, "square", "smile", 0, W[1], "black", None, beard, None, None, P.EARTH, ("forge", P.FIRE), [goggles, soot]),
    (0, "square", "calm", 0, F[2], "chestnut", short, great_beard, "hood", P.PINE, P.PINE, ("leaves", P.FOLIAGE), []),
    (2, "long", "calm", 0, W[1], "grey", bun, None, None, None, P.PINE, ("willow", P.PINE), [flower]),
    (0, "soft", "smile", -1, B[3], "blond", braids, None, None, None, P.BLOSSOM, ("leaves", P.BLOSSOM), [flower, freckles]),
    (0, "long", "stern", 1, P.STONE[1], "black", None, None, "nightcap", B, B, ("stars", P.ROOF_BLUE), []),
    (1, "round", "smile", 0, W[1], "brown", curls, None, None, None, W, ("forge", P.EARTH), [chain, cat]),
    (0, "round", "smirk", -1, V[2], "red", parted, None, "feathered", V, R, ("domes", P.BLOSSOM), [ruff]),
    (2, "square", "stern", 1, W[1], "white", short, beard, None, None, P.EARTH, ("aurora", P.STONE), [eyepatch]),
    (0, "soft", "smile", 0, W[1], "brown", tuft, None, None, None, F, ("leaves", P.MEADOW), [spectacles]),
    (1, "long", "smirk", 0, F[1], "black", long, None, "scarf", R, P.WATER, ("willow", P.WATER), [earrings]),
    (0, "round", "calm", 0, B[2], "white", fringe, great_beard, None, None, R, ("forge", P.CLOTH_RED), [spectacles]),
    (2, "soft", "smile", -1, W[1], "black", braids, None, "circlet", None, G, ("domes", P.AUTUMN), [chain]),
    (0, "long", "smile", 0, P.STONE[2], "grey", short, moustache, "board", None, P.STONE, ("stars", P.STONE), [spectacles]),
    (0, "square", "smirk", 0, F[2], "chestnut", bun, None, "scarf", P.PINE, P.EARTH, ("leaves", P.AUTUMN), [soot]),
    (1, "round", "stern", 1, W[1], "grey", short, goatee, None, None, V, ("willow", P.MAGIC), [ruff, monocle]),
    (0, "round", "smile", 0, B[3], "white", curls, None, None, None, B, ("aurora", P.WATER), [goose]),
]


def governor(n):
    skin, jaw, mouth, tilt, eye, hair, style, chin, hat, cloth, cloak, (scene, wall), extras = PEOPLE[n]
    p, sk, h = Pix(48, 48), P.SKIN[skin], HAIR[hair]
    if hat == "hood":
        hood(p, cloth)
    if style in (long, curls, braids):
        p.ell(23.5, 18, 12, 11, h[1])
    shoulders(p, cloak, 38, 19)
    p.line(24, 40, 24, 47, cloak[1])
    face(p, sk, jaw, eye=eye, brow=h[1] if hair != "white" else h[0], tilt=tilt, mouth=mouth, blush=sk[1] if mouth == "smile" else None)
    bald(p, sk)
    if style and not (hat in ("nightcap", "helmet") and style is tuft):
        style(p, h)
    if chin:
        chin(p, h)
    if hat and hat != "hood":
        HATS[hat](p, cloth)
    if hat == "hood":
        spans(p, [6, 9, 11, 12, 12], 5, cloth[2]), p.rect(13, 8, 4, 9, cloth[3]), p.rect(32, 8, 4, 9, cloth[1])
    for extra in extras:
        extra(p)
    return finish(backdrop(wall[1], wall[0], wall[2], 20 + n, scene), p)


def add_all(atlas, scale2):
    for n in range(len(PEOPLE)):
        atlas.add(f"portrait/governor_{n}", scale2(governor(n).img))
