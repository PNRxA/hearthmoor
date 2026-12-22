"""Icons for faiths, their tenets, agents and their errands."""

import ui_icons_goods as goods
import ui_icons_ideas as ideas
import ui_icons_life as life
import ui_icons_verbs as verbs
import ui_parts as parts
from ui_kit import Icon


# --- the six faiths --------------------------------------------------------------------------------------------------------

def kept_flame():
    """A flame in a shallow bowl."""
    return Icon().art("""
    ......i.....
    .....ii.....
    .....iii....
    ...i.iiii...
    ..ii.iyii...
    ..iiiiyyii..
    ..iiyyyyii..
    ..iiyYYyii..
    ...iyYYyi...
    """, 2, 0).art("""
    gggggggggggg
    .gggggggggg.
    ..gggggggg..
    .....gg.....
    ...gggggg...
    """, 2, 10, cut=True)


def long_river():
    """A stream winding down from the hills."""
    return Icon().ell("a", 7.5, 7.5, 7.2, lv=1).poly("a", [(6, 1), (9, 1), (12, 4), (10, 7), (6, 9), (6, 11), (10, 14), (4, 14), (2, 11), (4, 8), (8, 6), (8, 4)], cut=True, lv=5)


def quiet_orchard():
    """A round tree with fruit."""
    return Icon().rect("w", 6, 10, 3, 5).rect("w", 4, 14, 7, 1).ell("f", 7.5, 6, 6.4, 5.4, cut=True).ell("r", 4.5, 6, 1.2, lv=3).ell("r", 9.5, 4, 1.2, lv=3).ell("r", 10.5, 8, 1.2, lv=3).ell("r", 6.5, 9, 0.9, lv=3)


def many_doors():
    """An open door in an open door."""
    return Icon().art("""
    ...vvvvvv...
    ..vvvvvvvv..
    .vvvvvvvvvv.
    vvvvvvvvvvvv
    vvvvvvvvvvvv
    vvvvvvvvvvvv
    vvvvvvvvvvvv
    vvvvvvvvvvvv
    vvvvvvvvvvvv
    vvvvvvvvvvvv
    vvvvvvvvvvvv
    vvvvvvvvvvvv
    vvvvvvvvvvvv
    """, 2, 1).art("""
    ..VVVV..
    .VVVVVV.
    VVVVVVVV
    VVVVVVVV
    VVVVVVVV
    VVVVVVVV
    VVVVVVVV
    VVVVVVVV
    VVVVVVVV
    """, 4, 5, cut=True).art("""
    .yy.
    yYYy
    yYYy
    yYYy
    yYYy
    yYYy
    """, 6, 8, cut=True)


def patient_stone():
    """Three stones on top of each other, in no hurry."""
    return Icon().ell("s", 7.5, 12.5, 6.6, 2.4).ell("s", 7.5, 8, 4.8, 2, cut=True).ell("s", 7.5, 4, 3, 1.8, cut=True).line("f", 11, 14, 13, 11).dot("f", (13, 10), (12, 11))


def wider_sky():
    """A bright star over the horizon."""
    return Icon().ell("b", 7.5, 7.5, 7.2, lv=1).art("""
    .....g.....
    .....g.....
    ....ggg....
    .g..ggg..g.
    ..ggggggg..
    ggggg+ggggg
    ..ggggggg..
    .g..ggg..g.
    ....ggg....
    .....g.....
    .....g.....
    """, 2, 2, cut=True).dot("Y", (3, 11), (12, 3), (11, 12))


# --- agents ----------------------------------------------------------------------------------------------------------------

def agent():
    """A hat, a collar, and nobody in particular."""
    return Icon().art("""
    ....SSSSSS....
    ...SSSSSSSS...
    ...SSSSSSSS...
    ...rrrrrrrr...
    SSSSSSSSSSSSSS
    .SSSSSSSSSSSS.
    ...kkkkkkkk...
    ...kyykkyyk...
    ...kkkkkkkk...
    ..SSkkkkkkSS..
    .SSSSkkkkSSSS.
    SSSSSSkkSSSSSS
    SSSSSSSSSSSSSS
    """)


