"""People on foot: poses, bodies, weapons and the fifteen unit designs plus villagers."""

import math
from dataclasses import dataclass, field, replace

import palette as P
import units_heads as H
from units_rig import Fig, glyphs

DIRS = ("s", "e", "n")


@dataclass
class Pose:
    """Offsets of one animation frame. Hands are relative to the body, which itself moves by (bx, by)."""
    bx: int = 0
    by: int = 0
    head: tuple = (0, 0)
    feet: tuple = ((0, 0), (0, 0))      # (dx, lift) for the near/left and far/right foot
    r: tuple = (0, 0)                   # weapon hand
    l: tuple = (0, 0)                   # other hand
    angle: float = 90
    draw: float = 0                     # how far a bow is drawn, whether a tool is loaded...
    arcs: tuple = ()                    # swooshes: (x, y, radius, from, to)
    beat: int = 0                       # frame number, for flutter


@dataclass
class Person:
    g: dict
    head: dict
    torso: dict
    legs: str = "yx"                    # trousers light/dark
    boots: str = "xx"
    sleeve: str = "v"
    hand: str = "r"
    weapon: object = None               # fn(fig, x, y, pose, dir)
    shield: object = None               # fn(dir) -> Fig, drawn at the off hand
    rest: float = 90                    # carrying angle of the weapon, leaning outward
    hold: dict = field(default_factory=dict)    # per direction nudges of the resting weapon hand
    hold_l: dict = field(default_factory=dict)  # and of the off hand
    back_over: bool = False             # draw `back` over the head when seen from behind
    back: object = None                 # fn(fig, dir, pose): cape, quiver, pack
    skirt: bool = False                 # long dress: hides the legs
    big: int = 0                        # 1 for the warlord's heavier build, -1 for children


# --- poses -----------------------------------------------------------------------------------

REST = {"s": ((-5, -4), (3, -4)), "e": ((2, -4), (2, -5)), "n": ((4, -4), (-4, -4))}
BOB = (0, -1, 0, 0, -1, 0)


def outward(d, angle):
    """Weapons lean away from the body: mirrored when the weapon hand is on the left of the screen."""
    return 180 - angle if d == "s" else angle


def idle(d, angle=90):
    r, l = REST[d]
    out = []
    for f in range(4):
        sink = 1 if f in (2, 3) else 0
        out.append(Pose(r=(r[0], r[1]), l=(l[0], l[1]), head=(0, sink), angle=angle, beat=f))
    return out


def walk_feet(d):
    if d == "e":
        cyc = [(2, 0), (0, 0), (-1, 0), (-3, 1), (-1, 1), (1, 1)]
        return [(cyc[f], cyc[(f + 3) % 6]) for f in range(6)]
    a, b = (0, 0), (0, 1)
    return [(a, b), (a, b), (a, a), (b, a), (b, a), (a, a)]


def walk(d, angle=90, swing=1):
    r, l = REST[d]
    out = []
    for f, feet in enumerate(walk_feet(d)):
        s = (1, 1, 0, -1, -1, 0)[f] * swing
        if d == "e":
            rr, ll = (r[0] - s, r[1]), (l[0] + s, l[1])
        else:
            rr, ll = (r[0], r[1] - (s > 0)), (l[0], l[1] - (s < 0))
        out.append(Pose(by=BOB[f], feet=feet, r=rr, l=ll, angle=angle, beat=f))
    return out


def melee(d):
    """Raise, coil, cleave, follow through."""
    if d == "s":
        return [Pose(r=(-5, -7), l=(3, -4), angle=135),
                Pose(by=-1, r=(-5, -11), l=(3, -5), angle=115),
                Pose(by=1, r=(-1, -2), l=(4, -5), angle=-75, feet=((0, 0), (0, 1)),
                     arcs=((-1, -4, 9, 190, 262),)),
                Pose(by=1, r=(2, -3), l=(4, -5), angle=-40, feet=((0, 0), (0, 1)))]
    if d == "n":
        return [Pose(r=(4, -6), l=(-4, -4), angle=70),
                Pose(by=1, r=(5, -7), l=(-4, -4), angle=10),
                Pose(by=-1, r=(3, -10), l=(-5, -5), angle=100, arcs=((0, -8, 11, 5, 80),)),
                Pose(by=-1, r=(-1, -11), l=(-5, -5), angle=140)]
    return [Pose(bx=-1, r=(-2, -7), l=(2, -5), angle=110, feet=((-1, 0), (1, 0))),
            Pose(bx=-1, r=(-3, -9), l=(3, -6), angle=150, feet=((-1, 0), (1, 1))),
            Pose(bx=2, by=1, r=(4, -5), l=(-2, -4), angle=-10, feet=((3, 0), (-2, 0)),
                 arcs=((0, -6, 11, 75, 5),)),
            Pose(bx=1, by=1, r=(3, -3), l=(-1, -4), angle=-45, feet=((3, 0), (-2, 0)))]


