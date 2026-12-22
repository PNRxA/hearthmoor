"""Icons for the wild: its moods, its beasts, and what people build against them."""

import ui_icons_life as life
from ui_kit import Icon


def drop(x=7.5, m="a", s=1.0):
    return Icon().ell(m, x, 10 * s, 4 * s, 4 * s).poly(m, [(x - 3.6 * s, 9 * s), (x, 1.5 * s), (x + 3.6 * s, 9 * s)]).dot("n", (int(x - 1.5), int(9 * s)))


def waves(ic=None, y=11, m="a"):
    ic = ic or Icon()
    return ic.art("""
    .aa...aa...aa.
    aaaa.aaaa.aaaa
    aaaaaaaaaaaaaa
    aaaaaaaaaaaaaa
    """, 1, y, cut=True, swap={"a": m})


def house():
    return Icon().rect("p", 4, 6, 8, 6).poly("q", [(2, 7), (7, 1), (8, 1), (13, 7)], cut=True).rect("d", 7, 8, 2, 4)


def flood():
    return waves(house())


def flame(x=7.5, s=1.0):
    return (Icon().ell("I", x, 10 * s, 4.6 * s, 4.6 * s).poly("I", [(x - 4.4 * s, 9 * s), (x - 1 * s, 0.5), (x + 1.5 * s, 5 * s), (x + 3 * s, 3 * s), (x + 4.6 * s, 9 * s)])
            .ell("i", x, 11.4 * s, 2.8 * s, 2.8 * s).poly("i", [(x - 2.4 * s, 11 * s), (x + 0.4 * s, 5.5 * s), (x + 2.6 * s, 11 * s)]).ell("g", x, 12.4 * s, 1.3 * s, 1.5 * s, lv=5))


def drought():
    return Icon().ell("g", 11, 4, 3.2, 3.2, lv=4).art("""
    zzzzzzzzzzzzzz
    zzzkzzzzzkzzzz
    zzkzzzzzkkzzzz
    zkkkzzkkzzkkzz
    zzzzkkzzzzzzkk
    zzzzkzzzzzzkzz
    """, 1, 9, cut=True)


def flake(m="n"):
    ic = Icon()
    for a, b in (((7, 1), (7, 13)), ((1, 7), (13, 7)), ((3, 3), (11, 11)), ((11, 3), (3, 11))):
        ic.line(m, *a, *b, lv=4)
    return ic.dot(m, (5, 1), (9, 1), (5, 13), (9, 13), (1, 5), (1, 9), (13, 5), (13, 9), lv=5).dot("a", (7, 7), (6, 7), (8, 7), (7, 6), (7, 8))


def gale():
    return waves(Icon().line("s", 2, 4, 9, 4, 2, lv=4).ring("s", 9.5, 3, 2, 1).line("s", 1, 8, 12, 8, 2, lv=5).ring("s", 12, 6.5, 2, 1).erase((8, 3), (11, 7)), 11, "b")


def locust(m="l"):
    return (Icon().ell(m, 7, 9, 5.4, 2, lv=3).ell(m, 12, 8, 2, 2, cut=True).poly("m", [(3, 7), (8, 3), (11, 7)], cut=True).line(m, 4, 9, 1, 4, lv=2).line(m, 1, 4, 1, 12, lv=2)
            .dot("k", (13, 8)).line("d", 13, 6, 15, 3).line("d", 8, 11, 9, 13).line("d", 11, 11, 12, 13))


def quake():
    return Icon().poly("e", [(0, 14), (5, 3), (7, 6), (6, 14)]).poly("e", [(9, 14), (8, 8), (11, 5), (15, 14)]).line("k", 7, 3, 8, 8).line("x", 8, 8, 7, 14).dot("s", (6, 1), (9, 2), (7, 4), lv=3).dot("n", (4, 5), (5, 4))


def spider(ic, *at):
    return ic.dot("k", *at)


def deer():
    return Icon().ell("w", 8, 9, 3, 4).ell("w", 8, 12, 1.8, 2).line("e", 6, 5, 3, 0, lv=4).line("e", 10, 5, 13, 0, lv=4).dot("e", (2, 2), (3, 3), (14, 2), (13, 3), (5, 1), (11, 1), lv=4).ell("w", 3.5, 6.5, 1.6, 1).ell("w", 12.5, 6.5, 1.6, 1).dot("k", (6, 8), (10, 8), (8, 13), (7, 13))


def boar(big=False):
    return Icon().ell("d", 7.5, 8, 6, 5.6).ell("w", 7.5, 11, 3.2, 2.4, cut=True).dot("k", (6, 11), (9, 11), (4, 7), (11, 7)).poly("d", [(1, 5), (3, 0), (6, 4)]).poly("d", [(14, 5), (12, 0), (9, 4)]).line("p", 3, 13, 3, 10, lv=5).line("p", 12, 13, 12, 10, lv=5).rect("M", 6, 1, 4, 2)


