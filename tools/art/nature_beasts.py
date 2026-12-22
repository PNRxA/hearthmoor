"""Wild beasts, and the five with a name. Drawn with the rig of the farm animals; the large ones are set by hand."""

import palette as P
from units_animals import _beast, _grazing
from units_rig import Fig

BOAR = {
    "g": {"t": P.EARTH[0], "u": P.EARTH[1], "v": P.WOOD[1], "w": P.WOOD[2], "b": P.WOOD[3], "T": P.PLASTER[5], "x": P.INK_SOFT, "m": P.INK_SOFT, "h": P.WOOD[1]},
    "e": ["...mmmm......", "..mwwwmmm.h..", ".vwwwwwvvvhu.", "tvvwwvvvvvEvb", "tvvvvvvvuvvbb", ".uvvvvuuuuvT.", "..tuuuut.tu.."],
    "s": ["..mmmm..", ".hmwwmh.", ".vwwwwv.", ".vEwwEv.", "uvvbbvvu", "uvTxxTvu", ".uvbbvu.", ".tuuuut."],
    "n": ["..mmmm..", ".vmwwmu.", ".vwwwvu.", "uvvwvvuu", "uvvvvuuu", ".uvtvuu.", ".tuuuut."],
    "graze": ["...mmmm......", "..mwwwmmm....", ".vwwwwwvvvh..", "tvvwwvvvvvuh.", "tvvvvvvvuvEv.", ".uvvvvuuuuvvb", "..tuuuut..Tbb"], "down": -9,
    "fore": 8, "leg": 2,
}
WOLF = {
    "g": {"t": P.STONE[0], "u": P.STONE[1], "v": P.STONE[2], "w": P.STONE[3], "b": P.STONE[5], "x": P.STONE[0], "h": P.STONE[0]},
    "e": [".........h.h.", ".........hww.", "w......wwvvEv", "wv..wwwwwvvbb", ".vwwwwvvvvb..", ".uvvvvvvub...", "..uvuuuub...."],
    "s": [".h..h.", ".wwvv.", ".vEvE.", ".vbbu.", ".wbbu.", "wvbbuu", "vvbbuu", "uvbbut"],
    "n": [".h..h.", ".wvvu.", ".wvvu.", "wwvvuu", "wvwvuu", "vvwuuu", "uvwwut", ".uwwt."],
    "graze": ["..............", "w......www....", "wv..wwwwwvvh..", ".vwwwwvvvvvhw.", ".uvvvvvvubvvEv", "..uvuuuub..vbb"], "down": -9,
    "fore": 7, "leg": 3,
}
BEAR = {
    "g": {"t": P.EARTH[0], "u": P.WOOD[0], "v": P.WOOD[1], "w": P.WOOD[2], "b": P.WOOD[4], "x": P.INK_SOFT, "h": P.WOOD[1]},
    "e": ["....wwww..h.h..", "..wwwwwwwwwww..", ".wwwvvvvwwvvEv.", "vwwvvvvvvvvvvbb", "vwvvvvvvvvuvbb.", "vvvvvvvvvvuu...", "uvvvvvvvvvu....", ".uuvvvuuuu....."],
    "s": [".h....h.", ".wwwwww.", ".wEwwEv.", ".vwbbvv.", "wwbxxbvv", "wwvbbvvu", "wwvvvvvu", "vwvvvvuu", "uvvvvvuu", ".uuvvuu."],
    "n": [".h....h.", ".wwwwwv.", ".wwwwvv.", "wwwwvvvu", "wwwvvvvu", "wwwvvvvu", "wwvvvvuu", "vvvvvvuu", ".uvvvuu."],
    "graze": ["....wwww.......", "..wwwwwwwwh....", ".wwwvvvvwwwh...", "vwwvvvvvvvww...", "vwvvvvvvvvvvEv.", "vvvvvvvvvvuvvbb", "uvvvvvvvvvu.bb.", ".uuvvvuuuu....."], "down": -10,
    "fore": 10, "leg": 2,
}
BEAVER = {
    "g": {"t": P.EARTH[0], "u": P.WOOD[1], "v": P.WOOD[2], "w": P.WOOD[3], "b": P.WOOD[4], "x": P.EARTH[1], "h": P.WOOD[1], "T": P.PLASTER[5]},
    "e": ["....vww....", "..vvwwwvh..", ".uvvwvvvvE.", "xuvvvvvvvbb", "xxuuvvvuuT.", "xx........."],
    "s": [".vwwv.", "hEwwEh", "vwbbwv", "vwTTwu", "uvvvvu", ".uuuu."],
    "n": [".vwwv.", "hvwwvh", "vwwwvu", "vvvvuu", "uvvvuu", "..xx..", "..xx.."],
    "graze": ["....vww....", "..vvwwwv...", ".uvvwvvvvh.", "xuvvvvvvvEv", "xxuuvvvuubb", "xx.......T."], "down": -7,
    "fore": 6, "leg": 1,
}

