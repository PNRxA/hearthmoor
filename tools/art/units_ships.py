"""Ships: hulls built from one plan seen from three sides, with masts, sails, oars, guns and the water around them.

A hull is a deck outline seen from above and slightly south, with its sides pulled down to the waterline. `u` runs from
the stern (0) to the bow (1). Everything is drawn afloat and then cut off at the waterline, so a ship that bobs or goes
down simply moves behind that line.
"""

import math
from dataclasses import dataclass, field

import palette as P
from units_rig import Fig

DIRS = ("s", "e", "n")
FOAM, RIPPLE = P.WATER[5], P.WATER[4]
WATERLINE = 3


@dataclass
class Plan:
    length: int
    beam: int                 # across, in pixels when seen from the front
    height: int               # of the sides amidships
    rise: tuple = (3, 4)      # how much stern and bow stand higher
    blunt: float = 0.6        # breadth of the stern compared with the middle
    wood: list = field(default_factory=lambda: P.WOOD)
    shade: int = 2
    deck: list = field(default_factory=lambda: P.WOOD)
    stripe: list = None       # a painted strake under the rail
    ports: int = 0            # gun ports on each side
    oars: int = 0


def breadth(u, plan):
    if u < 0.28:
        return plan.blunt + (1 - plan.blunt) * math.sin(u / 0.28 * math.pi / 2)
    if u > 0.55:
        return math.sqrt(max(0.0, 1 - ((u - 0.55) / 0.46) ** 2.3))
    return 1.0


def sheer(u, plan):
    a, b = plan.rise
    return a * max(0.0, (0.35 - u) / 0.35) ** 1.6 + b * max(0.0, (u - 0.6) / 0.4) ** 1.6


