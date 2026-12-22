"""Icons for governors, towns, deeds and the newer dilemmas. Most reuse an emblem players already know."""

import ui_icons_goods as goods
import ui_icons_ideas as ideas
import ui_icons_verbs as verbs
import ui_icons_works as works
import ui_parts as parts
from ui_kit import Icon


def laurel(middle=None):
    ic = Icon().art("""
    ..ll......ll..
    .lll......lll.
    llll......llll
    lll.l....l.lll
    ll.ll....ll.ll
    .lll......lll.
    llll......llll
    lll.l....l.lll
    .l.lll..lll.l.
    ..lllll.llll..
    ...lll..lll...
    .....ll.l.....
    """, 1, 2, swap={"l": "g"}).rect("r", 6, 13, 4, 2, cut=True)
    return ic.add(middle, 0, 0) if middle else ic


def governor():
    """A chain of office over good cloth."""
    return Icon().art("""
    ...rrrrrrrr...
    ..rrrrrrrrrr..
    .rrrrrrrrrrrr.
    rrrrrrrrrrrrrr
    rrrrrrrrrrrrrr
    rrrrrrrrrrrrrr
    rrrrrrrrrrrrrr
    .rrrrrrrrrrrr.
    """, 1, 6).art("""
    g........g
    gg......gg
    .gg....gg.
    ..gggggg..
    ....gg....
    ...g++g...
    ...gggg...
    """, 3, 5, cut=True).ell("h", 7.5, 3.5, 3, 3, cut=True)


def bear():
    return Icon().ell("w", 4, 4, 2.4).ell("w", 11, 4, 2.4).ell("w", 7.5, 8.5, 6, 5.6, cut=True, lv=2).ell("t", 7.5, 10.5, 3, 2.4, cut=True).rect("k", 6, 9, 3, 2).dot("k", (4, 7), (10, 7))


def elephant():
    return Icon().ell("s", 8.5, 7, 5.6, 5, lv=3).ell("S", 12, 7, 2.6, 4, cut=True, lv=3).rect("s", 4, 9, 3, 5, lv=3).line("s", 4, 13, 2, 14, 2, lv=3).line("p", 7, 11, 10, 13).dot("k", (6, 6))


def goat():
    return Icon().ell("p", 7, 9.5, 5, 3).rect("p", 3, 11, 2, 4).rect("p", 9, 11, 2, 4).ell("p", 12, 6.5, 2.4, 2, cut=True).line("S", 11, 4, 9, 1, 2).dot("k", (12, 6)).rect("p", 12, 9, 1, 3)


def cat():
    return Icon().ell("o", 7.5, 9, 5.4, 4.8).poly("o", [(2, 7), (3, 1), (7, 5)]).poly("o", [(13, 7), (12, 1), (8, 5)]).dot("k", (5, 8), (10, 8), (5, 9), (10, 9)).dot("c", (7, 10), (8, 10)).rect("O", 7, 5, 2, 2)


def wolf():
    return Icon().poly("S", [(1, 1), (6, 5), (9, 5), (14, 1), (14, 8), (9, 14), (6, 14), (1, 8)], lv=3).poly("s", [(5, 8), (10, 8), (9, 13), (6, 13)], cut=True).dot("y", (4, 7), (5, 7), (10, 7), (11, 7)).rect("k", 7, 12, 2, 2)


def basket():
    return Icon().ring("w", 7.5, 7, 5.4, 1).ell("p", 7.5, 7.5, 4.4, 2.6, cut=True).ell("h", 6, 7, 1.6).art("""
    wwwwwwwwwwwwww
    wdwdwdwdwdwdwd
    .dwdwdwdwdwdw.
    .wdwdwdwdwdwd.
    ..wwwwwwwwww..
    """, 1, 9, cut=True)


def rope():
    return Icon().ring("t", 7.5, 8, 6, 2).ring("t", 7.5, 8, 3, 1, cut=True).line("t", 12, 12, 15, 15, 2)


def note():
    return Icon().rect("b", 6, 2, 2, 10).rect("b", 12, 1, 2, 9).poly("b", [(6, 2), (14, 0), (14, 3), (6, 5)]).ell("b", 5, 12, 2.4, 2).ell("b", 11, 10, 2.4, 2)


def key():
    return Icon().ring("g", 4.5, 5, 3.6, 2).line("g", 7, 7, 13, 13, 2).line("g", 11, 13, 13, 11, 1).line("g", 9, 11, 11, 9, 1)


def painting():
    return Icon().rect("g", 1, 1, 14, 14).rect("b", 3, 3, 10, 10, cut=True).ell("h", 7.5, 7, 2.6, 3).rect("r", 5, 10, 6, 3).dot("r", (8, 7), (9, 7))


def sheets():
    return Icon().rect("p", 5, 1, 9, 11).rect("p", 1, 4, 10, 11, cut=True).rect("S", 3, 6, 6, 1).rect("S", 3, 8, 5, 1).rect("S", 3, 10, 6, 1).rect("r", 3, 12, 3, 2)


