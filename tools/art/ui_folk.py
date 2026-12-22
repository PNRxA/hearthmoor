"""Portraits of ordinary people, 48x48, opaque: `portrait/folk_<n>`, three for each of `LOOKS` in
`crates/content/src/folk.rs`: as a child, grown up and old. The same face through a whole life."""

import palette as P
import ui_governors as gov
from ui_kit import Pix
from ui_portraits import backdrop, face, finish, shoulders, spans

W, S, R, B, F = P.WOOD, P.STONE, P.CLOTH_RED, P.ROOF_BLUE, P.FOLIAGE
PL = P.PLASTER


def ponytail(p, h):
    gov.short(p, h)
    p.poly([(33, 12), (40, 16), (41, 28), (37, 32), (35, 22)], h[2]), p.line(39, 17, 40, 28, h[1]), p.rect(33, 12, 3, 3, R[2])


def bob(p, h):
    gov.short(p, h)
    p.rect(12, 14, 4, 15, h[2]), p.rect(32, 14, 4, 15, h[1]), p.rect(12, 14, 1, 14, h[3]), p.rect(13, 28, 3, 2, h[1]), p.rect(32, 28, 3, 2, h[0])


def crop(p, h):
    gov.crown(p, h, [5, 8, 9, 10, 10, 9])
    p.rect(14, 13, 2, 5, h[2]), p.rect(32, 13, 2, 5, h[1])


def pigtails(p, h):
    gov.parted(p, h)
    for x, c in ((10, h[2]), (35, h[1])):
        p.ell(x + 1.5, 24, 3, 5, c), p.ell(x + 1, 22, 1.4, 2.4, h[3] if x < 20 else c), p.rect(x + 1, 18, 3, 2, R[3])


def mop(p, h):
    """A child's hair, by the end of any day."""
    gov.curls(p, h)
    p.poly([(16, 13), (22, 17), (24, 12)], h[2]), p.poly([(24, 12), (28, 17), (32, 12)], h[2])


def kerchief(p, c):
    gov.scarf(p, c)


def apron(p):
    p.rect(17, 40, 14, 8, PL[4]), p.rect(17, 40, 14, 1, PL[5]), p.line(17, 40, 13, 36, PL[3]), p.line(30, 40, 34, 36, PL[3])


def collar(p):
    p.poly([(16, 38), (24, 44), (20, 37)], PL[5]), p.poly([(31, 38), (24, 44), (28, 37)], PL[4])


