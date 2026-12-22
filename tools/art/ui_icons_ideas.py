"""Icons for techs, branches, policies, ages, categories, dilemmas, relations and effects."""

import ui_icons_goods as goods
import ui_icons_works as works
import ui_parts as parts
from ui_kit import Icon


def sprout():
    return Icon().art("""
    ........fff..
    .fff...fffff.
    fffff..fffff.
    ffffff.ffff..
    .fffff.ff....
    ...fffff.....
    ......f......
    ......f......
    ......f......
    """, 1, 2).art("""
    ...eeeeeee...
    .eeeeeeeeeee.
    eeeeeeeeeeeee
    .EEEEEEEEEEE.
    """, 1, 10, cut=True)


def cow():
    return Icon().art("""
    pp..........pp
    pp..........pp
    .pppnnwwnnppp.
    ...nnnwwnnn...
    .wwnnnwwnnnww.
    .wwnnnwwnnnww.
    ...nknwwnkn...
    ...nnnwwnnn...
    ...nnwwwwnn...
    ...cccccccc...
    ...cckcckcc...
    ...cccccccc...
    ....cccccc....
    """)


def saw():
    return Icon().art("""
    ..............
    wwww..........
    w..wwmm.......
    w...wmmmmmm...
    w...wmmmmmmmmm
    ww..wmmmmmmmmm
    .wwwwmmmmmmmmm
    ..wwwm.m.m.m.m
    """, 1, 2).art("""
    ttttttttttttt
    wwwwwwwwwwwww
    ddddddddddddd
    """, 1, 12)


def amphora():
    return Icon().art("""
    ...OOOOOO...
    ....OOOO....
    .OOOOOOOOOO.
    .O.OOOOOO.O.
    .O.OOOOOO.O.
    .OOOOOOOOOO.
    ..kkpkkpkk..
    ..pkkpkkpk..
    ..OOOOOOOO..
    ..OOOOOOOO..
    ...OOOOOO...
    ....OOOO....
    ...OOOOOO...
    """)


def compass():
    return Icon().ell("g", 7.5, 7.5, 6.6).ell("p", 7.5, 7.5, 4.9).art("""
    .......r
    .....rr.
    ...rrr..
    ..krrr..
    ..nnk...
    .nnn....
    .nn.....
    n.......
    """, 4, 4).dot("G", (7, 3), (8, 3), (7, 12), (8, 12), (3, 7), (3, 8), (12, 7), (12, 8))


def campfire():
    return Icon().art(parts.FLAME, 2, 0).art("""
    ww..........ww
    .wwwww..wwwww.
    ...wwwwwwww...
    .wwwww..wwwww.
    ww..........ww
    """, 1, 10, cut=True)


def trowel():
    return Icon().art("""
    ssssss.ssssss
    ssssss.ssssss
    .............
    sss.ssssss.ss
    sss.ssssss.ss
    """, 1, 10).art("""
    mm...........
    mmmm.........
    mmmmmmm......
    .mmmmmmm.....
    .mmmmmmm.....
    ..mmmmmm.....
    ..mmmmmmMM...
    ........MMMww
    ..........www
    ...........ww
    """, 1, 1, cut=True)


def ingots():
    bar = """
    .ooooo.
    ooYyooo
    ooooooo
    OOOOOOO
    """
    return Icon().art("i...i\n.i.i.\n.i..i", 5, 1).art(bar, 4, 4).art(bar, 1, 10, cut=True).art(bar, 8, 10, cut=True)


def kiln():
    return works.buildings()["brickworks"]


def quill():
    return Icon().art("""
    .........nnnn
    .......nnnnnn
    ......nnnn-nn
    .....nnnn-nn.
    .....nnn-nnn.
    ....nnn-nnn..
    ....nn-nnn...
    ....n-nn.....
    ....-n.......
    ...g.........
    ..k..........
    """, 2, 1).art("""
    .MMMM.
    MkkkkM
    MMMMMM
    MMMMMM
    .MMMM.
    """, 1, 10, cut=True)


def yarn():
    return Icon().line("w", 1, 1, 7, 7).line("w", 14, 1, 8, 7).dot("g", (1, 1), (14, 1)).ell("r", 7.5, 9.5, 5.2, 4.8, cut=True).art("""
    ...ccc.....
    .cc...cc...
    c....cc.cc.
    ...cc..c...
    .cc...c...c
    c....c..cc.
    ...cc.cc...
    """, 3, 7, swap={"c": "C"}).line("r", 9, 14, 14, 14)


