"""Farm and wild animals: each facing gets hand-set art, legs are animated in code."""

import palette as P
from units_rig import Fig

SHEEP = {
    "g": {"t": P.PLASTER[1], "u": P.PLASTER[2], "v": P.PLASTER[4], "w": P.PLASTER[5], "h": P.STONE[0], "H": P.STONE[1], "x": P.STONE[0]},
    "e": ["..wvwvv....", ".wvvvvvuhh.", "wvvuvvvHHhh", "vvvvvuvuEHh", "uvuvvvuuhh.", ".utuuutt..."],
    "s": ["..wvvu..", ".wvvvvu.", "wvvvvuvu", "vhHHHhuu", "vHEHEHut", "uuHHHuut", ".u.hh.t."],
    "n": ["...hh...", "..wvvu..", ".wvvvvu.", "wvvuvvuu", "vvvvvuvu", "uvuwvuut", ".utuutt."],
    "graze": ["..wvwvv.....", ".wvvvvvu....", "wvvuvvvvu...", "vvvvvuvuvhh.", "uvuvvvuuHHhh", ".utuuutthEHh", ".........hhh"], "down": -8,
    "fore": 6, "leg": 2,
}
DEER = {
    "g": {"t": P.WOOD[1], "u": P.WOOD[2], "v": P.WOOD[3], "w": P.WOOD[4], "h": P.EARTH[4], "H": P.EARTH[3], "x": P.WOOD[0], "b": P.PLASTER[4]},
    "e": ["........h.h.h", "........hh.hh", ".........h.h.", ".........HwH.", "........wvvEv", "........vvvvv", ".......wvub..",
          "bwvwvwvvvu...", "bvvvvvvvu....", ".uvvvvvub....", ".tu...bb....."],
    "s": ["h.h..h.h", "hh....hh", ".hh..hh.", "..HwvH..", "u.wvvu.u", ".vEvvEu.", "..vbbu..", "..vEEu..", ".wvbbvu.", ".vvbbuu.", ".uvbbut."],
    "n": ["h.h..h.h", "hh....hh", ".hh..hh.", "..HwvH..", "u.vvvu.u", "..vvvu..", ".wvvvvu.", ".vwvvwu.", ".vvbbuu.", ".uvbbut.", ".uubbtt."],
    "graze": ["bwvwvwvwvu.....", "bvvvvvvvvvu.h.h", ".uvvvvvubvvuhh.", ".tu...bb.vvwH..", "..........vvEv.", "...........vvvx"], "down": -7,
    "fore": 7, "leg": 3,
}
DOG = {
    "g": {"t": P.EARTH[1], "u": P.ROOF_THATCH[1], "v": P.ROOF_THATCH[2], "w": P.ROOF_THATCH[3], "b": P.PLASTER[4], "x": P.EARTH[1], "h": P.EARTH[1]},
    "e": ["......wv...", "w....hwvvv.", "wv...hvEvvE", ".vwvwhvvbb.", ".wvvvvub...", ".uvvuubb..."],
    "s": [".hwvvh.", ".hvvvh.", ".hEvEh.", "..bEb..", ".wbbbu.", ".vbbbu."],
    "n": ["..w....", ".hwvvh.", ".hvvvh.", ".hvvvh.", ".wvwvu.", ".vvwuu.", ".uvwut."],
    "fore": 6, "leg": 2,
}
CHICKEN = {
    "g": {"t": P.PLASTER[1], "u": P.PLASTER[2], "v": P.PLASTER[4], "w": P.PLASTER[5], "r": P.CLOTH_RED[2], "x": P.GOLD[3]},
    "e": ["....rr.", "....wvv", "w...vEv", "vv.wvrx", "uvvvvu.", ".uuuu.."],
    "s": [".rr.", ".wv.", "EvvE", "wxxv", "vrvu", "uvuu"],
    "n": [".rr.", ".wv.", "wvvu", "wwvu", "vuvu", "uwwt"],
    "graze": ["w........", "wv.......", "vvvwvu...", "uvvvwvv..", ".uuu.vErr", "......x.."], "down": -6,
    "fore": 3, "leg": 1,
}
CYCLE = ((1, 0), (0, 0), (-1, 0), (0, 1))