# The five. Each looks east; the frames are a slow walk of two beats and a look around.
STAG = {
    "g": {"t": P.STONE[3], "u": P.METAL[4], "v": P.PLASTER[4], "w": P.SNOW[5], "h": P.STONE[3], "H": P.STONE[4], "x": P.STONE[1], "b": P.SNOW[5], "p": P.BLOSSOM[2]},
    "e": [
        ".........h..h....h.",
        ".......h.h..hh..hh.",
        ".......hhh...h.hh..",
        "........hHh.hHhh...",
        ".........hHhHh.....",
        "..........wHw......",
        "..........wwwwh....",
        ".........vwwwEww...",
        ".........vvwwwwwp..",
        "........vvvw.uu....",
        "..wwwwwwvvvw.......",
        ".wwwwwwwwvvw.......",
        "bwwwwvvwwwvv.......",
        "bvwwvvvvvvvu.......",
        ".uvvvvvvvvvu.......",
        "..uuuvvuuuu........",
    ], "leg": 6, "fore": 10, "hind": 3,
    "lights": [(7, 1), (9, 0), (12, 0), (17, 0), (16, 2), (8, 3), (12, 3)],
}
MOSS = {
    "g": {"t": P.EARTH[0], "u": P.WOOD[0], "v": P.WOOD[1], "w": P.WOOD[2], "b": P.WOOD[4], "x": P.INK_SOFT, "h": P.WOOD[1], "g": P.MEADOW[2], "G": P.MEADOW[4],
          "k": P.PLASTER[4], "K": P.INK_SOFT, "l": P.FOLIAGE[3], "L": P.FOLIAGE[4], "M": P.MEADOW[5], "d": P.FOLIAGE[2]},
    "e": [
        "......dllLL..........",
        ".....dlLLMLl.........",
        "....dllLMLLLl........",
        "....dlLLLLMLl........",
        "....ddllLLLlld.......",
        ".....dllLllld........",
        "......dd.kldd........",
        "........Kk...........",
        "........kk...........",
        "........kK.....h..h..",
        "...gGGGggkgGg..wwww..",
        "..gwgGwwggwwggwwwwww.",
        ".wwwwwvvwwwwwwwwvEvv.",
        "vwwwwvvvvvwwwwvvvvvbb",
        "vwwwvvvvvvvwwvvvvvbbx",
        "vwwvvvvvvvvvvvvuvvbb.",
        "vvwvvvvvvvvvvvvuu....",
        "uvvvvvvvvvvvvvuu.....",
        "uvvvvvvvvvvvvvu......",
        ".uuvvvvuuuvvuu.......",
    ], "leg": 3, "fore": 12, "hind": 3, "thick": 3, "lights": [],
}
PALE = {
    "g": {"t": P.STONE[3], "u": P.SNOW[2], "v": P.SNOW[3], "w": P.SNOW[5], "b": P.SNOW[5], "x": P.STONE[2], "h": P.STONE[3], "i": P.WATER[4]},
    "e": [
        "..............h..h....",
        "..............hw.wh...",
        ".............wwwwwww..",
        "............wwwwiwwwww",
        "ww.........wwwvwwwwwwx",
        "wwww.....wwwwwvvuwww..",
        ".wwwwwwwwwwwwvvuu.....",
        ".wwwwwwwwwwwvvvu....",
        "..vwwwwvvvwwvvu.....",
        "..uvwwvvvvvvvvu.....",
        "..uuvvvvuuvvvu......",
        "...uuvvu..uuu.......",
    ], "leg": 5, "fore": 11, "hind": 4, "lights": [],
}
ALDERMAN = {
    "g": {"t": P.INK_SOFT, "u": P.EARTH[0], "v": P.EARTH[1], "w": P.WOOD[1], "W": P.WOOD[2], "b": P.WOOD[3], "T": P.PLASTER[5], "x": P.INK_SOFT, "m": P.STONE[1], "M": P.STONE[2],
          "h": P.WOOD[1]},
    "e": [
        "......mMmMmMm..........",
        "...mMmmmmmmmmmMm.......",
        "..mwwWWWwwwwmmmmmm.h...",
        ".vwwWWWWWwwwwwwwmmhhw..",
        ".vwWWWWwwwwwwwwwwwwwww.",
        "vwwwWWwwwwwwwwwwwwwEwww",
        "vwwwwwwwwwwwwwwwwwwwwbbb",
        "vvwwwwwwwwwwwwvwwwwwwbxx",
        "vvwwwwwwwwwwwvvwwTwwwbbb",
        "uvvwwwwwwwwwwvvvwTTwww..",
        "uvvvwwwwwwwwvvvuu.TT....",
        ".uvvvvwwwwvvvvuu........",
        ".uuvvvvvvvvvvuu.........",
        "...uuuuuuuuuu...........",
    ], "leg": 3, "fore": 13, "hind": 4, "thick": 3, "lights": [],
}