def purse():
    """A pouch, tied, and a coin that got away."""
    return Icon().art("""
    ..eee.eee...
    ...eeeee....
    ...ggggg....
    ...eeeee....
    ..eeeeeee...
    .eeeeeeeee..
    eeeeeeeeeee.
    eeeeeeeeeee.
    eeeeeeeeeee.
    eeeeeeeeeee.
    .eeeeeeeee..
    ..eeeeeee...
    """, 1, 2, swap={"e": "w"}).ell("g", 12, 12, 2.6, cut=True).dot("G", (12, 11), (12, 12), (12, 13))


def whisper():
    """A mouth behind a hand's worth of words."""
    return Icon().art("""
    .pppppppppppp.
    pppppppppppppp
    ppkkppkkppkkpp
    ppkkppkkppkkpp
    pppppppppppppp
    .pppppppppppp.
    ...ppp........
    ..ppp.........
    .pp...........
    """, 1, 1).dot("r", (11, 11), (12, 11), (10, 12), (13, 12), (11, 13), (12, 13)).rect("r", 9, 11, 6, 2, cut=True)


def loose_cog():
    ic = parts.gear(Icon(), "m", 6.5, 6.5, 6, hole=1.8)
    return ic.rect("r", 11, 10, 3, 2, cut=True).rect("m", 12, 12, 1, 4)


def notes():
    """Somebody else's homework."""
    return Icon().art(parts.BOOK, 1, 5).line("n", 14, 0, 8, 8, 2, cut=True).dot("k", (7, 9))


def guard():
    return Icon().art(parts.SHIELD).ell("p", 7.5, 7, 4, 2.4, cut=True).ell("b", 7.5, 7, 1.6, cut=True).dot("k", (7, 7), (8, 7))


# --- tenets ----------------------------------------------------------------------------------------------------------------

def bell():
    return Icon().art("""
    ......gg......
    .....gggg.....
    ....gggggg....
    ...gggggggg...
    ...gggggggg...
    ...gggggggg...
    ...gggggggg...
    ..gggggggggg..
    ..gggggggggg..
    .gggggggggggg.
    gggggggggggggg
    """, 1, 1).rect("G", 7, 13, 2, 2, cut=True)


def pillow():
    return Icon().art("""
    b............b
    bbbbbbbbbbbbbb
    .bbbbbbbbbbbb.
    .bbbbbbbbbbbb.
    .bbbbbbbbbbbb.
    .bbbbbbbbbbbb.
    bbbbbbbbbbbbbb
    b............b
    """, 1, 7, swap={"b": "p"}).rect("y", 9, 1, 5, 1).line("y", 13, 1, 9, 5).rect("y", 9, 5, 5, 1).rect("y", 3, 2, 3, 1).line("y", 5, 2, 3, 4).rect("y", 3, 4, 3, 1)


def bowl():
    return Icon().line("n", 5, 1, 4, 4).line("n", 8, 0, 7, 4).line("n", 11, 1, 10, 4).ell("o", 7.5, 7, 6, 1.6).art("""
    wwwwwwwwwwwwww
    .wwwwwwwwwwww.
    .wwwwwwwwwwww.
    ..wwwwwwwwww..
    ...wwwwwwww...
    ....wwwwww....
    """, 1, 8, cut=True)


def question():
    return Icon().art("""
    ..gggggg..
    .gggggggg.
    ggg....ggg
    ggg....ggg
    .......ggg
    ......ggg.
    ....gggg..
    ....ggg...
    ....ggg...
    ..........
    ....ggg...
    ....ggg...
    ....ggg...
    """)


def soap():
    return Icon().art("""
    .cccccccccc.
    cccccccccccc
    cccccccccccc
    cccccccccccc
    .cccccccccc.
    """, 1, 10).ell("B", 4, 6, 2.6, cut=True).ell("B", 10, 5, 3.4, cut=True).ell("B", 6, 2, 1.6, cut=True).dot("Y", (3, 5), (9, 4), (6, 1))