def hops():
    return Icon().rect("f", 7, 1, 2, 2).art("fff...fff\n.fffffff.\n..fffff..", 3, 2).art("""
    .lll..lll.
    llllllllll
    lll-ll-lll
    .-lllllll-
    lllllllll.
    ll-lll-lll
    .-llll-ll.
    .llllllll.
    ..l-ll-l..
    ...llll...
    ....ll....
    """, 3, 4, cut=True)


def owl():
    return Icon().art("""
    ww........ww
    wwwwwwwwwwww
    wwwwwwwwwwww
    wnnnnwwnnnnw
    wnkknwwnkknw
    wnkknggnkknw
    wnnnnggnnnnw
    wwttwwwwttww
    wttttttttttw
    wwtt-tt-ttww
    .wwttttttww.
    ..wwwwwwww..
    ...gg..gg...
    """)


def millstone():
    return Icon().ell("S", 7.5, 11, 6.4, 2.6).ell("s", 7.5, 8, 6.4, 3, cut=True).ell("k", 7.5, 7.6, 1.3, 0.6).line("w", 11, 1, 11, 7, 2, cut=True).art(
        "ttt\n.ttt", 3, 1).dot("t", (4, 4), (6, 5), (3, 14), (1, 13), (13, 14))


def hole_coin():
    ic = Icon().ell("g", 9.5, 9.5, 4.9).rect("k", 8, 8, 3, 3)
    return ic.ell("g", 5.5, 5.5, 4.3, cut=True).rect("k", 5, 5, 2, 2).dot("G", (5, 3), (6, 3), (5, 8), (6, 8), (3, 5), (3, 6), (8, 5), (8, 6))


def ship():
    return Icon().rect("w", 7, 1, 1, 11).art("""
    .nnnnn...
    .nnnnnnn.
    .nnrrnnnn
    .nnrrnnnn
    .nnnnnnnn
    .nnnnnnn.
    .nnnnn...
    """, 6, 2).art("""
    ...n
    ..nn
    .nnn
    nnnn
    nnnn
    """, 2, 4).art("""
    ww..........ww
    wwwwwwwwwwwwww
    .wwwwgwwgwwww.
    ..wwwwwwwwww..
    """, 1, 10, cut=True).art("aa.aaa.aaa.aaa", 1, 14, cut=True)


def shell_and_staff():
    return Icon().line("w", 12, 1, 3, 14, 2).ring("w", 12, 2, 1.6, 1).art("""
    ...ooooo...
    .ooOoOoOoo.
    ooOooOooOoo
    oOoooOoooOo
    ooOooOooOoo
    .ooOoOoOoo.
    ..ooOOOoo..
    ...ooooo...
    ..ooo.ooo..
    """, 1, 4, cut=True)


def praying():
    ic = Icon()
    for x, y in ((7, 1), (8, 1), (7, 2), (8, 2), (2, 3), (3, 4), (13, 3), (12, 4), (1, 7), (2, 7), (14, 7), (13, 7), (4, 1), (11, 1)):
        ic.dot("g", (x, y))
    return ic.art("""
    ...hh...
    ..hhhh..
    ..hhhh..
    ..hhhh..
    .hhhhhh.
    .hhhhhh.
    .hhhhhh.
    bbbbbbbb
    bbbbbbbb
    .bbbbbb.
    """, 4, 4, cut=True).line("k", 8, 5, 8, 10)


def aqueduct():
    return Icon().art("""
    aaaaaaaaaaaaaa
    aa+aaa+aaa++aa
    ssssssssssssss
    ssssssssssssss
    sss..ssss..sss
    ss....ss....ss
    ss....ss....ss
    ss....ss....ss
    ss....ss....ss
    ss....ss....ss
    ss....ss....ss
    """).art("a\na\na\na\na\na\na", 14, 5).art("aaa\n.aa", 12, 12)


def crane():
    """A lever: a boulder balanced over a fulcrum."""
    return Icon().art("""
    ...qq...
    ..qqqq..
    .qqqqqq.
    qqqqqqqq
    """, 5, 10).line("w", 1, 11, 14, 5, 2, cut=True).ell("s", 4, 5.5, 3, cut=True).dot("r", (12, 1), (12, 2), (11, 2), (13, 2), (12, 3))