def _beast(a, d, beat):
    fig = Fig({**Fig().g, **a["g"]})
    leg = a["leg"]
    rows = a[d]
    fowl = a is CHICKEN
    x0 = -(max(map(len, rows)) // 2)
    bob = -(beat % 2) if beat is not None else 0
    if d == "e":
        hips = [x0 + 2, x0 + a["fore"]]
        for i, hip in enumerate(hips):
            for near in ((1,) if fowl else (0, 1)):
                dx, lift = (0, 0) if beat is None else CYCLE[(beat + near * 2 + i) % 4]
                c = "x" if fowl else ("u" if near else "t") if a is not SHEEP else ("H" if near else "h")
                bx = hip + (0 if near else 1)
                fig.line(bx, -leg - 1, bx + dx, -1 - lift, c)
                if not fowl:
                    fig.dot(bx + dx, -1 - lift, "x")
    else:
        for side in (0, 1):
            lift = 0 if beat is None else ((0, 0, 0, 1), (0, 1, 0, 0))[side][beat]
            half = 1 if fowl else 2
            x = (-half, half - 1)[side]
            for y in range(-leg - 1, -lift):
                c = "x" if fowl or y == -1 - lift else ("H" if a is SHEEP else ("v", "u")[side])
                fig.dot(x, y, c)
                if a is SHEEP:
                    fig.dot(x - 1 + 2 * side, y, c)
    body = Fig(fig.g)
    body.art(rows, x0, -leg - len(rows))
    fig.add(body, None, 0, bob)
    return fig, x0, bob


def _grazing(a):
    """Idle: look around, then put the head down and chew."""
    up = _beast(a, "e", None)[0]
    down = []
    for chew in (0, 1):
        fig = _beast({**a, "e": ["." * len(a["e"][0])]}, "e", None)[0]
        x0 = -(len(a["e"][0]) // 2)
        rows = a["graze"]
        fig.art(rows[:-2], x0, a["down"])
        fig.art(rows[-2:], x0 + chew, a["down"] + len(rows) - 2)
        down.append(fig)
    return [up, up, up, down[0], down[1], down[0], down[1], up]


GULL = [
    ["#w.........w#", ".vww.....wwv.", "..uvww.wwvu..", "....vwwwv....", ".....wvu.....", "......x......"],
    [".............", ".#wwwvwvwww#.", "...vvvwvvv...", "....vwwwv....", ".....wvu.....", "......x......"],
    [".............", "......w......", "...wwwwwww...", "..vvvwwwvvv..", ".#u..wvu..u#.", "......x......"],
    [".............", ".#wwwvwvwww#.", "...vvvwvvv...", "....vwwwv....", ".....wvu.....", "......x......"],
]


def animals():
    """{name: {animation: [Fig]}}"""
    out = {}
    for name, a in (("sheep", SHEEP), ("deer", DEER), ("chicken", CHICKEN), ("dog", DOG)):
        sheets = {f"walk/{d}": [_beast(a, d, f)[0] for f in range(4)] for d in ("s", "e", "n")}
        if name == "dog":
            idle = [_beast(a, "e", None)[0] for _ in range(4)]
            for f, k in enumerate((0, 1, 0, 1)):        # wag
                tail = [(-5, -7), (-5, -6), (-4, -6), (-4, -5)]
                for p in tail:
                    idle[f].px.pop(p, None)
                for p, c in zip([(-5 - k, -7), (-5, -6), (-4, -5)], "wwv"):
                    idle[f].dot(*p, c)
            sheets["idle"] = idle
        else:
            sheets["idle"] = _grazing(a)
        out[name] = sheets
    g = {**Fig().g, "u": P.STONE[3], "v": P.METAL[4], "w": P.PLASTER[5], "x": P.GOLD[2]}
    fly = []
    for rows in GULL:
        f = Fig(g)
        f.art(rows, -6, -6)
        fly.append(f)
    out["gull"] = {"fly": fly}
    return out