def thrust(d):
    """Level the spear, pull back, drive it forward."""
    if d == "s":
        return [Pose(r=(-4, -6), l=(3, -4), angle=-90, draw=-2),
                Pose(by=-1, r=(-4, -7), l=(3, -4), angle=-90, draw=-4),
                Pose(by=1, r=(-4, -3), l=(3, -5), angle=-90, draw=2, feet=((0, 0), (0, 1))),
                Pose(by=0, r=(-4, -4), l=(3, -4), angle=-90, draw=0)]
    if d == "n":
        return [Pose(r=(4, -5), l=(-4, -4), angle=90, draw=-2),
                Pose(by=1, r=(4, -4), l=(-4, -4), angle=90, draw=-4),
                Pose(by=-1, r=(4, -7), l=(-4, -5), angle=90, draw=5, feet=((0, 1), (0, 0))),
                Pose(r=(4, -6), l=(-4, -4), angle=90, draw=1)]
    return [Pose(bx=-1, r=(0, -5), l=(3, -5), angle=0, draw=-1, feet=((-1, 0), (1, 0))),
            Pose(bx=-2, r=(-2, -5), l=(3, -5), angle=0, draw=-2, feet=((-2, 0), (1, 0))),
            Pose(bx=2, by=1, r=(4, -5), l=(3, -4), angle=0, draw=2, feet=((3, 0), (-3, 0))),
            Pose(bx=1, r=(2, -5), l=(3, -4), angle=0, draw=0, feet=((2, 0), (-2, 0)))]


def shoot(d):
    """Nock, draw to the cheek, loose, lower."""
    if d == "s":
        r, l = [(-2, -5), (-1, -6), (-3, -6), (-4, -5)], (0, -2)
        return [Pose(r=r[f], l=l, draw=(1, 3, 0, 0)[f], angle=-90, beat=f, by=(0, -1, 0, 0)[f]) for f in range(4)]
    if d == "n":
        r, l = [(3, -6), (4, -6), (5, -7), (4, -5)], (0, -17)
        return [Pose(r=r[f], l=l, draw=(1, 3, 0, 0)[f], angle=90, beat=f, by=(0, 1, 0, 0)[f]) for f in range(4)]
    r, l = [(3, -6), (0, -6), (-3, -7), (-1, -5)], (7, -6)
    return [Pose(bx=(0, -1, -1, 0)[f], r=r[f], l=l, draw=(1, 4, 0, 0)[f], angle=0, beat=f,
                 feet=((-2, 0), (1, 0))) for f in range(4)]


# --- weapons and gear ------------------------------------------------------------------------

def sword(length=6, blade="NO", guard="G"):
    def paint(fig, x, y, pose, d):
        fig.ray(x, y, pose.angle, 1, guard + blade[0] * (length - 1) + blade[1])
        side = pose.angle + 90
        fig.ray(x, y, pose.angle, -1, "g")
        gx, gy = _step(pose.angle)
        fig.ray(x + gx, y + gy, side, -1, "G.G")
    return paint


def _step(angle):
    """The neighbouring pixel in a direction."""
    a = math.radians(angle)
    dx, dy = math.cos(a), -math.sin(a)
    k = 1 / max(abs(dx), abs(dy))
    return round(dx * k), round(dy * k)


def spear(front=9, back=5, tip="NO", tassel=None):
    def paint(fig, x, y, pose, d):
        shaft = "z" * back + "Z" * (front - 1)
        if tassel:
            shaft = shaft[:-1] + tassel
        fig.ray(x, y, pose.angle, -back + pose.draw, shaft + tip[0] + tip[0] + tip[1])
        # A leaf-shaped blade: one extra pixel each side of its base.
        k = front - 1 + pose.draw
        sx, sy = _step(pose.angle)
        px, py = _step(pose.angle + 90)
        fig.dot(x + sx * k - px, y + sy * k - py, "L")
        fig.dot(x + sx * k + px, y + sy * k + py, "O")
    return paint


def club(fig, x, y, pose, d):
    fig.ray(x, y, pose.angle, -1, "yzzZ")
    fig.ray(x, y, pose.angle, 3, "ZZ@")
    sx, sy = _step(pose.angle + 90)
    fx, fy = _step(pose.angle)
    for i, c in ((3, "z"), (4, "z"), (5, "z")):
        fig.dot(x + fx * i - sx, y + fy * i - sy, c)


