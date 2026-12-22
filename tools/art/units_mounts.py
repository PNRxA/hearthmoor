"""Riders, wagons and siege engines."""

import math
from dataclasses import replace

import palette as P
import units_heads as H
from units_people import (BROWN, DIRS, SANDY, Person, Pose, melee, outward, swoosh, sword, torso, upper)
from units_rig import Fig, glyphs

# --- horses ----------------------------------------------------------------------------------

HORSE = {
    "e": ["............w.w....",
          "...........hvvvw...",
          "..........hHvvEvw..",
          "..........hHvvvvvww",
          ".........hHvvvuuuvt",
          "..wwwwwwwHHvvvu....",
          ".wwvvvvvvvvvvvu....",
          ".wvvvvvvvvvvvuu....",
          ".vvvvvvvvvvvvu.....",
          ".uvvvvuuuvvvuu.....",
          "..uuuu....uuu......"],
    "s": ["..wvvvvu..",
          ".wvvvvvuu.",
          "wwvvvvvuut",
          "wvvvvvvuut",
          "vvvvvvvuut",
          ".vvuuuutt."],
    "head": ["w....u",
             "wvhHvu",
             ".vhHu.",
             "EvBBuE",
             "vvBvuu",
             ".vBvu.",
             ".vBvu.",
             "wwwwvv",
             "wEwvEv",
             ".vvuu."],
    "n": ["..wwvvvu..",
          ".wwvvvvuu.",
          "wwvvhHvvuu",
          "wvvvhHvvut",
          "vvvvhHvuut",
          ".vvuhHuut.",
          ".uuuhHutt.",
          "...hhHH...",
          "....hH....",
          "....h....."],
}

BARDED = {  # caparison in team colours, steel on the face
    "e": ["............O.N....",
          "...........3NNNM...",
          "..........34NNEMM..",
          "..........343NNMMMM",
          ".........34433MM.wt",
          "..4444444443332....",
          ".44333G3333G332....",
          ".433333333333322...",
          ".433G33333G33322...",
          ".333333233333322...",
          ".33.332.332.3322...",
          ".2...2...2...22...."],
    "s": ["..443333..",
          ".44333332.",
          "4433333322",
          "4G333333G2",
          "4333333322",
          "4433333322",
          "3.33..32.2"],
    "head": ["O....L",
             "ONYGML",
             ".NYGL.",
             "ENOMLE",
             "NNOMLL",
             ".NOML.",
             ".NOML.",
             "ONNMML",
             "NEMMEL",
             ".MMLL."],
    "n": ["..444333..",
          ".44333332.",
          "443BhB3332",
          "433BhH3332",
          "4GG3hH3GG2",
          "4333hH3322",
          "4333hH3322",
          "3.3BhHB2.2",
          "....hH....",
          "....h....."],
}

# Foot offsets (dx, lift) of the fore and hind pair through a canter.
FORE = [(-2, 0), (0, 2), (4, 1), (3, 0), (1, 0), (-1, 0)]
HIND = [(2, 0), (0, 0), (-3, 0), (-4, 1), (-1, 2), (2, 1)]
LOPE = [0, -1, -2, -1, 0, 0]


def _legs(fig, d, beat, light, dark, hoof):
    if d == "e":
        for hip, cyc in ((3, FORE), (-6, HIND)):
            for near in (0, 1):
                dx, lift = (0, 0) if beat is None else cyc[(beat + (0 if near else 5)) % 6]
                x0 = hip + (0 if near else (2 if hip > 0 else 3)) - (hip > 0)
                c = light if near else dark
                foot = -1 - lift
                for y in range(-4 + (LOPE[beat] if beat is not None else 0), foot + 1):
                    t = (y + 4) / 3
                    x = x0 + round(dx * max(0, min(1, t)))
                    fig.dot(x, y, hoof if y == foot else c)
                    fig.dot(x + 1, y, hoof if y == foot else c)
        return
    for side in (0, 1):
        lift = 0 if beat is None else ((0, 1, 2, 1, 0, 0), (1, 0, 0, 0, 1, 2))[side][beat]
        x = (-4, 2)[side]
        for y in range(-5, -lift):
            fig.rect(x, y, 2, 1, hoof if y == -1 - lift else (light if side == 0 else dark))
    # The far pair peeks through between them.
    fig.rect(-2, -4, 4, 2, dark)