def candle():
    return Icon().rect("p", 5, 7, 6, 8).rect("y", 7, 2, 2, 4).dot("i", (7, 5), (8, 5), (7, 1)).rect("G", 3, 14, 10, 2, cut=True)


def fountain():
    return Icon().rect("s", 6, 6, 4, 7).ell("s", 7.5, 13, 6.4, 2, cut=True).ell("s", 7.5, 7, 4, 1.4, cut=True).line("a", 7, 5, 3, 3).line("a", 8, 5, 12, 3).line("a", 7, 5, 7, 0, 2).dot("a", (2, 5), (13, 5), (2, 6), (13, 6))


def lamp():
    return Icon().rect("S", 7, 6, 2, 9).rect("S", 5, 14, 6, 2).rect("y", 5, 2, 6, 5, cut=True).rect("M", 4, 0, 8, 2).rect("M", 4, 7, 8, 1)


def clock():
    return Icon().ell("g", 7.5, 7.5, 7).ell("p", 7.5, 7.5, 5, cut=True).line("k", 7, 7, 7, 4).line("k", 7, 8, 10, 8)


def planks():
    return goods.resources()["planks"]


def all_icons():
    r, sv, b, u = goods.resources(), goods.services(), works.buildings(), works.units()
    sky = goods.seasons_and_sky()
    v, t, p = verbs.verbs(), ideas.techs(), ideas.policies()
    trait = {
        "green_fingered": t["agriculture"], "penny_wise": r["gold"], "bookish": sv["learning"], "reveller": r["ale"], "drillmaster": u["spearman"],
        "scaffolder": v["build"], "haggler": sv["trade"], "stargazer": v["star"], "soot_stained": works.anvil_hammer(), "woodwise": goods.tree(),
        "bonesetter": sv["health"], "matchmaker": v["happiness"], "night_owl": v["eye"], "squirrel": b["storehouse"], "dandy": ideas.ring_box(), "mender": v["repair"],
    }
    plea = {"raise": r["gold"], "supper": r["food"], "books": sv["learning"], "roof": b["house"], "tools": r["tools"], "leave": sky["season"]["summer"]}
    focus = {"farming": Icon().art(parts.WHEAT), "crafts": works.anvil_hammer(), "trade": r["gold"], "learning": sv["learning"], "fortress": v["armor"], "arts": sv["leisure"]}
    project = {
        "village_green": b["garden"], "common_ovens": b["brickworks"], "timber_yard": r["wood"], "notice_board": sheets(), "root_cellar": b["storehouse"],
        "palisade": b["wall"], "paved_square": r["stone"], "boardwalk": planks(), "new_ballad": note(), "common_woodpile": r["wood"], "public_works": v["builders"],
        "guest_house": b["house"], "weigh_house": sv["trade"], "watch_bell": b["watchtower"], "bandstand": note(), "almshouse": sv["health"],
        "drained_streets": sv["water"], "causeway": v["road"], "covered_arcade": b["market"], "guild_row": works.anvil_hammer(), "muster_field": u["militia"],
        "grand_games": laurel(), "town_clock": clock(), "street_lamps": lamp(), "printing_house": sheets(), "grand_fountain": fountain(),
    }
    deed = {
        "round_the_world": v["explore"], "five_hundred_hearths": Icon().art(parts.FLAME), "ten_allies_trade": u["caravan"], "the_long_table": ideas.handshake(),
        "quiet_roads": v["road"], "three_wonders": ideas.pyramid(), "crown_of_towns": v["crown"], "every_page_turned": Icon().art(parts.BOOK, 2, 3),
    }
    dilemma = {
        "foundling": basket(), "foundling_grown": v["star"], "twin_inventors": parts.gear(Icon(), "m", 7.5, 7.5, 6.6, hole=2.2), "rightful_owner": r["tools"],
        "debt_repaid": r["food"], "wedding_oak": ideas.ring_box(), "same_rope": rope(), "bear_in_market": bear(), "long_tailed_star": ideas.falling_star(),
        "sit_down": t["mining"], "frost_fair": sky["season"]["winter"], "low_wells": b["well"], "goat_border": goat(), "gift_that_eats": elephant(),
        "prisoner": key(), "long_list": candle(), "two_chairs": governor(), "missing_silver": cat(), "millers_thumb": b["windmill"], "singing_well": note(),
        "wolves": wolf(), "pamphlets": sheets(), "painters_bill": painting(), "blossom_fair": sky["season"]["spring"], "midsummer_fires": Icon().art(parts.FLAME),
        "harvest_home": ideas.pumpkin(), "winter_lights": candle(),
    }
    return {"trait": trait, "plea": plea, "focus": focus, "project": project, "deed": deed, "dilemma": dilemma,
            "": {"governor": governor(), "laurel": laurel(), "prestige": laurel(Icon().art(".y.\nyyy\n.y.", 6, 5)), "chronicle": Icon().art(parts.BOOK, 2, 3), "hall": b["town_center"]}}