def beaver():
    return Icon().ell("w", 7.5, 7, 5.6, 5.4).ell("w", 3, 2.5, 1.7).ell("w", 12, 2.5, 1.7).ell("t", 7.5, 9.5, 3, 2.2, cut=True).rect("k", 7, 8, 2, 1).dot("k", (5, 6), (10, 6)).rect("n", 6, 11, 4, 3, cut=True, lv=5).dot("k", (8, 11), (8, 12), (8, 13)).erase((8, 13))


def wolf(pale=False):
    return Icon().poly("n" if pale else "S", [(1, 1), (6, 5), (9, 5), (14, 1), (14, 8), (9, 14), (6, 14), (1, 8)], lv=4 if pale else 3).poly("m" if pale else "s", [(5, 8), (10, 8), (9, 13), (6, 13)], cut=pale).dot("a" if pale else "y", (4, 7), (5, 7), (10, 7), (11, 7)).rect("k", 7, 12, 2, 2)


def stag():
    ic = Icon().ell("n", 8, 10, 2.8, 4).line("p", 6, 6, 3, 2, lv=3).line("p", 10, 6, 13, 2, lv=3).line("p", 4, 4, 1, 4, lv=3).line("p", 12, 4, 15, 4, lv=3).dot("k", (6, 9), (10, 9), (8, 13), (7, 13))
    return ic.dot("Y", (3, 1), (1, 3), (13, 1), (15, 3), (6, 2), (10, 2)).dot("y", (3, 2), (1, 4), (13, 2), (15, 4), (6, 3), (10, 3))


def moss():
    return Icon().ell("d", 7.5, 11, 6.4, 3.8).ell("d", 13, 8.5, 2.2, 2).rect("p", 6, 4, 2, 5, lv=5).ell("l", 6.5, 3, 4.4, 2.8, cut=True).dot("l", (4, 8), (5, 8), (9, 8), (10, 8), (3, 9), lv=4).dot("k", (14, 8))


def whale():
    return waves(Icon().ell("n", 7, 9, 6.2, 4, lv=4).poly("n", [(11, 9), (15, 3), (15, 8)]).dot("k", (3, 9)).dot("a", (5, 3), (7, 3), (6, 2), (6, 4), (4, 1), (8, 1), lv=4), 12)


def levee():
    return waves(Icon().rect("l", 1, 3, 14, 2).rect("e", 1, 5, 14, 5).rect("w", 2, 4, 2, 8, cut=True).rect("w", 7, 4, 2, 8, cut=True).rect("w", 12, 4, 2, 8, cut=True), 11)


def cistern():
    return Icon().ell("s", 7.5, 10, 6.6, 4.6).ell("k", 7.5, 8, 5.4, 2.6).ell("a", 7.5, 8.4, 4.8, 2, lv=3).dot("a", (5, 8), (6, 8), (9, 9), lv=5).add(drop(7.5, "a", 0.42), 4, -1)


def bell():
    return Icon().rect("w", 2, 1, 12, 2).rect("w", 2, 3, 2, 12).rect("w", 12, 3, 2, 12).art("""
    ..gg..
    .gggg.
    .gggg.
    .gggg.
    gggggg
    ..GG..
    """, 5, 4, cut=True)


def lodge():
    return Icon().rect("w", 3, 8, 10, 6).poly("t", [(1, 9), (7, 3), (8, 3), (14, 9)], cut=True).rect("k", 7, 10, 2, 4).line("p", 7, 6, 3, 2, lv=5).line("p", 8, 6, 12, 2, lv=5).dot("p", (3, 0), (1, 3), (12, 0), (14, 3), (2, 2), (13, 2), (3, 1), (12, 1), lv=5)


def sapling(m="f"):
    return Icon().rect("w", 7, 8, 2, 5).ell(m, 4.5, 6, 3, 2).ell(m, 11, 4.5, 3, 2).ell(m, 7.5, 3, 1.8, 2.4).ell("e", 7.5, 13.5, 5.4, 1.6, cut=True)


def forester():
    return sapling().line("w", 12, 6, 14, 14, lv=5).poly("m", [(12, 11), (15, 11), (15, 15), (13, 15)], cut=True)


def stump():
    return Icon().rect("w", 4, 7, 8, 6).ell("w", 7.5, 13, 5.6, 1.6).ell("z", 7.5, 6.5, 4.4, 2.4, cut=True).ring("w", 7.5, 6.5, 2, 1)