def rotation():
    ic = Icon()
    ic.art("""
    ....ffffff....
    ..fffffffff.f.
    .fff.....fffff
    .ff.......ffff
    ff.......fffff
    ff............
    .f............
    """, 1, 1).art("""
    ............o.
    ............oo
    ooooo.......oo
    oooo.......oo.
    ooooo.....ooo.
    .o.ooooooooo..
    ....oooooo....
    """, 1, 8)
    return ic.art("g.g.g\nggggg\n.ggg.\n.ggg.\n..g..", 5, 5)


def two_masks():
    return works.buildings()["theatre"]


def cogs():
    ic = Icon()
    parts.gear(ic, "g", 5.5, 5.5, 5, hole=1.4)
    parts.gear(ic, "m", 11, 11, 4, hole=1, teeth=7, cut=True)
    return ic


def crowned_coin():
    return Icon().ell("g", 7.5, 7.5, 6.8).ell("G", 7.5, 7.5, 5.2).art("""
    y.y.y.y
    yyyyyyy
    yyyyyyy
    .......
    yyyyyyy
    """, 4, 5, swap={"y": "d"})


def guild_sign():
    return Icon().rect("M", 1, 1, 13, 1).rect("M", 1, 1, 1, 4).rect("M", 5, 2, 1, 2).rect("M", 10, 2, 1, 2).art("""
    .rrrrrrrrr.
    rrrrrrrrrrr
    rrrgggggrrr
    rrrgggggrrr
    rrrrrwrrrrr
    rrrrrwrrrrr
    rrrrrwrrrrr
    rrrrrwrrrrr
    .rrrrrrrrr.
    ..rrrrrrr..
    """, 2, 4, cut=True)


def column():
    return Icon().art("""
    pppppppppppp
    pp.pppppp.pp
    .pppppppppp.
    ..pp-pp-pp..
    ..pp-pp-pp..
    ..pp-pp-pp..
    ..pp-pp-pp..
    ..pp-pp-pp..
    ..pp-pp-pp..
    ..pppppppp..
    .pppppppppp.
    pppppppppppp
    """)


def bomb():
    return Icon().ell("S", 6.5, 9, 5).dot("S", (4, 7), (5, 6), (4, 8), (5, 7), lv=5).rect("M", 8, 4, 3, 2, cut=True).line("w", 10, 3, 12, 2).art(
        "y.y\n.Y.\ny.y", 12, 1)


def planet():
    return Icon().ell("v", 7.5, 7.5, 4.6).dot("v", (5, 5), (6, 5), (5, 6), lv=5).art("""
    ............gg
    ..........ggg.
    ............g.
    ..........gg..
    ........ggg...
    .....gggg.....
    ..gggg........
    .gg...........
    gggg..........
    """, 1, 4).dot("y", (2, 2), (13, 13), (12, 1))


def potion():
    return Icon().art("""
    ....wwww....
    ....wwww....
    ...BBBBBB...
    ....B..B....
    ....B..B....
    ...B....B...
    ..B......B..
    .BrrrrrrrrB.
    .Brr+rrrrrB.
    .Br+rrrrrrB.
    .BrrrrrrrrB.
    ..BBBBBBBB..
    """).rect("B", 6, 5, 4, 2, lv=5).rect("B", 5, 7, 6, 1, lv=5).rect("B", 4, 8, 8, 1, lv=5).dot("n", (8, 9), (8, 10), (8, 11), (7, 10), (9, 10))


def engine():
    ic = Icon().rect("q", 10, 3, 3, 8).ell("n", 9, 2, 2, 1.4).ell("n", 5, 1.5, 1.4, 1)
    ic.art("""
    MMMMMMMMMMMMM
    MMMMMMMMMMMMM
    MMMMMMMMMMMMM
    MMMMMMMMMMMMM
    MMMMMMMMMMMMM
    """, 1, 10, cut=True)
    return parts.gear(ic, "g", 6, 9.5, 4.8, hole=1.4, cut=True)