class Ship(Fig):
    """A figure that knows where on a hull things are."""

    def __init__(self, plan, d):
        super().__init__()
        self.plan, self.d = plan, d
        self.run = plan.length if d == "e" else round(plan.length * 0.56)

    def spot(self, u, v=0.0, up=0):
        """Canvas position of a point on the deck; `v` runs across from -1 to 1, `up` is height above it."""
        p = self.plan
        lift = p.height + sheer(u, p) + up
        if self.d == "e":
            return (u - 0.5) * self.run, v * breadth(u, p) * p.beam * 0.24 + WATERLINE - 2 - lift
        along = (u - 0.5) * self.run * (1 if self.d == "s" else -1)
        return v * breadth(u, p) * p.beam / 2, along * 0.72 + WATERLINE - 3 - lift

    def hull(self):
        p = self.plan
        steps = self.run * 3
        rows = {}
        for k in range(steps + 1):
            u = k / steps
            for s in range(-24, 25):
                v = s / 24
                x, y = self.spot(u, v)
                key = (round(x), round(y))
                edge = abs(s) >= 22 or k < 2 or k > steps - 2
                if key not in rows or edge and not rows[key][1]:
                    rows[key] = (u, edge)
        deck = set(rows)
        # Sides first: whatever lies below the outline, down to the water.
        for (x, y), (u, _) in rows.items():
            depth = p.height + round(sheer(u, p))
            rake = 0
            if self.d == "e":
                rake = round(max(0, (u - 0.86) / 0.14) ** 1.2 * p.height * 0.8 + max(0, (0.08 - u) / 0.08) * 2)
            for j in range(1, depth - rake + 1):
                q = (x, y + j)
                if q in deck:
                    continue
                c = p.shade + (1 if j == 1 else 0) - (1 if j % 3 == 0 else 0) - (1 if j >= depth - 1 else 0)
                if self.d == "e":
                    c -= u < 0.1
                else:
                    c -= x > p.beam * 0.22
                    c += x < -p.beam * 0.3
                ramp = p.stripe if p.stripe and j in (2, 3) else p.wood
                if ramp is p.stripe:
                    c = (2 if j == 2 else 1) - (self.d != "e" and x > p.beam * 0.22)
                self.dot(*q, ramp[max(0, min(len(ramp) - 1, c))])
        for (x, y), (u, edge) in rows.items():
            if edge or any((x + i, y + j) not in deck for i, j in ((1, 0), (-1, 0), (0, 1), (0, -1))):
                near = (x, y + 1) not in deck
                self.dot(x, y, p.wood[5] if near or x < 0 and self.d != "e" else p.wood[4])
            else:
                seam = (y if self.d == "e" else x) % 3 == 0
                self.dot(x, y, p.deck[2 if seam else 3])
        if p.ports:
            for i in range(p.ports):
                u = 0.24 + 0.44 * i / max(1, p.ports - 1)
                if self.d == "e":
                    x, y = self.spot(u, 1)
                    self.rect(round(x), round(y) + 4, 2, 2, P.INK)
                    self.dot(round(x) + 1, round(y) + 5, P.METAL[2])
        return self

    def cabin(self, u0, u1, tall, ramp, i=3, lamp=True):
        """A raised quarterdeck between two points along the ship."""
        n = Fig()
        for k in range(40):
            u = u0 + (u1 - u0) * k / 39
            for s in range(-16, 17):
                v = s / 16 * 0.96
                x, y = self.spot(u, v, tall)
                for j in range(tall, 0, -1):
                    n.px.setdefault((round(x), round(y) + j), ramp[max(0, i - 1 - (j == 1) - (x > 3 and self.d != "e"))])
        for k in range(40):
            u = u0 + (u1 - u0) * k / 39
            for s in range(-16, 17):
                x, y = self.spot(u, s / 16 * 0.96, tall)
                rim = abs(s) > 13 or k in (0, 39)
                n.px[(round(x), round(y))] = ramp[5] if rim else ramp[i]
        self.add(n, P.INK_SOFT)
        if self.d == "n":
            # Stern windows, lit by the lamp above them.
            x, y = self.spot(u0, 0, tall)
            w = max(1, self.plan.beam // 6)
            for dx in range(-w - 1, w + 2, 2):
                self.rect(round(x) + dx, round(y) + 3, 1, 2, P.GOLD[4])
        if lamp:
            x, y = self.spot(u0 + 0.02, 0, tall)
            self.dot(x, y - 1, P.WOOD[1])
            self.dot(x, y - 2, P.GOLD[5])
            self.dot(x, y - 3, P.GOLD[3])
        return self

    def mast(self, u, tall, flag=None, wave=0):
        x, y = self.spot(u)
        x, y = round(x), round(y)
        m = Fig()
        for j in range(tall):
            m.dot(x, y - j, P.WOOD[4])
            m.dot(x + 1, y - j, P.WOOD[2])
        self.add(m, P.INK_SOFT)
        if flag:
            rows = (["33.", "3332", ".22."], ["333", ".332", "2.2."], [".33", "3332", "22.."])[wave % 3]
            p = Fig()
            p.g = dict(p.g, **{"3": flag[2], "2": flag[1]})
            p.art(rows, x + 1, y - tall - 1)
            self.add(p, P.INK)
        return x, y - tall

    def sail(self, u, top, w, h, cloth, puff=2, emblem=None, back=False):
        """A square sail hanging from a yard `top` pixels above the deck. `cloth(i, n, v)` gives a ramp and an index."""
        x, y = self.spot(u)
        x, y = round(x), round(y) - top
        s = Fig()
        side = self.d == "e"
        w = round(w * (0.72 if side else 1))
        for j in range(h):
            v = j / max(1, h - 1)
            belly = math.sin(math.pi * min(1.0, v * 1.12)) * puff
            wide = w / 2 + (0.8 if 0.2 < v < 0.85 else 0) - (0.6 if v < 0.06 else 0)
            for i in range(math.floor(-wide), math.ceil(wide) + 1):
                if abs(i) > wide:
                    continue
                t = (i + wide) / max(0.1, 2 * wide)
                ramp, c = cloth(i + math.floor(w / 2) + 1, w, v)
                c += (t < 0.22) - (t > 0.78) - (v > 0.88) - (1 if back else 0)
                lean = belly * (1.5 if side else 0)
                sag = 0 if side else round(belly * 0.8 * (1 - (2 * t - 1) ** 2))
                s.dot(x + i + lean, y + j + (sag if self.d == "s" else -sag // 2), ramp[max(0, min(len(ramp) - 1, c))])
        # Where the cloth sags, rows part; close the gaps from above.
        for col in {q[0] for q in s.px}:
            ys = [q[1] for q in s.px if q[0] == col]
            for q in range(min(ys) + 1, max(ys)):
                s.px.setdefault((col, q), s.px[(col, q - 1)])
        s.solid()
        if emblem:
            rows = emblem
            s.art(rows, x - len(rows[0]) // 2 + (round(puff * 1.3) if side else 0), y + h // 2 - len(rows) // 2 + (1 if self.d == "s" else 0))
        self.add(s, P.INK)
        yard = Fig()
        half = round(w / 2) + 1
        for i in range(-half, half + 2):
            yard.dot(x + i, y - 1, P.WOOD[4 if i < 0 else 3])
        self.add(yard, P.INK)
        return self

    def rope(self, a, b):
        self_line = Fig()
        self_line.line(*a, *b, P.INK_SOFT)
        for q, c in self_line.px.items():
            self.px.setdefault(q, c)

    def oars(self, beat):
        n = self.plan.oars
        for i in range(n):
            u = 0.24 + 0.46 * i / max(1, n - 1)
            sweep = 0 if beat is None else (-2, 0, 2, 0)[beat % 4]
            lift = 0 if beat is None else (0, 1, 0, -2)[beat % 4]
            if self.d == "e":
                x, y = self.spot(u, 1)
                x, y = round(x), round(y) + 4
                self.line(x, y, x - 2 - sweep, y + 6 + lift, P.WOOD[5])
                self.dot(x - 2 - sweep, y + 7 + lift, P.WOOD[4])
            else:
                for side in (-1, 1):
                    x, y = self.spot(u, side)
                    x, y = round(x) + side, round(y) + 3
                    dy = sweep * (1 if self.d == "s" else -1)
                    self.line(x, y, x + side * 5, y + 3 + dy + lift // 2, P.WOOD[5])
                    self.dot(x + side * 6, y + 3 + dy + lift // 2, P.WOOD[4])

    def crew(self, u, v, coat, up=0, hat=None, skin=0):
        x, y = self.spot(u, v, up)
        x, y = round(x), round(y)
        m = Fig()
        m.rect(x, y - 3, 2, 3, coat[2])
        m.dot(x + 1, y - 2, coat[1])
        m.rect(x, y - 5, 2, 2, P.SKIN[skin][2])
        m.rect(x, y - 6, 2, 1, hat or P.HAIR[1])
        self.add(m, P.INK_SOFT)

    def cargo(self, u, v, ramp, w=3, h=3):
        x, y = self.spot(u, v)
        x, y = round(x), round(y)
        m = Fig()
        m.rect(x, y - h + 1, w, h, ramp[3])
        m.rect(x, y - h + 1, w, 1, ramp[5])
        m.rect(x + w - 1, y - h + 2, 1, h - 1, ramp[2])
        self.add(m, P.INK_SOFT)


def striped(step=4, a=P.TEAM, b=P.PLASTER, ia=2, ib=4):
    return lambda i, n, v: (a, ia) if (i // step) % 2 == 0 else (b, ib)


def plain(ramp, i, band=None):
    """Canvas with an optional painted band."""
    return lambda k, n, v: (band, 2) if band and 0.36 < v < 0.64 else (ramp, i)


DISC = [".YW.", "YWWY", "YYWG", ".GG."]
SKULL = [".BBB.", "BBBBB", "B#B#B", "BBBBB", ".b#b.", "B...B", ".BBB.", "B...B"]


def fishing_boat(d, wave, beat):
    s = Ship(Plan(20, 10, 4, rise=(1, 3), blunt=0.7), d).hull()
    sail = lambda: s.sail(0.52, 15, 10, 11, plain(P.TEAM, 2), puff=2)
    if d == "n":
        s.mast(0.5, 17)
        sail()
        s.cargo(0.2, -0.4, P.ROOF_THATCH, 4, 3)
        s.crew(0.24, 0.3, P.ROOF_BLUE, hat=P.ROOF_THATCH[4])
    else:
        s.crew(0.16, 0.0, P.ROOF_BLUE, hat=P.ROOF_THATCH[4])
        s.mast(0.5, 17)
        sail()
        s.cargo(0.74 if d == "s" else 0.72, -0.3, P.METAL, 4, 2)
    return s


def transport_cog(d, wave, beat):
    s = Ship(Plan(34, 17, 8, rise=(3, 4), blunt=0.75), d).hull()

    def sails():
        s.mast(0.52, 31, P.TEAM, wave)
        s.sail(0.52, 28, 19, 18, striped(5), puff=3, emblem=DISC if d != "n" else None, back=d == "n")

    if d == "n":
        sails()
        s.cabin(0.02, 0.24, 4, P.WOOD, 3)
    else:
        s.cabin(0.02, 0.24, 4, P.WOOD, 3)
        sails()
        s.cargo(0.76, -0.35, P.WOOD, 4, 4)
        if d == "e":
            s.cargo(0.3, 0.3, P.WOOD, 4, 4)
    return s


def trade_ship(d, wave, beat):
    s = Ship(Plan(36, 16, 7, rise=(4, 5), blunt=0.7, wood=P.EARTH, shade=2, stripe=P.GOLD[1:5]), d).hull()

    def fore():
        s.mast(0.72, 21)
        s.sail(0.72, 19, 11, 11, plain(P.PLASTER, 4), puff=2, back=d == "n")

    def main():
        s.mast(0.42, 29, P.TEAM, wave)
        s.sail(0.42, 26, 18, 16, plain(P.PLASTER, 4, P.TEAM), puff=3, emblem=DISC if d != "n" else None, back=d == "n")

    if d == "n":
        fore()
        main()
        s.cabin(0.02, 0.22, 4, P.EARTH, 3)
    elif d == "s":
        s.cabin(0.02, 0.22, 4, P.EARTH, 3)
        main()
        s.cargo(0.6, -0.6, P.CLOTH_RED)
        s.cargo(0.62, 0.4, P.ROOF_BLUE)
        fore()
    else:
        s.cabin(0.02, 0.22, 4, P.EARTH, 3)
        s.cargo(0.54, 0.1, P.CLOTH_RED, 4, 3)
        main()
        fore()
    return s


def galley(d, wave, beat):
    s = Ship(Plan(44, 13, 5, rise=(5, 3), blunt=0.45, stripe=P.TEAM, oars=7), d).hull()
    # The ram, bronze and just above the water.
    if d == "e":
        x, y = s.spot(0.98, 0)
        s.rect(round(x) - 1, WATERLINE - 3, 5, 1, P.GOLD[4])
        s.rect(round(x) - 1, WATERLINE - 2, 4, 1, P.GOLD[2])
        s.dot(x, y - 1, P.GOLD[3])
    elif d == "s":
        x, y = s.spot(1.0, 0)
        s.rect(-1, round(y) + 3, 2, 4, P.GOLD[3])

    def sails():
        s.mast(0.5, 23, P.TEAM, wave)
        s.sail(0.5, 21, 16, 12, striped(4, ia=2), puff=2, back=d == "n")

    if d == "n":
        sails()
        s.crew(0.3, -0.3, P.CLOTH_RED, hat=P.METAL[4])
        s.crew(0.12, 0.2, P.CLOTH_RED, hat=P.METAL[4])
    else:
        s.crew(0.1, 0.0, P.CLOTH_RED, hat=P.METAL[4])
        s.crew(0.26, -0.2, P.CLOTH_RED, hat=P.METAL[4])
        sails()
        s.crew(0.74, 0.0, P.CLOTH_RED, hat=P.METAL[4])
    s.oars(beat)
    return s


def frigate(d, wave, beat):
    s = Ship(Plan(46, 18, 10, rise=(5, 4), blunt=0.75, wood=P.WOOD, shade=2, stripe=P.TEAM, ports=5), d).hull()

    def rig(u, tall, w, flag=None):
        s.mast(u, tall, flag, wave)
        lower = round(tall * 0.38)
        s.sail(u, tall - 3, round(w * 0.74), lower - 1, plain(P.PLASTER, 5), puff=1, back=d == "n")
        s.sail(u, tall - 3 - lower, w, lower + 1, plain(P.PLASTER, 4, P.TEAM), puff=2, back=d == "n")

    masts = [(0.76, 29, 14, None), (0.47, 37, 18, P.TEAM), (0.2, 27, 12, None)]
    order = masts if d == "n" else masts[::-1]
    if d != "n":
        s.cabin(0.01, 0.2, 4, P.WOOD, 3)
    if d == "e":
        # Bowsprit.
        x, y = s.spot(0.97)
        s.line(x, y, x + 7, y - 4, P.WOOD[4])
    for u, tall, w, flag in order:
        if d != "e" and u == 0.2:
            continue
        rig(u, tall, w if d != "e" else w - 1, flag)
    if d == "n":
        s.cabin(0.01, 0.2, 5, P.WOOD, 3)
    return s


def pirate_ship(d, wave, beat):
    dark = [P.INK, P.WOOD[0], P.WOOD[0], P.WOOD[1], P.WOOD[2], P.WOOD[3]]
    s = Ship(Plan(36, 15, 7, rise=(5, 4), blunt=0.7, wood=dark, shade=3, stripe=[P.CLOTH_RED[0], P.CLOTH_RED[1], P.CLOTH_RED[2], P.CLOTH_RED[3]]), d).hull()
    black = [P.INK, P.STONE[0], P.STONE[1], P.STONE[2]]

    def fore():
        s.mast(0.76, 20)
        s.sail(0.76, 18, 11, 10, plain(black, 1), puff=2, back=False)

    def main():
        s.mast(0.44, 29, P.CLOTH_RED, wave)
        s.sail(0.44, 26, 19, 17, plain(black, 1), puff=3, emblem=SKULL if d != "n" else None)

    if d == "n":
        fore()
        main()
        s.cabin(0.02, 0.22, 4, dark, 3)
    else:
        s.cabin(0.02, 0.22, 4, dark, 3)
        main()
        fore()
    return s


BUILD = {"fishing_boat": fishing_boat, "transport_cog": transport_cog, "trade_ship": trade_ship, "galley": galley,
         "frigate": frigate, "pirate_ship": pirate_ship}
# Everyone else shoots bows, which needs no other picture than the ship at rest.
ARMED = {"frigate"}


# --- water -----------------------------------------------------------------------------------

def afloat(ship, sink=0.0, pitch=0.0):
    """Moves a ship down or tilts it, and cuts off what is under water. Returns the outlined pixels."""
    base = waterline(ship.d, ship.plan)
    drawn = {}
    for (x, y), c in ship.outlined().items():
        q = (x, y + round(sink - pitch * x))
        if q[1] <= base(q[0]):
            drawn[q] = c
    return drawn, base


def waterline(d, plan):
    """The lowest visible row at each x: the hull sits in the water along its plan, not on a straight line."""
    half = (plan.length if d == "e" else plan.beam) / 2 + 1
    if d == "e":
        return lambda x: WATERLINE + 1 - (abs(x) > half * 0.8) - (abs(x) > half * 0.94)
    run = plan.length * 0.56 * 0.72 / 2
    if d == "s":
        return lambda x: WATERLINE + round(run * math.sqrt(max(0.0, 1 - (abs(x) / (half + 1)) ** 2.2)) * 0.95) - 2
    return lambda x: WATERLINE + round(run) - 1 - (abs(x) > half * 0.7)


def finish(ship, pixels, base, f, moving):
    """Foam where the hull meets the water, a bow wave and a trail when under way."""
    out = Fig()
    out.px = dict(pixels)
    floor = {}
    for x, y in pixels:
        floor[x] = max(floor.get(x, -99), y)
    line = {x: y for x, y in floor.items() if y >= base(x) - 1}
    for x, y in line.items():
        k = (x * 5 + f * 3) % 7
        out.glow(x, y, FOAM if k < (5 if moving else 3) else RIPPLE)
    if not line:
        return out
    lo, hi = min(line), max(line)
    if moving and ship.d == "e":
        for j, (dx, dy) in enumerate(((1, 0), (2, 0), (1, 1), (3, 1), (0, 1))):
            if (j + f) % 5 < 4:
                out.glow(hi + dx, line[hi] + dy, FOAM)
        for j in range(3, 17):
            for row, w in ((1, 1.0), (-1, 0.7), (3, 0.5)):
                if (j * 3 + row + f * 2) % 5 < 2 + 2 * (j < 9) and j < 17 * w:
                    out.glow(lo - j, WATERLINE + row, FOAM if j < 8 else RIPPLE)
    elif moving:
        for side, edge in ((-1, lo), (1, hi)):
            for j in range(1, 6):
                if (j + f) % 3 < 2:
                    y = line[edge] + (-j if ship.d == "s" else j)
                    out.glow(edge + side * (1 + j // 2), y, FOAM if j < 4 else RIPPLE)
        if ship.d == "n":
            for x in range(lo + 1, hi):
                for j in range(1, 6):
                    if (x * 7 + j * 3 + f * 2) % 6 < 3 - j // 3:
                        out.glow(x, line[x] + j, FOAM if j < 3 else RIPPLE)
        else:
            mid = max(line, key=lambda x: (line[x], -abs(x)))
            for j in (-2, -1, 0, 1, 2):
                if (j + f) % 4:
                    out.glow(mid + j, line[mid] + 1, FOAM)
    else:
        for side, edge in ((-1, lo), (1, hi)):
            if (f + (side > 0)) % 4 < 2:
                out.glow(edge + side, line[edge], RIPPLE)
                out.glow(edge + side * 2, line[edge], RIPPLE)
    return out


class Done:
    """A finished frame, in the form `render` expects."""

    def __init__(self, fig):
        self.px, self.over = fig.px, fig.over

    def outlined(self):
        return {**self.px, **self.over}


def broadside(ship, fig, f):
    """Smoke and fire along the side, or archers letting fly."""
    if f not in (0, 1, 2):
        return fig
    guns = ship.plan.ports or 2
    for i in range(guns):
        u = 0.24 + 0.44 * i / max(1, guns - 1)
        for side in ((1,) if ship.d == "e" else (-1, 1)):
            x, y = ship.spot(u, side)
            x, y = round(x), round(y) + 5
            dx, dy = (0, 1) if ship.d == "e" else (side, 0)
            if (i + f) % 2 and ship.plan.ports:
                continue
            if f == 0:
                for j, c in enumerate((P.FIRE[5], P.FIRE[4], P.FIRE[3])):
                    fig.glow(x + dx * (1 + j), y + dy * (1 + j), c)
            else:
                for j in range(3):
                    fig.glow(x + dx * (2 + f + j // 2) + j % 2, y + dy * (1 + f) - j // 2, P.STONE[5 if f == 1 else 4])
    return fig


def sheets(name):
    out = {}
    build = BUILD[name]
    for d in DIRS:
        idle, sail = [], []
        for f in range(4):
            ship = build(d, f, None)
            px, base = afloat(ship, sink=(0, 0, 1, 1)[f])
            idle.append(Done(finish(ship, px, base, f, False)))
        for f in range(4):
            ship = build(d, f, f)
            px, base = afloat(ship, sink=(0, 1, 1, 0)[f], pitch=(0.03, 0, -0.03, 0)[f] if d == "e" else 0)
            sail.append(Done(finish(ship, px, base, f, True)))
        out[f"idle/{d}"], out[f"walk/{d}"] = idle, sail
        if name in ARMED:
            shots = []
            for f in range(5):
                ship = build(d, f, None)
                px, base = afloat(ship)
                shots.append(Done(broadside(ship, finish(ship, px, base, f, False), f)))
            out[f"attack/{d}"] = shots
    out["sink/e"] = [sinking(build("e", 0, None), k / 9, k) for k in range(10)]
    return out


def sinking(ship, t, k):
    """Bow up, stern first, and then only bubbles and a few planks."""
    tall = -min(y for _, y in ship.px)
    down = (tall + WATERLINE + 6) * max(0.0, t - 0.1) ** 1.3 * 1.1
    px, base = afloat(ship, sink=down, pitch=0.55 * min(1.0, t * 1.5) if ship.d == "e" else 0)
    fig = finish(ship, px, base, k, False)
    half = ship.plan.length / 2 if ship.d == "e" else ship.plan.beam / 2 + 2
    ring = half * (0.6 + 0.5 * t)
    for i in range(int(18 + 10 * t)):
        a = i * 2.399 + k
        r = ring * math.sqrt(((i * 37) % 19 + 1) / 20)
        x, y = math.cos(a) * r, math.sin(a) * r * 0.4 + WATERLINE - 1
        if (i + k) % 3 and (round(x), round(y)) not in fig.px and k < 9 - (i % 3 == 0):
            fig.glow(x, y, FOAM if i % 2 else RIPPLE)
    if t > 0.3:
        for i, (x, y) in enumerate(((-7, 3), (5, 1), (9, 5), (-2, 6))):
            q = (x * half / 14 + (k - 4) * (0.3 if x > 0 else -0.3), y - 1)
            for j in range(3):
                if (round(q[0]) + j, round(q[1])) not in fig.px:
                    fig.glow(q[0] + j, q[1] + (j == 2 and i % 2), P.WOOD[3 + (j == 0)])
    return Done(fig)


def ships():
    return {name: sheets(name) for name in BUILD}