def charred():
    return Icon().line("S", 5, 14, 5, 2, 2, lv=1).line("S", 10, 14, 11, 5, 2, lv=1).line("S", 6, 6, 9, 3, lv=1).line("S", 4, 8, 2, 5, lv=1).ell("M", 7.5, 14, 6, 1.4).dot("i", (3, 13), (8, 13), (12, 14)).dot("l", (7, 12), (7, 11))


def dam():
    return waves(Icon().line("w", 1, 9, 14, 5, 2).line("d", 1, 5, 14, 10, 2, cut=True).line("w", 2, 11, 14, 8, 2, cut=True).line("w", 5, 11, 8, 3, 2, cut=True), 11)


def prints():
    paw = lambda ic, x, y: ic.ell("E", x, y, 1.9, 1.5).dot("E", (int(x) - 2, y - 3), (int(x), y - 3), (int(x) + 2, y - 3))
    ic = Icon()
    for x, y in ((4, 13), (11, 9), (5, 5)):
        paw(ic, x, y)
    return ic


def cart():
    return Icon().rect("w", 1, 5, 11, 4).line("w", 12, 7, 15, 6, 1).ell("t", 4, 4, 2.4, 2, cut=True).ell("l", 8.5, 4, 2.4, 2, cut=True).ring("d", 5, 11.5, 3, 1, cut=True).dot("g", (5, 11)).rect("r", 10, 0, 1, 5).rect("r", 11, 0, 4, 3)


def heart(m="r"):
    return Icon().art("""
    .rr...rr.
    rrrr.rrrr
    rrrrrrrrr
    rrrrrrrrr
    .rrrrrrr.
    ..rrrrr..
    ...rrr...
    ....r....
    """, swap={"r": m})


def spear():
    return Icon().line("w", 2, 14, 11, 5, 2).poly("m", [(9, 5), (15, 0), (11, 7)], cut=True)


def leaf():
    return Icon().ell("f", 7.5, 7, 5, 4).poly("f", [(3, 7), (1, 14), (8, 11)]).line("l", 3, 12, 11, 4, lv=5)


def eye():
    return Icon().ell("n", 7.5, 7.5, 6.4, 4, lv=5).ell("f", 7.5, 7.5, 2.8, 2.8, cut=True).rect("k", 7, 7, 2, 2)


def none():
    return Icon().ring("s", 7.5, 7.5, 5, 2)


def wild():
    """The wild as a whole: a hill, a wood, and somebody looking out of it."""
    return Icon().ell("l", 7.5, 15, 8, 5).poly("F", [(1, 12), (4.5, 1), (8, 12)]).poly("F", [(8, 12), (11.5, 3), (15, 12)], cut=True).dot("y", (4, 8), (6, 8))


def all_icons():
    hazard = {"flood": flood(), "drought": drought(), "wildfire": flame(), "blizzard": flake(), "gale": gale(), "locusts": locust(), "quake": quake()}
    legends = {"lantern_stag": stag(), "grandmother_moss": moss(), "pale_winter": wolf(True), "the_alderman": boar(), "auntie_fathom": whale()}
    meets = {"meet_stag": stag(), "meet_moss": moss(), "meet_winter": wolf(True), "meet_alderman": boar(), "meet_fathom": whale()}
    return {
        "": {"wild": wild(), "aid": cart(), "tracks": prints(), "wind": gale(), "prepared": bell()},
        "hazard": hazard,
        "building": {"cistern": cistern(), "fire_watch": bell(), "hunting_lodge": lodge(), "forester_lodge": forester(), "levee": levee()},
        "policy": {"wild_wardens": eye()},
        "effect": {"prepared": bell()},
        "dilemma": {"mud_bill": waves(house(), 11, "e"), "green_shoots": sapling("l"), "cold_hearths": flake(), "dam_across_the_stream": beaver(), **meets},
        "deed": {"come_high_water": cart(), "friends_with_teeth": wolf()},
        "feature": {"stumps": stump(), "saplings": sapling(), "charred": charred(), "beaver_dam": dam()},
        "wildness": {"gentle": leaf(), "normal": wild(), "harsh": flame()},
        "cover": {"none": none(), "flood": waves(Icon(), 6), "silt": waves(Icon(), 6, "e"), "fire": flame(), "ash": charred()},
        "trouble": {"flooded": flood(), "parched": drought(), "swarmed": locust(), "snowed_in": flake(), "storm_tossed": gale(), "wolves": wolf(), "bears": life.bear()},
        "beast": {"deer": deer(), "boar": boar(), "wolves": wolf(), "bears": life.bear(), "beavers": beaver()},
        "legend": legends,
        "legend_fate": {"wild": prints(), "hunted": spear(), "tamed": heart(), "spared": leaf()},
    }