def lamp():
    """The lamp of learning."""
    return Icon().art(parts.SMALL_FLAME, 8, 0).art("""
    ............g.
    gg..gggg...ggg
    g.gggggggggggg
    g.gggggggggggg
    gggggggggggg..
    ..gggggggg....
    ....gggg......
    ...gggggg.....
    """, 1, 7, cut=True)


def enlightenment():
    ic = Icon()
    for x, y in ((7, 0), (8, 0), (7, 1), (8, 1), (1, 3), (2, 4), (14, 3), (13, 4), (4, 1), (11, 1), (5, 2), (10, 2), (7, 14), (8, 14), (4, 13), (11, 13),
                 (2, 11), (13, 11), (7, 15), (8, 15)):
        ic.dot("g", (x, y))
    return ic.art("""
    ....nnnnnn....
    ..nnnbbbbnnn..
    nnnnbbkkbbnnnn
    nnnnbbkkbbnnnn
    ..nnnbbbbnnn..
    ....nnnnnn....
    """, 1, 5, cut=True).dot("n", (7, 6))


def castle():
    return Icon().line("d", 8, 1, 8, 3).art("rrr", 9, 1).art("""
    ....s.ss.s....
    ....ssssss....
    s.s.ssssss.s.s
    
    sss.sskkss.sss
    ssssssssssssss
    skssssssssssks
    ssssskkkksssss
    sssskkMkkkssss
    sssskkMkkkssss
    sssskkMkkkssss
    """, 1, 4)


def bow_and_arrow():
    return Icon().art(parts.BOW)


def strongbox():
    return goods.chest()


def techs():
    t = {}
    t["agriculture"] = sprout()
    t["animal_husbandry"] = cow()
    t["carpentry"] = saw()
    t["pottery"] = amphora()
    t["mining"] = Icon().art(parts.PICK, cut=True)
    t["wayfinding"] = compass()
    t["archery"] = Icon().art("""
    .rr.nn.rr..
    .rr.nn.rr..
    .rr.nn.rr..
    ..w..w.w...
    """, 3, 1).art("""
    wwwwwwww
    dddddddd
    wwwwwwww
    wwwwwwww
    wggggggw
    wwwwwwww
    wwwwwwww
    wwwwwwww
    .dddddd.
    """, 4, 5, cut=True)
    t["storytelling"] = campfire()
    t["masonry"] = trowel()
    t["bronze_working"] = ingots()
    t["kilns"] = kiln()
    t["writing"] = quill()
    t["trade"] = handshake()
    t["weaving"] = yarn()
    t["brewing"] = hops()
    t["herbalism"] = Icon().art(parts.LEAF, cut=True)
    t["horseback_riding"] = works.horse("t", bridle=False)
    t["iron_working"] = Icon().art("y..y.y\n.y.y..", 5, 1).rect("M", 3, 4, 10, 2).rect("i", 8, 4, 4, 2).rect("y", 9, 4, 2, 1).art(parts.ANVIL, 1, 7, cut=True)
    t["milling"] = millstone()
    t["currency"] = hole_coin()
    t["sailing"] = ship()
    t["philosophy"] = owl()
    t["theology"] = praying()
    t["aqueducts"] = aqueduct()
    t["engineering"] = crane()
    t["crop_rotation"] = rotation()
    t["drama"] = Icon().art("""
    pppp....pppp
    pppppppppppp
    pppppppppppp
    pkkkppppkkkp
    kpppkppkpppk
    pppppppppppp
    ppppp-pppppp
    pkkkkkkkkkkp
    ppkrrrrrrkpp
    .ppkrrrrkpp.
    ..ppkkkkpp..
    ....pppp....
    """, 2, 1).art("r\nrr\n.r\n.r", 0, 7).art(".r\nrr\nr.\nr.", 14, 7)
    t["education"] = works.mortarboard()
    t["machinery"] = cogs()
    t["chivalry"] = Icon().art(parts.SPEAR, 1, 1).art("""
    mmmmmmmmmm
    mbbbbggggm
    mbbbbggggm
    mbbbbggggm
    mggggbbbbm
    mggggbbbbm
    mggggbbbbm
    .mgggbbbm.
    ..mggbbm..
    ...mmmm...
    """, 5, 5, cut=True)
    t["coinage"] = crowned_coin()
    t["guilds"] = guild_sign()
    t["architecture"] = column()
    t["fortification"] = castle()
    t["banking"] = strongbox()
    t["gunpowder"] = bomb()
    t["astronomy"] = planet()
    t["medicine"] = potion()
    t["mechanisation"] = engine()
    t["enlightenment"] = enlightenment()
    return t