def boot():
    return Icon().art("""
    ..wwwwww....
    ..wwwwww....
    ..tttttt....
    ..wwwwww....
    ..wwwwww....
    ..wwwwww....
    ..wwwwwww...
    ..wwwwwwwww.
    ..wwwwwwwwww
    ..wwwwwwwwww
    ..dddddddddd
    ..ddd...dddd
    """, 1, 2)


def roots():
    return Icon().ell("f", 7.5, 3.4, 5, 3.2).rect("w", 6, 6, 4, 4, cut=True).line("w", 7, 9, 2, 14, 2).line("w", 8, 9, 13, 14, 2).line("w", 7, 9, 7, 15, 2).line("w", 5, 11, 1, 11).line("w", 10, 11, 14, 11)


def porch():
    """Two swords in a rack, hilts up."""
    ic = Icon()
    for x in (3, 10):
        ic.rect("m", x, 5, 3, 9).rect("g", x - 2, 4, 7, 1, cut=True).rect("w", x, 1, 3, 3).rect("g", x, 0, 3, 1)
    return ic.rect("w", 1, 9, 14, 3, cut=True).dot("g", (2, 10), (13, 10))


# --- odds and ends -----------------------------------------------------------------------------------------------------------

def candles():
    """What a town keeps, whatever it keeps."""
    return Icon().rect("p", 2, 8, 3, 7).rect("p", 11, 8, 3, 7).rect("p", 6, 5, 4, 10, cut=True).dot("i", (3, 6), (3, 7), (12, 6), (12, 7), (7, 3), (8, 3), (7, 4), (8, 4)).dot("y", (3, 5), (12, 5), (7, 1), (7, 2), (8, 2))


def kettle():
    return Icon().ring("S", 7.5, 5, 4.4, 1).ell("S", 7.5, 10, 6, 4.6, cut=True).rect("S", 5, 5, 6, 2, cut=True).line("S", 13, 9, 15, 6, 2).dot("i", (4, 15), (7, 15), (10, 15))


def mug():
    return Icon().ring("w", 12, 9, 3, 1).rect("w", 2, 5, 9, 10, cut=True).rect("n", 1, 3, 11, 3, cut=True).rect("m", 2, 8, 9, 1).rect("m", 2, 12, 9, 1)


def two_notes():
    return Icon().art("""
    .bbbb..
    .b..b..
    .b..b..
    bb.bb..
    bb.bb..
    """, 0, 2).art("""
    .rrrr
    .r..r
    .r..r
    rr.rr
    rr.rr
    """, 9, 8, swap={"r": "q"}).line("S", 11, 2, 4, 13)


def all_icons():
    v = verbs.verbs()
    faith = {"kept_flame": kept_flame(), "long_river": long_river(), "quiet_orchard": quiet_orchard(), "many_doors": many_doors(),
             "patient_stone": patient_stone(), "wider_sky": wider_sky()}
    tenet = {"open_table": bowl(), "honest_measure": goods.services()["trade"], "morning_bells": bell(), "late_mornings": pillow(),
             "long_memory": Icon().art(parts.SCROLL), "asked_questions": question(), "clean_hands": soap(), "swords_at_the_door": porch(),
             "wandering_feet": boot(), "deep_roots": roots()}
    stance = {"tolerance": ideas.handshake(), "fervour": Icon().art(parts.FLAME)}
    mission = {"watch": v["eye"], "borrow": notes(), "purse": purse(), "unrest": whisper(), "sabotage": loose_cog(), "guard": guard()}
    dilemma = {"two_hymns": two_notes(), "forty_pilgrims": kettle(), "honest_spy": agent(), "loose_talk": mug()}
    deed = {"a_song_everywhere": life.note(), "nobody_saw_a_thing": agent()}
    return {"faith": faith, "tenet": tenet, "faith_stance": stance, "mission": mission, "dilemma": dilemma, "deed": deed,
            "unit": {"pilgrim": ideas.shell_and_staff()}, "": {"faith": candles(), "agent": agent(), "captive": life.key()}}
