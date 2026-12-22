"""Portraits of agents, 48x48, opaque: `portrait/agent_<n>`. The people of `ui_governors.py`, but one never quite sees
all of them."""

import palette as P
import ui_governors as gov
from ui_kit import Pix
from ui_portraits import backdrop, face, finish, shoulders, spans

S, W, R, G = P.STONE, P.WOOD, P.CLOTH_RED, P.GOLD


def collar(p, c):
    """Turned up to the ears."""
    p.poly([(10, 47), (12, 26), (22, 36), (24, 47)], c[2]), p.poly([(37, 47), (36, 26), (26, 36), (24, 47)], c[1])
    p.line(12, 27, 22, 37, c[3]), p.line(35, 27, 26, 37, c[2])


def brim(p, c, low=16):
    """A wide hat, worn low. The shade does the rest."""
    spans(p, [6, 9, 10, 10, 10, 10, 10], low - 11, c[2])
    p.rect(14, low - 4, 20, 2, R[2]), p.rect(14, low - 4, 20, 1, R[3])
    p.ell(23.5, low - 1, 17, 2.4, c[2]), p.rect(9, low - 2, 26, 1, c[3]), p.rect(12, low + 1, 24, 1, c[0])


def shade(p, y0, y1):
    """Darkens the skin under a hat, one step along whatever ramp it is from."""
    table = {}
    for ramp in P.SKIN:
        for i, c in enumerate(ramp):
            table[c] = ramp[max(0, i - 1)]
    for y in range(y0, y1):
        for x in range(p.w):
            c = p.get(x, y)
            if c in table:
                p.dot(x, y, table[c])


def mask(p, c=S):
    """A cloth over the nose."""
    p.poly([(15, 26), (24, 24), (33, 26), (31, 36), (24, 40), (17, 36)], c[2]), p.line(15, 26, 24, 24, c[3]), p.line(24, 24, 33, 26, c[3])
    p.line(20, 30, 28, 30, c[1]), p.line(21, 34, 27, 34, c[1])


def domino(p):
    p.rect(15, 20, 18, 7, P.INK), p.rect(18, 22, 4, 3, P.PLASTER[5]), p.rect(26, 22, 4, 3, P.PLASTER[5]), p.rect(20, 22, 2, 3, P.INK_SOFT), p.rect(28, 22, 2, 3, P.INK_SOFT)


def newspaper(p):
    """Two holes, at eye height."""
    c = P.PLASTER
    p.rect(5, 17, 38, 28, c[4]), p.rect(5, 17, 38, 1, c[5]), p.rect(23, 17, 2, 28, c[2]), p.rect(5, 44, 38, 1, c[2])
    p.rect(8, 27, 13, 2, S[1]), p.rect(27, 27, 12, 2, S[1])
    for y in range(31, 43, 2):
        p.rect(8, y, 12 - y % 3, 1, c[1]), p.rect(27, y, 9 + y % 4, 1, c[1])
    for x in (16, 28):
        p.ell(x + 1, 22, 3, 2.4, P.INK), p.rect(x, 21, 3, 2, P.PLASTER[5]), p.rect(x + 1, 21, 1, 2, P.INK)


def curtain(p):
    c = P.CLOTH_RED
    p.rect(26, 0, 22, 48, c[2])
    for x in range(26, 48, 5):
        p.rect(x, 0, 1, 48, c[1]), p.rect(x + 2, 0, 1, 48, c[3])
    p.rect(26, 0, 1, 48, c[0])


def moonlit(p, c):
    """Hair only, against the light."""
    p.ell(23.5, 15, 11, 9, c[1])


# (skin, jaw, mouth, tilt, eyes, hair, style, cloak, backdrop, dress)
PEOPLE = [
    (0, "long", "smirk", 0, P.FOLIAGE[2], "brown", None, S, ("stars", P.DEEP), "hat"),
    (2, "soft", "calm", -1, W[1], "black", gov.long, P.MAGIC, ("domes", P.MAGIC), "domino"),
    (1, "square", "stern", 1, W[1], "black", gov.short, W, ("willow", P.PINE), "mask"),
    (0, "round", "smile", 0, P.ROOF_BLUE[3], "grey", gov.bun, P.EARTH, ("leaves", P.AUTUMN), "plain"),
    (0, "long", "calm", 0, S[2], "white", None, P.ROOF_BLUE, ("aurora", P.STONE), "paper"),
    (2, "round", "smirk", -1, W[1], "black", gov.curls, P.CLOTH_RED, ("stars", P.ROOF_BLUE), "curtain"),
    (1, "long", "calm", 0, P.FOLIAGE[1], "black", None, P.PINE, ("leaves", P.PINE), "hood"),
    (0, "soft", "smirk", 1, P.MAGIC[2], "red", gov.parted, P.INK_SOFT, ("willow", P.WATER), "monocle"),
]


def agent(n):
    skin, jaw, mouth, tilt, eye, hair, style, cloak, (scene, wall), dress = PEOPLE[n]
    if cloak is P.INK_SOFT:
        cloak = [P.INK, P.INK_SOFT, S[1], S[2]]
    p, sk, h = Pix(48, 48), P.SKIN[skin], gov.HAIR[hair]
    if dress == "hood":
        gov.hood(p, cloak)
    if style in (gov.long, gov.curls):
        p.ell(23.5, 18, 12, 11, h[1])
    shoulders(p, cloak, 38, 19)
    face(p, sk, jaw, eye=eye, brow=h[1] if hair != "white" else h[0], tilt=tilt, mouth=mouth, blush=None)
    gov.bald(p, sk)
    if style:
        style(p, h)
    if dress == "hat":
        collar(p, cloak), shade(p, 14, 26), brim(p, cloak, 17)
    elif dress == "domino":
        domino(p)
    elif dress == "mask":
        mask(p), collar(p, cloak)
    elif dress == "plain":
        gov.spectacles(p), gov.flower(p)
    elif dress == "paper":
        brim(p, cloak, 14), newspaper(p)
    elif dress == "curtain":
        curtain(p)
    elif dress == "hood":
        spans(p, [6, 9, 11, 12, 12, 12, 12], 5, cloak[2]), p.rect(12, 9, 4, 14, cloak[3]), p.rect(32, 9, 4, 14, cloak[1]), shade(p, 12, 25)
    elif dress == "monocle":
        gov.monocle(p), collar(p, cloak)
    return finish(backdrop(wall[1], wall[0], wall[2], 60 + n, scene), p)


def add_all(atlas, scale2):
    for n in range(len(PEOPLE)):
        atlas.add(f"portrait/agent_{n}", scale2(agent(n).img))