def shawl(p, c):
    p.poly([(5, 47), (13, 37), (24, 45), (24, 47)], c[2]), p.poly([(42, 47), (35, 37), (24, 45), (24, 47)], c[1]), p.line(13, 37, 24, 45, c[3])
    for x in range(8, 40, 4):
        p.dot(x, 47 - abs(24 - x) // 9, c[4 if len(c) > 4 else 3])


def lines(p, sk):
    """Laughed at a good deal."""
    p.dot(16, 25, sk[1]), p.dot(16, 27, sk[1]), p.dot(31, 25, sk[0]), p.dot(31, 27, sk[0])
    p.line(19, 27, 18, 30, sk[1]), p.line(28, 27, 29, 30, sk[0]), p.line(20, 16, 27, 16, sk[1])


def missing_tooth(p):
    p.rect(21, 30, 6, 2, PL[5]), p.rect(24, 30, 1, 2, P.INK)


# (skin, jaw, eyes, hair, style, chin, hat, hat cloth, clothes, oddments, child's hair, hair in old age, backdrop)
# Women first, then men, in the order of LOOKS.
PEOPLE = [
    (0, "soft", F[2], "red", gov.bun, None, None, None, P.PINE, [gov.freckles], pigtails, gov.bun, P.MEADOW),
    (0, "round", B[3], "blond", gov.long, None, None, None, P.WATER, [], pigtails, gov.curls, P.WATER),
    (0, "soft", W[1], "brown", bob, None, kerchief, R, R, [apron], mop, gov.bun, P.EARTH),
    (0, "long", F[2], "red", gov.braids, None, None, None, P.PINE, [gov.freckles, collar], pigtails, gov.bun, P.AUTUMN),
    (1, "soft", W[1], "black", gov.braids, None, None, None, P.AUTUMN, [apron], mop, gov.bun, P.SAND),
    (2, "round", W[1], "black", gov.bun, None, None, None, P.ROOF_RED, [gov.earrings], pigtails, gov.curls, P.GOLD),
    (1, "long", W[1], "black", bob, None, kerchief, P.AUTUMN, P.AUTUMN, [], bob, gov.long, P.EARTH),
    (1, "round", F[1], "brown", gov.long, None, None, None, P.MAGIC, [gov.flower], pigtails, gov.bun, P.MAGIC),
    (1, "soft", W[1], "brown", ponytail, None, None, None, P.MAGIC, [collar], ponytail, bob, P.MARSH),
    (2, "soft", W[1], "black", gov.curls, None, None, None, P.ROOF_RED, [gov.earrings], mop, gov.curls, P.ROOF_THATCH),
    (0, "square", W[1], "brown", crop, None, None, None, B, [apron], mop, gov.fringe, P.STONE),
    (0, "long", F[2], "chestnut", gov.parted, gov.moustache, gov.cap, P.PINE, P.PINE, [], crop, gov.fringe, P.PINE),
    (0, "round", B[3], "blond", gov.short, gov.goatee, None, None, P.EARTH, [collar], mop, gov.fringe, P.MEADOW),
    (0, "square", W[1], "brown", gov.short, gov.beard, None, None, B, [apron, gov.soot], gov.tuft, None, P.ROOF_BLUE),
    (2, "square", W[1], "black", crop, None, gov.cap, P.ROOF_THATCH, P.ROOF_THATCH, [], crop, gov.fringe, P.SAND),
    (1, "round", W[1], "black", gov.curls, gov.beard, None, None, R, [apron], mop, None, P.ROOF_RED),
    (2, "long", W[1], "black", crop, gov.goatee, None, None, P.ROOF_THATCH, [collar], gov.tuft, crop, P.GOLD),
    (2, "soft", W[1], "black", gov.short, gov.moustache, gov.cap, B, B, [], mop, gov.fringe, P.DEEP),
    (2, "round", W[1], "black", gov.curls, None, None, None, B, [gov.scar], crop, gov.curls, P.WATER),
    (1, "long", W[1], "black", gov.long, gov.goatee, None, None, R, [], bob, gov.long, P.EARTH),
]
MOUTHS = ("smile", "calm", "smile", "smirk", "calm")


def shrink(p, sk):
    """A child's face: the same one, smaller, with room for more eyes."""
    small = p.img.resize((40, 40), 0)
    out = Pix(48, 48)
    out.paste(small, 4, 8)
    return out


def folk(look, age):
    skin, jaw, eye, hair, style, chin, hat, cloth, clothes, extras, young, old, wall = PEOPLE[look]
    woman = look < 10
    if clothes is R:
        clothes = [R[0], R[1], R[2], R[3], R[4]]
    p, sk = Pix(48, 48), P.SKIN[skin]
    tone = "grey" if age == 2 and look % 3 else "white" if age == 2 else hair
    h = gov.HAIR[tone]
    cut = (young, style, old)[age]
    if cut in (gov.long, gov.curls, gov.braids, bob, mop):
        p.ell(23.5, 18, 12, 11, h[1])
    shoulders(p, clothes, 38, 19 if age else 15)
    p.line(24, 40, 24, 47, clothes[1])
    mouth = "smile" if age == 0 else MOUTHS[(look + age) % 5]
    lips = R[2] if woman or age == 0 else sk[1]
    face(p, sk, "round" if age == 0 else jaw, eye=eye, brow=h[1] if tone != "white" else h[0], tilt=-1 if age == 0 else 0, mouth=mouth, lips=lips,
         blush=sk[1] if age == 0 or mouth == "smile" else None)
    gov.bald(p, sk)
    if age == 2:
        lines(p, sk)
    if cut:
        cut(p, h)
    if age == 0 and look % 4 == 1:
        missing_tooth(p)
    if age == 1:
        if chin:
            chin(p, h)
        if hat:
            hat(p, cloth)
        for extra in extras:
            extra(p)
    if age == 2:
        if woman:
            shawl(p, [P.MAGIC, P.PINE, R, P.ROOF_BLUE][look % 4])
        else:
            (gov.great_beard if look % 2 else gov.beard)(p, h)
        if look % 4 == 3:
            gov.spectacles(p)
    if age == 0:
        p = shrink(p, sk)
    kind = ("leaves", "willow", "forge", "domes", "aurora")[(look * 2 + age) % 5]
    return finish(backdrop(wall[2], wall[1], wall[3], 100 + look * 3 + age, kind), p)


def add_all(atlas, scale2):
    for look in range(len(PEOPLE)):
        for age in range(3):
            atlas.add(f"portrait/folk_{look * 3 + age}", scale2(folk(look, age).img))