def axe(length=5, big=False):
    def paint(fig, x, y, pose, d):
        fig.ray(x, y, pose.angle, -2 if big else -1, "y" + "z" * (length + 1 + big) + "Z")
        fx, fy = _step(pose.angle)
        side = -1 if (d == "e" or (pose.angle < 0)) else 1
        if d == "n":
            side = -1
        sx, sy = _step(pose.angle + 90 * side)
        head = ((0, 1, "M"), (0, 2, "O"), (-1, 1, "L"), (-1, 2, "N"), (1, 2, "O"))
        if big:
            head = ((0, 1, "L"), (-1, 1, "L"), (1, 1, "M"), (0, 2, "M"), (-1, 2, "M"), (1, 2, "N"),
                    (-2, 3, "N"), (-1, 3, "N"), (0, 3, "O"), (1, 3, "O"), (2, 3, "O"), (0, -1, "L"), (0, -2, "N"))
        at = length - 1 - (1 if big else 0)
        for along, out, c in head:
            fig.dot(x + fx * (at + along) + sx * out, y + fy * (at + along) + sy * out, c)
    return paint


BOW = {  # (forward, across) from the grip, plus colour
    0: [(0, 0, "Z"), (0, 1, "z"), (0, -1, "@"), (-1, 2, "z"), (-1, -2, "Z"), (-1, 3, "z"), (-1, -3, "Z"),
        (-2, 4, "y"), (-2, -4, "z")],
    1: [(0, 0, "Z"), (0, 1, "z"), (0, -1, "@"), (-1, 2, "z"), (-1, -2, "Z"), (-2, 3, "z"), (-2, -3, "Z"),
        (-3, 4, "y"), (-3, -4, "z")],
}


def orient(d, fwd, across):
    """Local weapon axes to screen for a weapon aimed along `d`."""
    return {"e": (fwd, across), "w": (-fwd, across), "s": (across, fwd), "n": (across, -fwd)}[d]


def bow(fig, x, y, pose, d):
    """Held in the off hand at (x, y)."""
    aim = d if pose.angle not in (45, 135) else ("w" if d == "n" else "e")
    bent = pose.draw >= 3
    for fwd, across, c in BOW[1 if bent else 0]:
        dx, dy = orient(aim, fwd, across)
        fig.dot(x + dx, y + dy, c)
    tail = -3 if bent else -2
    nock = tail - (pose.draw if bent else 0)
    for across in range(-3, 4):
        k = 1 - abs(across) / 4
        fwd = tail + (nock - tail) * k
        dx, dy = orient(aim, fwd, across)
        if (round(x + dx), round(y + dy)) not in fig.px or pose.draw:
            fig.dot(x + dx, y + dy, "b" if bent else "n")
    if pose.draw:
        for fwd in range(round(nock), 4):
            dx, dy = orient(aim, fwd, 0)
            fig.dot(x + dx, y + dy, "O" if fwd >= 2 else "@")


def crossbow(fig, x, y, pose, d):
    aim = d
    for fwd in range(-3, 4):
        dx, dy = orient(aim, fwd, 0)
        fig.dot(x + dx, y + dy, "z" if fwd < 0 else "Z")
    span = [(3, 0, "N"), (3, 1, "M"), (3, -1, "N"), (2, 2, "M"), (2, -2, "N"), (1, 3, "L"), (1, -3, "M")]
    for fwd, across, c in span:
        dx, dy = orient(aim, fwd, across)
        fig.dot(x + dx, y + dy, c)
    if pose.draw:
        for fwd in range(0, 5):
            dx, dy = orient(aim, fwd, 0)
            fig.dot(x + dx, y + dy, "O" if fwd > 3 else "@")


def staff(fig, x, y, pose, d):
    fig.ray(x, y, pose.angle, -3, "zzzZZZZZ@")