def _tail(fig, beat, at=(-8, -8)):
    lift = 0 if beat is None else (0, 1, 2, 2, 1, 0)[beat]
    x, y = at
    pts = [(0, 0), (-1, 0), (-2, 1 - (lift > 1)), (-2, 2 - lift), (-3, 3 - lift), (-3, 4 - lift)]
    for i, (a, b) in enumerate(pts):
        fig.dot(x + a, y + b, "h")
        fig.dot(x + a, y + b + 1, "H" if i > 1 else "h")


def _stirrups(fig, p, bob):
    for x, c in ((-6, p.legs[0]), (5, p.legs[1])):
        leg = Fig(p.g)
        leg.rect(x, -10, 1, 4, c)
        leg.rect(x - (x < 0), -7, 2, 1, p.boots[0])
        leg.dot(x, -6, "G")
        fig.add(leg, P.INK, 0, bob)


def rider(p, art, d, pose, beat, coat, hoof):
    """A mounted figure. `beat` is None when standing."""
    fig = Fig(p.g)
    bob = LOPE[beat] if beat is not None else 0
    rows = art[d]
    up = upper(p, d, pose)
    light, dark = coat
    nod = 1 if pose.head[1] else 0
    if d == "e":
        _legs(fig, d, beat, light, dark, hoof)
        horse = Fig(p.g)
        _tail(horse, beat)
        horse.art(rows, -9, -14)
        fig.add(horse, None, 0, bob)
        fig.add(up, P.INK, -1 + pose.bx, -6 + bob + pose.by)
        leg = Fig(p.g)
        leg.art([p.legs[0] * 2 + ".", p.legs[0] * 2 + ".", p.legs[0] * 2 + ".", p.boots + p.boots[0]], -2, -9)
        fig.add(leg, P.INK_SOFT, 0, bob)
    elif d == "s":
        fig.add(up, None, pose.bx, -8 + bob + pose.by)
        _legs(fig, d, beat, light, dark, hoof)
        horse = Fig(p.g)
        horse.art(rows, -5, -10)
        fig.add(horse, P.INK, 0, bob)
        _stirrups(fig, p, bob)
        face = Fig(p.g)
        face.art(art["head"], -3, -12 + nod)
        fig.add(face, p.g["2"] if art is BARDED else p.g["t"], 0, bob)
    else:
        _legs(fig, d, beat, light, dark, hoof)
        horse = Fig(p.g)
        horse.art(rows, -5, -11)
        fig.add(horse, None, 0, bob)
        fig.add(up, P.INK, pose.bx, -7 + bob + pose.by)
        _stirrups(fig, p, bob)
    swoosh(fig, pose, pose.bx, -6 + bob + pose.by)
    return fig


def _saddle(poses):
    """Attack poses from the ground, without the lunges."""
    return [replace(q, bx=max(-1, min(1, q.bx)), by=min(q.by, 0)) for q in poses]