def _large(a, beat):
    """A big beast walking east. Two beats of legs, and a head that nods with them."""
    fig = Fig({**Fig().g, **a["g"]})
    rows, leg, thick = a["e"], a["leg"], a.get("thick", 2)
    x0 = -(max(map(len, rows)) // 2)
    cycle = ((1, 0), (0, 0), (-1, 0), (0, 1))
    for i, hip in enumerate((x0 + a["hind"], x0 + a["fore"])):
        for near in (0, 1):
            dx, lift = (0, 0) if beat is None else cycle[(beat + near * 2 + i) % 4]
            bx = hip + (0 if near else thick + 1)
            c = "u" if near else "t"
            for k in range(thick):
                fig.line(bx + k, -leg - 2, bx + dx + k, -1 - lift, c if k or not near else "v")
                fig.dot(bx + dx + k, -1 - lift, "x")
    body = Fig(fig.g)
    body.art(rows, x0, -leg - len(rows))
    bob = -(beat % 2) if beat is not None else 0
    fig.add(body, None, 0, bob)
    for n, (x, y) in enumerate(a["lights"]):
        t = ((beat or 0) + n) % 4
        fig.glow(x0 + x, -leg - len(rows) + y + bob - 1, P.GOLD[5] if t else P.GOLD[4])
        if t == 1:
            fig.glow(x0 + x, -leg - len(rows) + y + bob - 2, P.GOLD[4])
    return fig


WHALE = [
    [
        "...............................",
        ".........wwwwwwwww.............",
        "......wwwwwwwwwwwwwww..........",
        "....wwwwwvvvvvvwwwwwwww........",
        "...wwwvvvvvvvvvvvvwwwwww....ww.",
        "..wwEvvvvvvvvvvvvvvvvvwwwwwww..",
        "..vvvvvuuvuuvvvvvvvvvvvvvwwv...",
        "f.uubbbbbbbbuuuvvvvvvvvuuu.f...",
        ".ffffuuubbbbbbbbuuuuuufffff....",
        "...ffff.fffffffffffff.ffff.....",
    ],
    [
        "...............................",
        "...............................",
        ".........wwwwwwwww.............",
        "......wwwwwwwwwwwwwww.......ww.",
        "....wwwwwvvvvvvwwwwwwww...www..",
        "...wwEvvvvvvvvvvvvwwwwwwwwww...",
        "..vvvvvuuvuuvvvvvvvvvvvwwwv....",
        ".f.uubbbbbbbuuuvvvvvvvvuu.f....",
        "ffffuuubbbbbbbbuuuuuufffffff...",
        "..fff..ffffffffffff..fff.......",
    ],
]


def whale():
    """Auntie Fathom comes up, breathes out and hums."""
    g = {**Fig().g, "u": P.SNOW[1], "v": P.SNOW[3], "w": P.SNOW[5], "b": P.SNOW[4], "f": P.WATER[5], "E": P.INK}
    out = []
    for f in range(6):
        fig = Fig(g)
        fig.art(WHALE[(0, 0, 0, 1, 1, 1)[f]], -15, -10)
        spout = {1: [(6, 2), (6, 3)], 2: [(6, 2), (6, 3), (5, 4), (7, 4), (6, 5)], 3: [(4, 5), (8, 5), (6, 6), (5, 7), (7, 7), (6, 4)], 4: [(3, 6), (9, 6), (6, 8)]}.get(f, [])
        for x, y in spout:
            fig.glow(-15 + x + 4, -10 - y + 3, P.SNOW[5] if (x + y) % 2 else P.WATER[5])
        # barnacles, like a string of pearls
        for x, y in ((10, 6), (13, 6), (16, 5), (19, 5)):
            fig.dot(-15 + x, -10 + y + (f > 2), P.BLOSSOM[4])
        out.append(fig)
    return out


def prints():
    """One pair of tracks for each legend that walks, seen from above, heading east."""
    h, m = P.INK_SOFT[:3] + (120,), P.INK_SOFT[:3] + (80,)
    shapes = {
        "lantern_stag": ["hh..", "....", "hh..", "....", "..hh", "....", "..hh"],
        "grandmother_moss": ["m.m...", "hhhm..", "hhhm..", "......", "..m.m.", ".mhhh.", ".mhhh."],
        "pale_winter": ["m.m..", ".hh..", "m.m..", ".....", "..m.m", "...hh", "..m.m"],
        "the_alderman": ["hh...", "hh...", ".....", "...hh", "...hh"],
        "wolves": ["m.m..", ".h...", ".....", "..m.m", "...h."],
        "deer": ["h...", "h...", "..h.", "..h."],
    }
    return shapes, {"h": h, "m": m}


def beasts():
    """{id: [Fig]} sheets for each beast, as the farm animals have them."""
    out = {}
    for name, a in (("boar", BOAR), ("wolf", WOLF), ("bear", BEAR), ("beaver", BEAVER)):
        sheets = {f"walk/{d}": [_beast(a, d, f)[0] for f in range(4)] for d in ("s", "e", "n")}
        sheets["idle"] = _grazing(a)
        out[name] = sheets
    for name, a in (("lantern_stag", STAG), ("grandmother_moss", MOSS), ("pale_winter", PALE), ("the_alderman", ALDERMAN)):
        out[name] = {"walk/e": [_large(a, f) for f in range(4)], "idle": [_large(a, None)] * 3 + [_large(a, 1)]}
    out["auntie_fathom"] = {"walk/e": whale(), "idle": whale()}
    return out