def _shield(rows, w):
    def make(g):
        f = Fig(g)
        f.art(rows, -(w // 2), -(len(rows) // 2))
        return f
    return make


ROUND_SHIELD = {"s": _shield([".NN3.", "N3432", "34G32", "33322", ".222."], 5),
                "e": _shield([".N3.", "N432", "3G32", "3322", ".22."], 4),
                "n": _shield([".zz.", "zZZy", "zZZy", "zZZy", ".yy."], 4)}
KITE_SHIELD = {"s": _shield(["N433N", "34332", "4GGG2", "33G32", ".332.", "..2.."], 5),
               "e": _shield(["N43M", "3432", "GGG2", "3G32", ".32.", ".2.."], 4),
               "n": _shield(["zZZy", "zZZy", "zZZy", ".zy.", ".zy."], 4)}
PLANK_SHIELD = {"s": _shield([".zZ$.", "z%%Zy", "Z%B$y", "zZ%zy", ".zyy."], 5),
                "e": _shield([".zZ.", "z%Zy", "Z%$y", "zZzy", ".zy."], 4),
                "n": _shield([".zz.", "zZZy", "zZZy", "zZZy", ".yy."], 4)}


def quiver(fig, d, pose):
    if d == "n":
        fig.art(["..4.O", ".4B4B", ".zZz.", "zZz..", "zy..."], -1, -8)
    elif d == "e":
        fig.art(["4O.", "B4.", "zZ.", ".zy"], -5, -8)
    else:
        fig.art(["4O", "B4"], 4, -8)


def ragged_quiver(fig, d, pose):
    if d == "n":
        fig.art(["..n.B", ".BnBn", ".kFk.", "kFf..", "Ff..."], -1, -8)
    elif d == "e":
        fig.art(["nB.", "Bn.", "kF.", ".Ff"], -5, -8)


def pack(fig, d, pose):
    """Settler's bundle with a team-coloured bedroll."""
    if d == "n":
        fig.art([".34332.", "2343321", ".zZZZy.", "zZ@ZZzy", "zZZZZzy", ".zzzyy."], -4, -8)
    elif d == "e":
        fig.art([".332", "3433", "zZZ2", "zZZz", "zZzy", ".yy."], -6, -8)
    else:
        fig.art(["343.", "232."], 3, -8)
        fig.art([".43", ".32"], -6, -8)


def cloak(light, dark, clasp="G", length=6):
    def paint(fig, d, pose):
        sway = (0, 0, 1, 1, 0, 0)[pose.beat % 6]
        if d == "n":
            for j in range(length):
                half = 3 + (j > 1) + (j > 3)
                for i in range(-half, half):
                    c = light if (i + j // 3) % 3 else dark
                    fig.dot(i + (sway if j == length - 1 else 0), -7 + j, dark if i >= half - 2 else c)
        elif d == "e":
            for j in range(length):
                wide = 2 + (j + 1) // 2
                for i in range(wide):
                    fig.dot(-2 - i - (sway if j > 2 else 0), -7 + j, dark if i < 1 or (i + j) % 4 == 0 else light)
        else:
            for j in range(length):
                half = 4 + (j > 2)
                for i in (-half, half - 1):
                    fig.dot(i, -6 + j, light if i < 0 else dark)
    return paint


# --- body ------------------------------------------------------------------------------------

def _leg(fig, hip_x, hip_y, foot_x, foot_y, trouser, boot, toe=0):
    n = foot_y - hip_y
    for j in range(n + 1):
        x = round(hip_x + (foot_x - hip_x) * (j / n if n else 1))
        c = boot if j == n else trouser
        fig.dot(x, hip_y + j, c)
        fig.dot(x + 1, hip_y + j, c)
    if toe:
        fig.dot(foot_x + 1 + toe, foot_y, boot)


def _arm(fig, sx, sy, hx, hy, sleeve, hand):
    arm = Fig(fig.g)
    arm.line(sx, sy, hx, hy, sleeve)
    arm.dot(hx, hy, hand)
    fig.add(arm)


def figure(p, d, pose):
    """Assemble one frame of somebody on foot."""
    g, b = p.g, p.big
    fig = Fig(g)
    hip = -3 - b
    light, dark = p.legs
    if not p.skirt:
        for side in ((1, 0) if d == "e" else (0, 1)):
            dx, lift = pose.feet[side]
            t, bt = (light, p.boots[0]) if side == 0 else (dark, p.boots[1])
            x = (-1 if d == "e" else (-3 - b, 1 + b)[side])
            _leg(fig, x + pose.bx, hip + min(pose.by, 0), x + dx, -1 - lift, t, bt, 1 if d == "e" else 0)
            if b and d != "e":
                fig.rect(x + (2 if side == 0 else -1), hip + pose.by, 1, 2, t)
    else:
        for side in (0, 1):
            dx, lift = pose.feet[side]
            if d == "e":
                fig.rect(-1 + round(dx * 0.7), -1 - lift, 3, 1, p.boots[side])
            else:
                fig.rect((-2, 0)[side], -1 - lift, 2, 1, p.boots[side])

    fig.add(upper(p, d, pose), None, pose.bx, pose.by)
    swoosh(fig, pose, pose.bx, pose.by)
    return fig


def swoosh(fig, pose, dx, dy):
    for (x, y, rad, a0, a1) in pose.arcs:
        fig.arc(x + dx, y + dy, rad, a0, a1, "MNNOO")
        fig.arc(x + dx, y + dy, rad - 1, a0 + (a1 - a0) * 0.6, a1 - (a1 - a0) * 0.12, "NO")


def upper(p, d, pose):
    """Everything above the hips, in body space."""
    g, b = p.g, p.big
    up = Fig(g)
    hip = -3 - b
    r, l = pose.r, pose.l
    rs = {"s": (-4 - b, -6 - b), "e": (-1, -6 - b), "n": (3 + b, -6 - b)}[d]
    ls = {"s": (3 + b, -6 - b), "e": (1, -6 - b), "n": (-4 - b, -6 - b)}[d]
    two_handed = p.weapon in (bow, crossbow)

    def weapon_arm():
        if not two_handed and p.weapon:
            w = Fig(g)
            p.weapon(w, r[0], r[1], pose, d)
            up.add(w.solid())
        _arm(up, *rs, *r, p.sleeve, p.hand)

    def off_arm():
        if two_handed:
            w = Fig(g)
            p.weapon(w, l[0], l[1], pose, d)
            up.add(w, P.INK if d != "n" else None)
        _arm(up, *ls, *l, p.sleeve, p.hand)
        if p.shield:
            up.add(p.shield[d](g), P.INK, l[0] + (1 if d != "n" else 0), l[1] + 1)

    torso = Fig(g)
    rows = p.torso[d]
    torso.art(rows, -(len(rows[0]) // 2), hip - len(rows) + 1 + (1 if p.skirt else 0))
    head = Fig(g)
    hr = p.head[d]
    w = max(map(len, hr))
    hx = -(w // 2) if d != "e" or w != 9 else -4
    head.art(hr, hx, -6 - b - len(hr))

    if d == "s":
        if p.back:
            p.back(up, d, pose)
        up.add(torso)
        if not two_handed:
            off_arm()
        up.add(head, None, *pose.head)
        if two_handed:
            off_arm()
        weapon_arm()
    elif d == "n":
        weapon_arm()
        off_arm()
        up.add(torso)
        if p.back and not p.back_over:
            p.back(up, d, pose)
        up.add(head, None, *pose.head)
        if p.back and p.back_over:
            gear = Fig(g)
            p.back(gear, d, pose)
            up.add(gear, P.INK)
    else:
        if not two_handed:
            off_arm()
        if p.back:
            p.back(up, d, pose)
        up.add(torso)
        up.add(head, None, *pose.head)
        if two_handed:
            off_arm()
        weapon_arm()
    return up


# --- torsos: six wide, four tall -------------------------------------------------------------

def torso(s, e, n):
    return {"s": s, "e": e, "n": n}


TABARD = torso(["v3432u", "v3432u", "yyGyyx", "u3322t"],
               ["v4332u", "v4332u", "yyyyGx", "u3322t"],
               ["v3332u", "v3322u", "yyyyyx", "u3322t"])
TUNIC = torso(["wvvvuu", "wvvvuu", "yyGyyx", "vvvuut"],
              [".wvvu.", ".wvvu.", ".yyyG.", "wvvuut"],
              ["wvvvuu", "wvvvuu", "yyyyyx", "vvvuut"])
SCARF = torso(["343322", "wv3vuu", "yyGyyx", "vvvuut"],
              [".34332", ".wvv3.", ".yyyG.", "wvvuut"],
              ["334322", "wvvvuu", "yyyyyx", "vvvuut"])
SASH = torso(["w4vvuu", "wv43uu", "yyG32x", "vvvu2t"],
             [".wv4u.", ".w43u.", ".32yG.", "wvvuut"],
             ["wvv4uu", "wv43uu", "y32yyx", "vvvuut"])
MAIL = torso(["M3432L", "L3432K", "yyGyyx", "M3322K"],
             [".M432L", ".L432K", ".yyyG.", "M3322K"],
             ["M3332L", "L3322K", "yyyyyx", "M3322K"])
BRONZE = torso(["GWYYGg", "34YG32", "yyyyyx", "G3g3g2"],
               [".WYYG.", ".YYGg.", ".yyyy.", "G3g3g2"],
               ["GYYYGg", "3YGG22", "yyyyyx", "G3g3g2"])
FURS = torso(["kFkFkf", "%Fk$F!", "yyByyx", "%$k$F!"],
             [".kFkF.", ".%Fk$.", ".yyyB.", "%$kF$!"],
             ["kFkFkf", "FkFkFf", "yyyyyx", "%$%$$!"])


WAR_PLATE = torso(["kFKMMKFk", "Fk%LL%Ff", "f%%BB%$f", "yyyGGyyx", "%$k%$F$!"],
                  [".kFkMK.", ".Fk%LK.", ".f%%B$.", ".yyyyG.", "%$k%$F!"],
                  ["kFkFkFkf"] * 2 + ["%%%%%$$$"] * 3)


def cape(fig, d, pose):
    """The warlord's blood red cape, ragged at the hem."""
    sway = (0, 0, 1, 1, 0, -1)[pose.beat % 6]
    hem = pose.beat % 2
    if d == "n":
        for j in range(9):
            half = 4 + (j > 2) + (j > 5)
            for i in range(-half, half):
                if j == 8 and (i + hem) % 3 == 0:
                    continue
                fold = (i + (sway if j > 4 else 0)) % 4
                fig.dot(i + (sway if j > 6 else 0), -9 + j, "$" if fold == 0 or i >= half - 2 else "&" if fold == 1 and j < 5 else "%")
        fig.art(["kFkFkFkFf", ".FkFkFkf."], -5, -9)
    elif d == "e":
        for j in range(9):
            wide = 3 + (j + 1) // 2
            for i in range(wide):
                if j == 8 and (i + hem) % 3 == 0:
                    continue
                fig.dot(-2 - i - (sway if j > 3 else 0), -9 + j, "$" if i < 2 or (i + j) % 4 == 0 else "%")
    else:
        for j in range(9):
            half = 6 + (j > 4)
            for i in (0, 1):
                fig.dot(-half + i, -8 + j, "%$"[i])
                fig.dot(half - 1 - i, -8 + j, "$!"[i])


# --- the cast --------------------------------------------------------------------------------

BROWN = [P.WOOD[0], P.HAIR[1], P.WOOD[2]]
BLACK = [P.INK, P.HAIR[0], P.INK_SOFT]
SANDY = [P.WOOD[2], P.HAIR[2], P.WOOD[4]]
BLOND = [P.GOLD[2], P.HAIR[3], P.GOLD[4]]
RED = [P.ROOF_RED[1], P.HAIR[4], P.ROOF_RED[3]]
GREY = [P.STONE[3], P.HAIR[5], P.METAL[5]]

LEATHERY = [P.WOOD[0], P.WOOD[1], P.WOOD[2], P.WOOD[3]]
LINEN = [P.PLASTER[0], P.PLASTER[1], P.PLASTER[2], P.PLASTER[3]]


BOW_ARM = {"s": (3, 0), "e": (5, 1), "n": (-3, 0)}


def cast():
    return {
        "settler": Person(glyphs(0, BROWN, P.EARTH[1:5]), H.STRAW, SCARF, weapon=staff, back=pack, sleeve="w"),
        "scout": Person(glyphs(1, BROWN, P.FOLIAGE[1:5]), H.FEATHER_CAP, SCARF, legs="Ff", weapon=sword(4, "NO"), rest=45,
                        back=cloak("u", "t", length=5), sleeve="w"),
        "militia": Person(glyphs(0, SANDY, LINEN), H.HEADBAND, SASH, weapon=club, rest=45, sleeve="w", legs="Ff"),
        "spearman": Person(glyphs(1, BLACK, P.GOLD[1:5]), H.CREST, BRONZE, legs="rq", weapon=spear(12, 4), hold={"e": (3, 0)},
                           shield=ROUND_SHIELD, sleeve="s"),
        "swordsman": Person(glyphs(0, BROWN, P.METAL[1:5]), H.NASAL, MAIL, legs="LK", boots="KJ", weapon=sword(6), rest=45,
                            shield=KITE_SHIELD, sleeve="M", hand="z"),
        "archer": Person(glyphs(0, SANDY, LEATHERY), H.HOOD, TUNIC, legs="Ff", weapon=bow, back=quiver, back_over=True, hold_l=BOW_ARM,
                         sleeve="3", rest=45),
        "crossbowman": Person(glyphs(0, BROWN, P.EARTH[1:5]), H.KETTLE, TABARD, legs="Ff", weapon=crossbow,
                              sleeve="v", hand="z"),
        "pilgrim": Person(glyphs(0, GREY, P.PLASTER[1:5]), H.HOOD, ROBE, sleeve="v", skirt=True, weapon=staff, back=pack),
        "raider": Person(glyphs(0, BROWN, P.CLOTH_RED[0:4]), H.SKULL, FURS, legs="fa", weapon=axe(6), rest=60,
                         shield=PLANK_SHIELD, sleeve="r"),
        "raider_archer": Person(glyphs(1, BLACK, P.CLOTH_RED[0:4]), H.RAG, FURS, legs="fa", weapon=bow,
                                back=ragged_quiver, back_over=True, hold_l=BOW_ARM, sleeve="$", rest=45),
        "warlord": Person(glyphs(0, BLACK, P.CLOTH_RED[0:4]), H.HORNED, WAR_PLATE, legs="fa", boots="kF", weapon=axe(9, big=True),
                          sleeve="r", hand="q", rest=60, big=1, back=cape),
    }


ATTACKS = {"spearman": thrust, "archer": shoot, "crossbowman": shoot, "raider_archer": shoot}


def held(p, d, pose):
    dx, dy = p.hold.get(d, (0, 0))
    lx, ly = p.hold_l.get(d, (0, 0))
    return replace(pose, r=(pose.r[0] + dx, pose.r[1] + dy), l=(pose.l[0] + lx, pose.l[1] + ly))


def unit_sheets(name, p):
    out = {}
    for d in DIRS:
        out[f"idle/{d}"] = [figure(p, d, held(p, d, q)) for q in idle(d, outward(d, p.rest))]
        out[f"walk/{d}"] = [figure(p, d, held(p, d, q)) for q in walk(d, outward(d, p.rest))]
        out[f"attack/{d}"] = [figure(p, d, q) for q in ATTACKS.get(name, melee)(d)]
    return out


# --- villagers -------------------------------------------------------------------------------

DRESS = torso(["wvvvuu", "wvvvuu", "BBBBBb", "vwBBuu", "vvBBut"],
              [".wvvu.", ".wvvu.", ".BBBB.", "wvvuB.", "wvvuut"],
              ["wvvvuu", "wvvvuu", "BBBBBb", "vwvvuu", "vvvuut"])
APRON = torso(["wvvvuu", "wBBBbu", "vBBBbu", "vBBBbt"],
              [".wvvu.", ".wvBB.", ".vvBB.", "wvvBBt"],
              ["wvvvuu", "wvvvuu", "BBBBBb", "vvvuut"])
ROBE = torso(["wvvvuu", "wvwvuu", "GGGGGg", "vvwvut", "vvwvut"],
             [".wvvu.", ".wvvu.", ".GGGg.", "wvvuu.", "wvvuut"],
             ["wvvvuu", "wvvvuu", "GGGGGg", "vvvvut", "vvvvut"])
SMOCK = torso(["wvvu", "BvvB", "wvvu", "vvut"], ["wvvu", "wvBu", "wvvu", "vvut"], ["wvvu"] * 3 + ["vvut"])


def hammer(fig, x, y, pose, d):
    fig.ray(x, y, pose.angle, 0, "zzZZ")
    sx, sy = _step(pose.angle)
    px, py = _step(pose.angle + 90)
    for side, c in ((-1, "L"), (0, "N"), (1, "O")):
        fig.dot(x + sx * 4 + px * side, y + sy * 4 + py * side, c)
        fig.dot(x + sx * 5 + px * side, y + sy * 5 + py * side, "KMN"[side + 1])


def hoe(fig, x, y, pose, d):
    fig.ray(x, y, pose.angle, -3, "yzzZZZZZ")
    sx, sy = _step(pose.angle)
    px, py = _step(pose.angle + (-90 if d == "e" else 90))
    for i, c in ((0, "L"), (1, "N"), (2, "O")):
        fig.dot(x + sx * 5 + px * i, y + sy * 5 + py * i, c)


def _sparks(fig, x, y):
    for dx, dy, c in ((-2, -1, "W"), (2, -2, "Y"), (0, -3, "O"), (3, 0, "G"), (-3, -3, "Y")):
        fig.glow(x + dx, y + dy, c)


CRATE = ["@ZZZZz", "ZyzzyZ", "zzyyzy", "ZyzzyZ", "zyyyyy"]
SACK = [".DCc..", "DdDCc.", "DDCCCc", "CDCCcc", ".cccc."]
TOY = [".&W%.", "&%&%$", "@ZzZy", ".zyz."]


def villager_cast():
    """v0 smith, v1 farmer woman, v2 porter, v3 goodwife, v4 child, v5 elder, and from v6 on the rest of the town, as
    `LOOKS` in `crates/content/src/folk.rs` deals them out: (person, trade, load)."""
    return [
        (Person(glyphs(0, BROWN, P.ROOF_BLUE[1:5]), H.BARE, APRON, legs="Ff", sleeve="w"), "hammer", None),
        (Person(glyphs(1, BLACK, P.AUTUMN[1:5]), H.KERCHIEF, DRESS, sleeve="B", skirt=True), "hoe", None),
        (Person(glyphs(2, BLACK, P.ROOF_THATCH[1:5]), H.CAP, TUNIC, legs="Ff", sleeve="w"), "carry", CRATE),
        (Person(glyphs(0, RED, P.PINE[1:5]), H.BUN, DRESS, sleeve="w", skirt=True), "carry", SACK),
        (Person(glyphs(0, BLOND, P.BLOSSOM[0:4]), H.CHILD, SMOCK, legs="rq", sleeve="w", big=-1), "carry", TOY),
        (Person(glyphs(0, GREY, P.MAGIC[0:4]), H.BALD, ROBE, sleeve="v", skirt=True, weapon=staff), "hoe", None),
        (Person(glyphs(0, RED, P.MEADOW[1:5]), H.CHILD, SMOCK, legs="rq", sleeve="w", big=-1), "carry", TOY),
        (Person(glyphs(0, GREY, P.ROOF_RED[0:4]), H.BUN, DRESS, sleeve="v", skirt=True, weapon=staff), "carry", SACK),
        (Person(glyphs(0, BLOND, P.WATER[1:5]), H.LONG, DRESS, sleeve="B", skirt=True), "carry", SACK),
        (Person(glyphs(0, BROWN, P.CLOTH_RED[0:4]), H.KERCHIEF, DRESS, sleeve="w", skirt=True), "hoe", None),
        (Person(glyphs(2, BLACK, P.ROOF_RED[1:5]), H.BUN, DRESS, sleeve="v", skirt=True), "carry", SACK),
        (Person(glyphs(1, BROWN, P.MAGIC[1:5]), H.LONG, APRON, sleeve="w", skirt=True), "hoe", None),
        (Person(glyphs(1, BLACK, P.AUTUMN[2:6]), H.CHILD, SMOCK, legs="rq", sleeve="w", big=-1), "carry", TOY),
        (Person(glyphs(2, GREY, P.PINE[1:5]), H.KERCHIEF, ROBE, sleeve="v", skirt=True, weapon=staff), "hoe", None),
        (Person(glyphs(0, SANDY, P.PINE[1:5]), H.CAP, TUNIC, legs="zy", sleeve="v"), "carry", CRATE),
        (Person(glyphs(0, BLOND, P.EARTH[1:5]), H.BARE, TUNIC, legs="Ff", sleeve="w"), "hoe", None),
        (Person(glyphs(1, BLACK, P.WATER[2:6]), H.CHILD, SMOCK, legs="rq", sleeve="w", big=-1), "carry", TOY),
        (Person(glyphs(2, GREY, P.EARTH[1:5]), H.BALD, ROBE, sleeve="v", skirt=True, weapon=staff), "hoe", None),
        (Person(glyphs(1, BLACK, P.CLOTH_RED[0:4]), H.BARE, APRON, legs="zy", sleeve="v"), "hammer", None),
        (Person(glyphs(2, BLACK, P.ROOF_BLUE[1:5]), H.CAP, TUNIC, legs="Ff", sleeve="w"), "hoe", None),
    ]


def _work(p, trade, load, d):
    if trade == "carry":
        out = []
        for q in walk(d):
            low = 1 if p.big < 0 else 0
            hands = {"s": ((-4 + low, -5), (3 - low, -5)), "e": ((3, -5), (3, -4)), "n": ((3, -5), (-4, -5))}[d]
            fig = Fig(p.g)
            box = Fig(p.g)
            q = replace(q, r=hands[0], l=hands[1])
            if d == "n":
                box.art(load, -3, -9)
                fig = figure(p, d, q)
                merged = Fig(p.g)
                merged.art(load, -3, -17 + q.by + 3 * low)
                merged.add(fig, P.INK)
                fig = merged
            else:
                fig = figure(p, d, q)
                box.art(load, -3 if d == "s" else 2, -7 + low)
                fig.add(box, P.INK, q.bx, q.by)
                for hx in ((-4, 3 - low) if d == "s" else (3,)):
                    fig.dot(hx + q.bx, -4 + low + q.by, "s")
            out.append(fig)
        return out
    tool = hammer if trade == "hammer" else hoe
    p = replace(p, weapon=tool)
    ang = {"s": (120, 135, -90, -90), "e": (110, 135, -27, -27), "n": (60, 90, 45, 45)}[d]
    hand = {"s": ((-5, -7), (-5, -9), (-3, -4), (-3, -4)), "e": ((0, -8), (-1, -9), (3, -5), (3, -5)),
            "n": ((4, -7), (4, -9), (4, -6), (4, -6))}[d]
    if trade == "hoe":
        ang = {"s": (135, 135, -90, -90), "e": (45, 90, -45, -45), "n": (45, 45, 45, 45)}[d]
        hand = {"s": ((-5, -5), (-5, -8), (-3, -4), (-3, -5)), "e": ((2, -6), (1, -8), (3, -5), (2, -5)),
                "n": ((4, -5), (4, -8), (4, -5), (3, -5))}[d]
    out = []
    for f in range(4):
        q = Pose(by=(0, -1, 0, 0)[f], head=(0, 1 if f == 2 else 0), r=hand[f], l=REST[d][1], angle=ang[f], beat=f)
        fig = figure(p, d, q)
        if f == 2 and trade == "hammer":
            sx, sy = {"s": (-3, 1), "e": (9, -2), "n": (8, -11)}[d]
            _sparks(fig, sx, sy)
        if f == 2 and trade == "hoe":
            sx, sy = {"s": (-3, 3), "e": (8, 0), "n": (9, -10)}[d]
            for dx, dy, c in ((-2, -2, "F"), (2, -2, "k"), (0, -3, "f"), (3, -1, "F")):
                fig.glow(sx + dx, sy + dy, c)
        out.append(fig)
    return out


def villagers():
    out = {}
    for i, (p, trade, load) in enumerate(villager_cast()):
        sheets = {}
        for d in DIRS:
            tuck = {"s": 1, "e": 0, "n": -1}[d] if p.big < 0 else 0
            poses = [replace(q, r=(q.r[0] + tuck, q.r[1] + (p.big < 0)), l=(q.l[0] - tuck, q.l[1] + (p.big < 0))) for q in walk(d)]
            sheets[f"walk/{d}"] = [figure(p, d, q) for q in poses]
            sheets[f"work/{d}"] = _work(p, trade, load, d)
        out[f"v{i}"] = sheets
    return out