def lance_poses(d):
    if d == "e":
        return [Pose(r=(1, -5), l=(3, -5), angle=26.57, draw=0), Pose(bx=-1, r=(-1, -5), l=(3, -5), angle=0, draw=-3),
                Pose(bx=1, r=(3, -5), l=(3, -5), angle=0, draw=2), Pose(r=(2, -5), l=(3, -5), angle=0, draw=0)]
    if d == "s":
        return [Pose(r=(-5, -5), l=(3, -4), angle=-90, draw=-5), Pose(by=-1, r=(-5, -6), l=(3, -4), angle=-90, draw=-6),
                Pose(r=(-5, -3), l=(3, -4), angle=-90, draw=2), Pose(r=(-5, -4), l=(3, -4), angle=-90, draw=0)]
    return [Pose(r=(4, -5), l=(-4, -4), angle=90, draw=-2), Pose(r=(4, -4), l=(-4, -4), angle=90, draw=-4),
            Pose(by=-1, r=(4, -7), l=(-4, -4), angle=90, draw=4), Pose(r=(4, -5), l=(-4, -4), angle=90, draw=0)]


PLATE = torso(["NON3ML", "MN43LK", "yyGyyx", "N3322L"],
              [".NOML.", ".M43K.", ".yyG..", "N3322L"],
              ["NNNMML", "MN33LK", "yyyyyx", "N3322L"])
RIDER = torso(["343322", "343322", "yyGyyx", "z3322y"],
              [".4332.", ".4332.", ".yyG..", "z3322y"],
              ["333322", "333322", "yyyyyx", "z3322y"])


def lance(fig, x, y, pose, d):
    """Striped tournament lance with a pennon."""
    n = 13
    fig.ray(x, y, pose.angle, -4 + pose.draw, "zzzL" + "B3B3B3B3B"[:n - 4] + "NO")


STEEL_CAP = {d: [r.translate(str.maketrans("@Zzy", "ONML")) for r in rows] for d, rows in H.LEATHER.items()}