def handshake():
    return Icon().art("""
    bb..........rr
    bbb........rrr
    bbbb.hhhh.rrrr
    bbbbhhhhhhrrrr
    .bbhhhhHHHrrr.
    ..hhhhHHHHHr..
    ...hhHHhHHh...
    ....hHhHhHh...
    .....hhhhh....
    ......hhh.....
    """)


def scroll_sealed():
    return Icon().art(parts.SCROLL, 1, 1).ell("r", 11, 11, 3, cut=True).dot("g", (11, 11), (10, 10), (12, 10))


def drum():
    return Icon().line("w", 2, 1, 7, 5).line("w", 13, 1, 8, 5).dot("p", (2, 1), (13, 1)).art("""
    ..pppppppp..
    .pppppppppp.
    gggggggggggg
    rprrprrprrpr
    prpprpprpprp
    rrprrprrprrr
    gggggggggggg
    .gggggggggg.
    """, 2, 5, cut=True)


def medal():
    return Icon().art("""
    bbrr..rrbb
    .bbrrrrbb.
    .bbbrrbbb.
    ..bbbbbb..
    """, 3, 1).ell("g", 7.5, 9.5, 4.6, cut=True).art("""
    ..y..
    yyyyy
    .yyy.
    .y.y.
    """, 5, 8)


def policies():
    p = {}
    p["open_granaries"] = Icon().art("""
    ...gg.gg.g..
    ..ggggggggg.
    .tggggggggt.
    tttttttttttt
    .tttttttttt.
    .tttttttttt.
    ttttttttttt.
    tttttttttttt
    tttttttttttt
    tttttttttttt
    .tttttttttt.
    """, swap={"t": "z"}).art("g\ngg\ng", 7, 8).dot("G", (6, 9), (9, 9))
    p["corvee"] = Icon().art(parts.SHOVEL, 2, 1).art(parts.PICK, 1, 1, flip=True, cut=True)
    p["free_markets"] = Icon().art("""
    .nn.......nn.
    nnnn.....nnnn
    nnnnn...nnnnn
    nnnnnn.nnnnnn
    .nnnnn.nnnnn.
    ..nnnn.nnnn..
    ....n...n....
    """, 1, 2).ell("g", 7, 9.5, 4.2, cut=True).rect("G", 6, 8, 2, 4)
    p["conscription"] = drum()
    p["patronage"] = goods.services()["leisure"]
    p["meritocracy"] = medal()
    p["pilgrimage"] = shell_and_staff()
    p["frugality"] = Icon().art("""
    ..w......w..
    ...wwwwww...
    ....rrrr....
    ...wwwwww...
    ..wwwwwwww..
    .wwwwwwwwww.
    wwwbbbbwwwww
    wwwbbbbwwwww
    wwwbbbbwwwww
    wwwwwwwwwwww
    .wwwwwwwwww.
    ..wwwwwwww..
    """).dot("p", (4, 7), (6, 7), (9, 8), (4, 10), (7, 11), (9, 10))
    p["homesteading"] = Icon().art(parts.HOUSE, 1, 0).art("""
    t..t..t..t..t.
    tttttttttttttt
    t..t..t..t..t.
    tttttttttttttt
    t..t..t..t..t.
    """, 1, 10, cut=True)
    p["guild_charters"] = scroll_sealed()
    helm = """
    .mmmm.
    mmmmmm
    mmmmmm
    mkkkkm
    mmkkmm
    mmkkmm
    """
    p["standing_army"] = Icon().line("w", 2, 1, 2, 8).line("w", 13, 1, 13, 8).line("w", 7, 0, 7, 6).dot("m", (2, 1), (2, 2), (13, 1), (13, 2), (7, 0), (7, 1)).art(
        helm, 5, 4).art(helm, 1, 9, cut=True).art(helm, 9, 9, cut=True)
    p["public_health"] = Icon().art(parts.DROP, 2, 1).rect("n", 7, 7, 2, 6).rect("n", 5, 9, 6, 2)
    return p