def cavalry():
    horseman = Person(glyphs(0, SANDY, P.WOOD[1:5]), STEEL_CAP, RIDER, legs="Ff", weapon=sword(7), sleeve="3", rest=45)
    horseman.g.update(zip("tuvw", P.WOOD[1:5]))
    horseman.g.update(h=P.INK_SOFT, H=P.WOOD[0])
    knight = Person(glyphs(0, BROWN, P.STONE[2:6]), H.GREAT, PLATE, legs="ML", boots="KJ", weapon=lance, sleeve="N", hand="L")
    knight.g.update(h=P.PLASTER[4], H=P.PLASTER[2])
    out = {}
    for name, p, art, coat, attack in (("horseman", horseman, HORSE, ("u", "t"), lambda d: _saddle(melee(d))),
                                       ("knight", knight, BARDED, ("v", "t"), lance_poses)):
        sheets = {}
        for d in DIRS:
            hand = (5, -4) if name == "knight" else (2, -5)
            r, l = {"s": ((-5, -5), (2, -4)), "e": (hand, (3, -5)), "n": ((4, -5), (-3, -4))}[d]
            ang = outward(d, p.rest)
            sheets[f"idle/{d}"] = [rider(p, art, d, Pose(r=r, l=l, angle=ang, head=(0, f // 2), beat=f), None, coat, "x")
                                   for f in range(4)]
            sheets[f"walk/{d}"] = [rider(p, art, d, Pose(r=r, l=l, angle=ang, beat=f), f, coat, "x") for f in range(6)]
            beats = (None, 1, 2, 3) if d == "e" else (None, 0, 1, 2)
            sheets[f"attack/{d}"] = [rider(p, art, d, q, b, coat, "x") for q, b in zip(attack(d), beats)]
        out[name] = sheets
    return out


# --- wheels ----------------------------------------------------------------------------------

def wheel(fig, cx, cy, r, turn, rim="z", spoke="y", hub="G"):
    """A spoked wheel seen from the side; `turn` in degrees."""
    for y in range(-r, r + 1):
        for x in range(-r, r + 1):
            q = math.hypot(x, y)
            if q < r + 0.4:
                lit = x + y < 0
                fig.dot(cx + x, cy + y, ("Z" if rim == "z" and lit else rim) if q > r - 0.8 else "#")
    for k in range(4):
        fig.line(cx, cy, cx + math.cos(math.radians(turn + 90 * k)) * (r - 1), cy + math.sin(math.radians(turn + 90 * k)) * (r - 1), spoke)
    fig.dot(cx, cy, hub)


def wheel_edge(fig, x, y, h, beat):
    """A wheel seen edge-on, treads rolling."""
    for j in range(h):
        c = "y" if (j + beat) % 3 == 0 else "z"
        fig.dot(x, y + j, "Z" if c == "z" else "z")
        fig.dot(x + 1, y + j, c)


# --- trade caravan ---------------------------------------------------------------------------

CANOPY_E = ["...4443333....",
            ".444B333B332..",
            "444B4333B3322.",
            "444B3333B33222",
            "443B3333B33222",
            "433B3333B33222",
            "333B3332B32222",
            "@ZZZZZZZZZZZZz",
            "zyyzyyyzyyyzyy"]
CANOPY_S = ["....4433....",
            "..44B33B33..",
            ".44B4333B32.",
            ".4B######B2.",
            "44########32",
            "43########32",
            "33########32",
            "33########22",
            "@ZZZZZZZZZZz",
            "zyyyyyyyyyyy"]
CANOPY_N = ["....4433....",
            "..44B33B33..",
            ".44B4333B32.",
            ".4B443333B2.",
            "444433333332",
            "443433323322",
            "43343#323322",
            "4334##o23222",
            "3334#oo23222",
            "@ZZZZZZZZZZz",
            "zyyzyyyyzyyy"]
DONKEY = {
    "e": [".......v.v.",
          ".......vwv.",
          "......hvvEv",
          "......hvvvw",
          "4333.hvvuww",
          "z@Zzwvvvu..",
          "zZZywvvvu..",
          "uuuuuuuu..."],
    "s": ["lk....kF",
          "lk....kF",
          "ll.hh.kF",
          ".lkhhkF.",
          ".lkkkkF.",
          ".k#kk#k.",
          "4lkkkkF2",
          "3.BBBb.2",
          "@.B##b.z",
          "Z.bBbn.y",
          "zkkFFFfy",
          ".kkFFff."],
}


def _donkey_legs(fig, d, x, beat):
    if d == "e":
        cyc = [(1, 0), (0, 0), (-1, 0), (-1, 1), (0, 1), (1, 1)]
        for hip in (0, 6):
            for near in (0, 1):
                dx, lift = (0, 0) if beat is None else cyc[(beat + near * 3 + hip // 2) % 6]
                fig.line(x + hip + (1 - near), -4, x + hip + dx + (1 - near), -1 - lift, "v" if near else "t")
                fig.dot(x + hip + dx + (1 - near), -1 - lift, "x")
    else:
        for side in (0, 1):
            lift = 0 if beat is None else (0, 0, 0, 1, 1, 0)[(beat + side * 3) % 6]
            fig.rect((-3, 1)[side], -3, 2, 3 - lift, "vu"[side])
            fig.rect((-3, 1)[side], -1 - lift, 2, 1, "x")


def caravan_frame(d, beat, nod=0):
    g = glyphs(0, (P.EARTH[0], P.EARTH[1], P.EARTH[2]), P.EARTH[1:5])
    g["w"] = P.PLASTER[3]
    fig = Fig(g)
    bob = 0 if beat is None else (0, -1, 0, 0, -1, 0)[beat]
    roll = 0 if beat is None else beat
    if d == "e":
        _donkey_legs(fig, d, 4, beat)
        fig.line(0, -5, 5, -5, "z")
        ass = Fig(g)
        ass.art(DONKEY["e"], 3, -11)
        fig.add(ass, None, 0, (0 if bob else nod))
        cart = Fig(g)
        cart.art(CANOPY_E, -13, -14)
        cart.art(["YW", "GY"], 1, -9)
        fig.add(cart, P.INK, 0, bob)
        for cx in (-10, -3):
            w = Fig(g)
            wheel(w, cx, -4, 3, roll * 15)
            fig.add(w, P.INK)
    elif d == "s":
        for x in (-7, 5):
            wheel_edge(fig, x, -11, 7, roll)
        fig.art(CANOPY_S, -6, -20 + bob)
        _donkey_legs(fig, d, 0, beat)
        ass = Fig(g)
        ass.art(DONKEY["s"], -4, -14)
        fig.add(ass, P.INK, 0, -bob + nod)
    else:
        for x in (-7, 5):
            wheel_edge(fig, x, -7, 7, -roll)
        cart = Fig(g)
        cart.art(CANOPY_N, -6, -15)
        fig.add(cart, P.INK, 0, bob)
        lamp = Fig(g)
        lamp.art(["G", "W", "G"], 3, -4)
        fig.add(lamp, P.INK, 0, bob)
        pole = Fig(g)
        pole.line(-4, -14, -4, -19, "Z")
        pole.art((["43.", "332", "2.."], [".43", "332", "2.."])[nod or roll % 2], -3, -19)
        fig.add(pole, None, 0, bob)
    return fig


def caravan():
    out = {}
    for d in DIRS:
        out[f"idle/{d}"] = [caravan_frame(d, None, n) for n in (0, 0, 1, 1)]
        out[f"walk/{d}"] = [caravan_frame(d, b) for b in range(6)]
        out[f"attack/{d}"] = [caravan_frame(d, None, n) for n in (0, 1, 1, 0)]   # it only balks
    return out


# --- siege engines ---------------------------------------------------------------------------

BOULDER = [".NM.", "NMML", "MMLK", ".LK."]


def catapult_frame(d, arm, loaded, roll=0, bob=0, flag=0, kick=0):
    """`arm` is the angle of the throwing arm: 160 is cocked, 80 rests against the crossbar."""
    fig = Fig()
    pennon = [["3.", "433", "332"], ["33", "443", ".32"], [".3", "343", "33."]][flag % 3]
    if d == "e":
        fig.line(-11, -6, 10, -6, "Z")
        fig.line(-11, -5, 10, -5, "z")
        fig.line(-11, -4, 10, -4, "y")
        # A-frame with a padded crossbar.
        frame = Fig()
        for i in (0, 1):
            frame.line(-3 + i, -7, 2 + i, -15, "zZ"[i])
            frame.line(7 + i, -7, 3 + i, -15, "yz"[i])
        frame.art(["343", "332", ".2."], 2, -17)
        beam = Fig()
        a = math.radians(arm)
        px, py = -3, -7
        ex, ey = px + math.cos(a) * 11, py - math.sin(a) * 11
        beam.line(px, py, ex, ey, "Z")
        beam.line(px, py + 1, ex, ey + 1, "z")
        cup = Fig()
        cup.rect(ex - 2, ey, 4, 2, "y")
        cup.rect(ex - 2, ey, 1, 1, "Z")
        if loaded:
            cup.art(BOULDER, round(ex) - 2, round(ey) - 4)
        beam.add(cup, P.INK)
        fig.add(beam, P.INK, 0, bob)
        fig.add(frame, P.INK, 0, bob)
        rope = Fig()
        rope.art(["DCc", "dDC", "DCc"], -5, -8)
        fig.add(rope, P.INK, 0, bob)
        mast = Fig()
        mast.line(9, -7, 9, -14, "Z")
        mast.art(pennon, 10, -14)
        fig.add(mast, None, 0, bob)
        for cx in (-8, 7):
            w = Fig()
            wheel(w, cx, -4, 3, roll * 15)
            fig.add(w, P.INK)
        return fig.moved(kick, 0)

    up = math.sin(math.radians(arm))        # how upright the arm is
    front = d == "s"
    for x in (-8, 6):
        wheel_edge(fig, x, -7, 6, roll if front else -roll)
        wheel_edge(fig, x, -13, 5, roll if front else -roll)
    base = Fig()
    base.rect(-6, -13, 2, 11, "Z")
    base.rect(4, -13, 2, 11, "z")
    base.rect(-6, -3, 12, 2, "Z")
    base.rect(-6, -2, 12, 1, "z")
    base.art(["3432", "3322"], -2, -3)
    fig.add(base, P.INK)
    tower = Fig()
    top = -16
    tower.rect(-6, top, 2, 9, "Z")
    tower.rect(4, top, 2, 9, "z")
    tower.rect(-6, top + 1, 12, 2, "z")
    tower.rect(-4, top + 1, 8, 1, "4")
    tower.rect(-4, top + 2, 8, 1, "3")
    beam = Fig()
    if up > 0.8:
        y1 = top - 4
        beam.rect(-1, y1, 2, -8 - y1, "Z")
        beam.rect(0, y1, 1, -8 - y1, "z")
        beam.rect(-2, y1 - 1, 4, 3, "y")
        beam.rect(-1, y1 - 1, 2, 2, "z")
    else:
        y1 = -11 if front else -7
        beam.rect(-1, min(y1, -10), 2, 4, "Z")
        beam.rect(0, min(y1, -10), 1, 4, "z")
        beam.rect(-3, y1 + 1, 6, 2, "y")
        if loaded:
            beam.art([".NNM.", "NNMML", "NMMLK", ".MLK."], -2, y1 - 2)
    rope = Fig()
    rope.art(["dDCDDCDc", "DCcCDCcc"], -4, -6 if front else -8)
    for part in ((beam, tower, rope) if front else (tower, rope, beam)):
        fig.add(part, P.INK, 0, bob)
    mast = Fig()
    mast.line(5, top, 5, top - 4, "Z")
    mast.art(pennon, 6, top - 4)
    fig.add(mast, None, 0, bob)
    return fig.moved(0, -kick if front else kick)


def catapult():
    out = {}
    for d in DIRS:
        out[f"idle/{d}"] = [catapult_frame(d, 160, True, flag=f) for f in range(3)]
        out[f"walk/{d}"] = [catapult_frame(d, 160, True, roll=f, bob=-(f % 3 == 1), flag=f) for f in range(6)]
        out[f"attack/{d}"] = [catapult_frame(d, a, load, flag=f, kick=k)
                              for f, (a, load, k) in enumerate(((160, True, 0), (170, True, -1), (75, False, 1), (90, False, 0)))]
    return out


FLASH = [["..W..", ".WOW.", "WOOOW", ".WOW.", "..W.."], ["Y..W..Y", ".WWOWW.", ".WOOOW.", "WOOOOOW", ".WOOOW.", ".WWOWW.", "Y..W..Y"]]
PUFF = ["..NNN..", ".NOONM.", "NOONNNM", ".NNNMM.", "..NM..."]


def cannon_frame(d, roll=0, bob=0, recoil=0, fire=None, flag=0):
    """`fire` is None, 'fuse', 'flash' or 'smoke'."""
    fig = Fig()
    if d == "e":
        # Trail, painted team cheek, then the bombard itself.
        fig.line(-10, -2, 0, -6, "Z")
        fig.line(-10, -1, 0, -5, "z")
        fig.line(-9, -1, 1, -4, "y")
        fig.art(["KL", "JK"], -12, -3)
        gun = Fig()
        gun.art(["..LL....343..........",
                 ".LMNGLNNN343NNNNYG...",
                 "JKLMGLMMM343MMMMYGN..",
                 "JJKLgKLLL332LLLLGgM#.",
                 ".JJKgKKKK332KKKKGgL#.",
                 "...JgJJJJ221JJJJggK.."], -8, -12)
        fig.add(gun, P.INK, recoil, bob)
        cheek = Fig()
        cheek.art(["44333332", ".3333322", "..33322."], -5, -7)
        fig.add(cheek, P.INK, 0, bob)
        w = Fig()
        wheel(w, 0, -5, 4, roll * 15)
        fig.add(w, P.INK)
        if fire == "fuse":
            fig.glow(-5, -14, "W"), fig.glow(-6, -15, "Y"), fig.glow(-4, -15, "O"), fig.glow(-5, -16, "G")
        if fire == "flash":
            for j, row in enumerate(FLASH[1]):
                for i, c in enumerate(row):
                    if c != ".":
                        fig.glow(11 + i + recoil, -13 + j, c)
        if fire == "smoke":
            for j, row in enumerate(PUFF):
                for i, c in enumerate(row):
                    if c != ".":
                        fig.glow(12 + i, -14 + j, c)
            for x, y in ((20, -13), (21, -11), (19, -15)):
                fig.glow(x, y, "N")
        return fig.moved(recoil, 0)

    front = d == "s"
    for x in (-9, 7):
        w = Fig()
        wheel_edge(w, x, -10, 10, roll if front else -roll)
        fig.add(w)
    fig.rect(-7, -6, 14, 2, "z")
    fig.rect(-7, -6, 14, 1, "Z")
    if front:
        body = Fig()
        body.art(["4333332", "3333322", ".33322."], -4, -6)
        fig.add(body, P.INK, 0, bob)
        gun = Fig()
        gun.art(["..LMML..",
                 "..MNML..",
                 ".GYYYGg.",
                 "GYNNMLGg",
                 "YNJ##JLg",
                 "GMJ###Kg",
                 "GLJ##JKg",
                 "gGKKKKgg",
                 ".gggggg."], -4, -13)
        fig.add(gun, P.INK, 0, bob + recoil)
        mx, my = 0, -8
    else:
        gun = Fig()
        gun.art(["..GYGg..",
                 "..NMML..",
                 "..4332..",
                 "..3322..",
                 ".NNMMLK.",
                 ".NMMLLK.",
                 ".GYYGGg.",
                 ".MMLLKK.",
                 "..LLKK..",
                 "...MK..."], -4, -18)
        fig.add(gun, P.INK, 0, bob - recoil)
        trail = Fig()
        trail.art(["443332", "433322", ".Zzy..", ".Zzy..", ".Zzy..", ".KLK.."], -3, -7)
        fig.add(trail, P.INK, 0, bob)
        mx, my = 0, -21
    if fire == "fuse":
        for x, y, c in ((0, -15, "W"), (1, -16, "Y"), (-1, -16, "O"), (0, -17, "G")):
            fig.glow(x, y + (0 if front else 5), c)
    if fire == "flash":
        for j, row in enumerate(FLASH[1]):
            for i, c in enumerate(row):
                if c != ".":
                    fig.glow(mx - 3 + i, my - 3 + j + recoil * (1 if front else -1), c)
    if fire == "smoke":
        for j, row in enumerate(PUFF):
            for i, c in enumerate(row):
                if c != ".":
                    fig.glow(mx - 3 + i, my - 2 + j + (4 if front else -2), c)
    return fig.moved(0, recoil if front else -recoil)


def cannon():
    out = {}
    for d in DIRS:
        out[f"idle/{d}"] = [cannon_frame(d) for _ in range(2)]
        out[f"walk/{d}"] = [cannon_frame(d, roll=f, bob=-(f % 3 == 1)) for f in range(6)]
        out[f"attack/{d}"] = [cannon_frame(d, fire="fuse"), cannon_frame(d, fire="flash", recoil=-1, roll=-1),
                              cannon_frame(d, fire="smoke", recoil=-2, roll=-2), cannon_frame(d, recoil=-1, roll=-1)]
    return out


def mounts():
    return {**cavalry(), "caravan": caravan(), "catapult": catapult(), "cannon": cannon()}