def ages():
    a = {}
    a["hearth"] = Icon().art("""
    ssssssssssssss
    ssssssssssssss
    .ssssssssssss.
    .ssskkkkkksss.
    .sskkkkkkkkss.
    .sskkkkkkkkss.
    .sskkkkkkkkss.
    .sskkkkkkkkss.
    .sskkkkkkkkss.
    .sskkkkkkkkss.
    .sskkkkkkkkss.
    ssssssssssssss
    ssssssssssssss
    """, 1, 1).art(parts.SMALL_FLAME, 4, 5)
    a["bronze"] = Icon().art("""
    oooo....oooo
    ooooo..ooooo
    oooooooooooo
    ooooo+oooooo
    ooooo+oooooo
    oooooooooooo
    ooooo..ooooo
    oooo....oooo
    """, 2, 2, swap={"o": "O"}).rect("w", 7, 1, 2, 14, cut=True)
    a["iron"] = Icon().art(parts.SWORD, 1, 1, cut=True).art(parts.HAMMER, 1, 2, flip=True, cut=True)
    a["crown"] = Icon().art("""
    g.....gg.....g
    gg...gggg...gg
    ggg.gggggg.ggg
    gggggggggggggg
    gggggggggggggg
    ggrrggbbggrrgg
    ggrrggbbggrrgg
    gggggggggggggg
    nxnnxnnxnnxnnx
    nnnnnnnnnnnnnn
    """)
    a["reason"] = Icon().line("w", 7, 9, 3, 14).line("w", 7, 9, 11, 14).line("w", 7, 9, 7, 14).art("""
    ...........gg.
    .........ggggg
    .......ddggggg
    .....dddddggg.
    ...ggddddddg..
    .MMgggddd.....
    .MMMggg.......
    ..MMg.........
    """, 1, 2, cut=True).dot("y", (3, 2), (2, 3), (3, 3), (4, 3), (3, 4))
    return a


def simple():
    b, u, s = works.buildings(), works.units(), goods.services()
    branch = {"growth": Icon().art(parts.WHEAT), "industry": parts.gear(Icon(), "g", 7.5, 7.5, 6.6, hole=2.2), "society": s["leisure"],
              "warfare": crossed_swords()}
    category = {"civic": b["town_center"], "gathering": Icon().art(parts.AXE, 1, 2), "industry": works.anvil_hammer(), "military": b["armory"],
                "infrastructure": signpost(), "wonder": pyramid()}
    dilemma = {"refugees": bundle(), "harvest_festival": pumpkin(), "plague": plague_mask(), "wandering_scholar": Icon().art(parts.BOOK, 2, 3),
               "merchant_offer": ring_box(), "fire": Icon().art(parts.FLAME), "bandit_toll": u["raider"], "old_tree": goods.tree()}
    relation = {"war": crossed_swords(), "neutral": scales_flag("n"), "non_aggression": scroll_sealed(), "allied": handshake()}
    culture = {"aldermoor": Icon().art(OAK), "sunhaven": sunrise(), "frostvale": goods.seasons_and_sky()["season"]["winter"], "rivermark": heron_wave(),
               "ironhold": mountain_hammer(), "starfall": falling_star()}
    return {"branch": branch, "category": category, "dilemma": dilemma, "relation": relation, "culture": culture}


OAK = """
......ff......
....ffffff....
...ffffffff...
...ffff-fff...
.fffff--fffff.
ffffff--ffffff
.fffff-ffffff.
..fff---ffff..
.ffff--fffff..
fffff--ffffff.
.fff.--.ffff..
.....--.......
.....-........
"""


def sunrise():
    return Icon().ell("g", 7.5, 8, 4.2).dot("g", (7, 1), (8, 1), (7, 2), (8, 2), (2, 3), (3, 4), (13, 3), (12, 4), (1, 8), (2, 8), (13, 8), (14, 8)).rect(
        "z", 1, 10, 14, 5, cut=True).art("oooooo\n.oooooooo", 3, 11, swap={"o": "O"})


def heron_wave():
    return Icon().art("""
    .....aaaa.....
    ...aaaaaaaa...
    ..aaaa..aaaa..
    .aaa......aa..
    .aa....a..aa..
    aaa...aaaaa...
    aaa....aaa....
    aaaa.........a
    aaaaa......aaa
    aaaaaaaaaaaaaa
    nnaannaannaann
    aaaaaaaaaaaaaa
    """)


def pumpkin():
    return Icon().art("ff.\n.ff\n.f", 7, 1).ell("o", 4.5, 9, 3.4, 4.6).ell("o", 10.5, 9, 3.4, 4.6, cut=True).ell("o", 7.5, 9, 3, 5, cut=True).art(
        "y....y\nyy..yy\n......\ny.yy.y\n.yyyy.", 5, 7)


def mountain_hammer():
    return Icon().rect("w", 7, 5, 3, 10).art("""
    .mmmmmmmmmmm
    mmmmmmmmmmmm
    mmmgMMgmmmmm
    mmmMggMmmmmm
    mmmgMMgmmmmm
    mmmmmmmmmmmm
    .mmmmmmmmmmm
    """, 2, 1, cut=True).rect("g", 7, 13, 3, 2)


def falling_star():
    return Icon().line("v", 1, 1, 7, 7, 2).line("v", 5, 1, 9, 5).line("v", 1, 5, 5, 9).art("""
    ....y....
    ....y....
    ...ggg...
    yygggggyy
    ..ggggg..
    ..ggggg..
    ..gg.gg..
    .gg...gg.
    """, 6, 6, cut=True)


def crossed_swords():
    return Icon().art(parts.SWORD, 1, 1).art(parts.SWORD, 1, 1, flip=True, cut=True)


def signpost():
    return works.buildings()["trading_post"]


def pyramid():
    """A world wonder: pillars, dome and a star."""
    return Icon().art("""
    ......g......
    ....ggggg....
    .....ggg.....
    .....g.g.....
    """, 1, 0).art("""
    ....pppp....
    ..pppppppp..
    .pppppppppp.
    gggggggggggg
    .pp.pppp.pp.
    .pp.pkkp.pp.
    .pp.pkkp.pp.
    .pp.pkkp.pp.
    pppppppppppp
    """, 2, 4, cut=True).rect("p", 1, 13, 14, 2, cut=True)


def bundle():
    return Icon().line("w", 1, 14, 12, 3, 2).ell("r", 10, 6, 4.4, 4, cut=True).dot("p", (8, 5), (11, 5), (9, 8), (12, 7), (10, 3)).art("rr.\n.rr", 10, 1)


def plague_mask():
    return Icon().art("""
    ...SSSSSS.....
    ..SSSSSSSS....
    SSSSSSSSSSSS..
    ..wwwwwwww....
    .wwwggwwwww...
    .wwgyygwwwwww.
    .wwgyygwwwwwww
    .wwwggwwwwwwww
    .wwwwww...wwww
    ..wwwww.....ww
    ..SSSSSS.....w
    .SSSSSSSS.....
    """)


def ring_box():
    return Icon().ring("g", 7.5, 9.5, 5, 2).art("""
    .BBBB.
    BB+BBB
    .BBBB.
    ..BB..
    """, 5, 1, cut=True)


def scales_flag(m):
    return Icon().rect("w", 3, 1, 2, 14).art("""
    ccccccccc.
    cccccccccc
    cccccccccc
    cccccccccc
    cccccccccc
    .ccccccccc
    """, 5, 2, swap={"c": m})


def effects(ideas):
    """One per `Effect` variant, reusing the emblem players already know."""
    from ui_icons_verbs import verbs  # it draws on this module, so not at the top

    r, s, b, v = goods.resources(), goods.services(), works.buildings(), verbs()
    return {
        "food_output": r["food"], "gather_output": ideas["category"]["gathering"], "industry_output": ideas["category"]["industry"],
        "gold_income": r["gold"], "knowledge": v["knowledge"], "culture": v["culture"], "happiness": v["happiness"], "health": s["health"],
        "pop_growth": v["growth"], "house_capacity": b["house"], "storage": b["storehouse"], "build_speed": v["build"], "unit_attack": v["attack"],
        "unit_hp": v["armor"], "unit_speed": v["speed"], "train_speed": v["train"], "building_hp": b["wall"], "vision": v["vision"],
        "trade_income": s["trade"], "upkeep": v["upkeep"],
    }


def all_icons():
    ideas = {"tech": techs(), "policy": policies(), "age": ages(), **simple()}
    return {**ideas, "effect": effects(ideas)}
