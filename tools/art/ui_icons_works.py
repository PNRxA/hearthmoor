"""Icons for buildings and units."""

import ui_parts as parts
from ui_kit import Icon


def tower(wall="s", roof="q"):
    return Icon().art("""
    ....r....
    ...rrr...
    ..rrrrr..
    .rrrrrrr.
    rrrrrrrrr
    .sssssss.
    .sskyyss.
    .sskyyss.
    .sssssss.
    .sssssss.
    .sssksss.
    .ssskkss.
    ssssssssss
    """, swap={"s": wall, "r": roof})


def target():
    return Icon().ell("p", 7.5, 7.5, 6.3).ell("r", 7.5, 7.5, 4.6).ell("p", 7.5, 7.5, 2.8).ell("r", 7.5, 7.5, 1)


def horseshoe():
    return Icon().art("""
    .MMM....MMM.
    .MMM....MMM.
    .MnM....MnM.
    MMM......MMM
    MMM......MMM
    MnM......MnM
    MMM......MMM
    MMM......MMM
    MMMM....MMMM
    .MnMM..MMnM.
    .MMMMMMMMMM.
    ..MMMnMMMM..
    ...MMMMMM...
    """)


def anvil_hammer():
    return Icon().art(parts.ANVIL, 2, 7).art("""
    .......mm...
    ......mmmm..
    ww...mmmmmm.
    wwwwwwmmmmmm
    ..wwwwwmmmm.
    ........mm..
    """, 1, 1, cut=True)


def anchor():
    return Icon().art("""
    ....mmm....
    ....m.m....
    ....mmm....
    .....m.....
    ..mmmmmmm..
    .....m.....
    .....m.....
    m....m....m
    mm...m...mm
    mmm..m..mmm
    .mmm.m.mmm.
    ..mmmmmmm..
    ....mmm....
    """, swap={"m": "M"})


def mortar():
    return Icon().line("w", 12, 1, 8, 6, 2).art("""
    .ssssssssss.
    ssssssssssss
    .ssssssssss.
    .ssssssssss.
    ..ssssssss..
    ...ssssss...
    ....ssss....
    ..ssssssss..
    """, 2, 7, cut=True).art(".ff\nffff\n.fff\n..f", 3, 3)


def cog_wheel():
    ic = Icon()
    parts.gear(ic, "w", 7.5, 7.5, 6.6, hole=5, teeth=8)
    ic.rect("w", 7, 2, 2, 12).rect("w", 2, 7, 12, 2)
    return ic.ell("g", 7.5, 7.5, 1.6, cut=True)


def temple(m="p", roof="p"):
    return Icon().art("""
    ......pp......
    ....pppppp....
    ..pppppppppp..
    pppppggggppppp
    """, 1, 1, swap={"p": roof}).art("""
    pppppppppppp
    .pp..pp..pp.
    .pp..pp..pp.
    .pp..pp..pp.
    .pp..pp..pp.
    .pp..pp..pp.
    pppppppppppp
    """, 2, 6, swap={"p": m}, cut=True).rect(m, 1, 13, 14, 2, cut=True)


def buildings():
    b = {}
    b["town_center"] = Icon().line("d", 8, 1, 8, 4).art("rrrr\nrrr\nrrrr", 9, 1).art("""
    ......qq......
    ....qqqqqq....
    ..qqqqqqqqqq..
    .qqqqqqqqqqqq.
    qqqqqqqqqqqqqq
    .pppppppppppp.
    .pypppddpppyp.
    .pyppddddppyp.
    .ppppddddpppp.
    .ppppddddpppp.
    """, 1, 5, cut=True)
    b["house"] = Icon().art(parts.HOUSE)
    crate = """
    wwwwwww
    wtwwwtw
    wwtwtww
    wwwtwww
    wwtwtww
    wtwwwtw
    wwwwwww
    """
    b["storehouse"] = Icon().art(crate, 5, 1).art(crate, 1, 8, cut=True).art(crate, 8, 8, cut=True)
    b["well"] = Icon().art("""
    .....tttt....
    ...tttttttt..
    .tttttttttttt
    ..w...d...w..
    ..w...d...w..
    ..w..mmm..w..
    ..w..mmm..w..
    .sssssssssss.
    ss-ss-ss-ssss
    sssssssssssss
    s-ss-ss-ss-ss
    .sssssssssss.
    """)
    b["market"] = Icon().art("""
    ..rrpprrpprr..
    .rrrpprrpprrr.
    rrppprrrpprrrr
    rrppprrrpprrrr
    .rr.pp.rr.pp..
    """, 1, 1).art("""
    d..........d
    d.oo.ff.ll.d
    doooofflllld
    wwwwwwwwwwww
    wwwwwwwwwwww
    dddddddddddd
    d..........d
    """, 2, 7)
    b["shrine"] = Icon().art("""
    ......g......
    .....qqq.....
    ...qqqqqqq...
    .qqqqqqqqqqq.
    ...d.....d...
    ...d..i..d...
    ...d.iyi.d...
    ...d.iYi.d...
    ...d.sss.d...
    ..sssssssss..
    .sssssssssss.
    """)
    b["temple"] = temple()
    b["tavern"] = Icon().rect("d", 1, 1, 14, 2).rect("M", 4, 3, 1, 2).rect("M", 11, 3, 1, 2).art("""
    wwwwwwwwwwww
    wffffffffffw
    wffnnnnffffw
    wfnnnnnnfffw
    wffgogommffw
    wffgogofmffw
    wffgogommffw
    wffooooffffw
    wffffffffffw
    wwwwwwwwwwww
    """, 2, 5, cut=True)
    b["library"] = Icon().art("""
    .bb.gg....
    .bb.gg.rrr
    .bb.gg.rrr
    .gg.gg.rrr
    .bb.gg.ggg
    .bb.rr.rrr
    .bb.gg.rrr
    .bb.gg.rrr
    .bb.gg.ggg
    .gg.gg.rrr
    .bb.gg.rrr
    """, 1, 1, swap={"g": "f", "f": "g"}).art("ff\nff\nff\nff\nff\nff\ngg\nff\nff", 13, 3).rect("w", 1, 13, 14, 2, cut=True)
    b["university"] = mortarboard()
    b["theatre"] = Icon().art("""
    ggggggg
    gkkgkkg
    ggggggg
    ggkkkgg
    gkgggkg
    .ggggg.
    ..ggg..
    """, 7, 7, swap={"g": "b"}).art(MASK, 1, 1, cut=True)
    b["bathhouse"] = Icon().art("n..n...n\n.n..n...n\n.n..n...n\nn..n...n", 4, 1).art("""
    .aaaaaaaaaa.
    waanaaanaaaw
    wwwwwwwwwwww
    MMMMMMMMMMMM
    wwdwwdwwdwww
    wwdwwdwwdwww
    MMMMMMMMMMMM
    .wwwwwwwwww.
    """, 2, 6)
    b["healer"] = mortar()
    b["garden"] = Icon().art(FLOWER_SMALL, 1, 3, swap={"c": "r"}).art(FLOWER_SMALL, 10, 3, swap={"c": "v"}).art(FLOWER_SMALL, 5, 1).art("""
    ..f...f...f...
    .ff...f...ff..
    .fff.ff.f.ff..
    ffffffffffffff
    """, 1, 8).rect("w", 1, 12, 14, 3, cut=True)
    b["monument"] = Icon().art("""
    ...p...
    ..ppp..
    ..ppp..
    .ppppp.
    .pgggp.
    .ppppp.
    .pgggp.
    .ppppp.
    .ppppp.
    """, 5, 1, swap={"p": "s"}).rect("s", 4, 10, 9, 2, cut=True).rect("S", 2, 12, 13, 2, cut=True)
    b["forager"] = Icon().ring("w", 7.5, 7, 5.4, 1).art("""
    ..rr.vv.rr..
    .rrrrvvrrrr.
    wwwwwwwwwwww
    wtwtwtwtwtwt
    twtwtwtwtwtw
    .wtwtwtwtwt.
    ..tttttttt..
    """, 2, 7, cut=True)
    b["fishery"] = Icon().line("w", 1, 13, 11, 1, 2).line("p", 12, 1, 12, 6).art("""
    ...a...
    ..aaa..
    .akaaa.
    .aaaaa.
    .aa+an.
    .aaann.
    ..aan..
    ...a...
    ..aaa..
    """, 8, 6, cut=True)
    b["farm"] = Icon().art(parts.WHEAT)
    b["pasture"] = sheep()
    b["lumber_camp"] = Icon().art("""
    .ttttttttttt.
    ttttttttttttt
    wwwwwwwwwwwww
    wwdwwwwdwwwww
    wwwwwdwwwwwww
    dwwwwwwwwwwdw
    """, 1, 9).art(parts.AXE, 2, 1, flip=True, cut=True)
    b["quarry"] = Icon().art("""
    ....sssss...
    ..ssssssss..
    .ssssssssss.
    ssssssssssss
    ssssssssssss
    """, 1, 9).art(parts.PICK, 2, 1, cut=True)
    b["clay_pit"] = Icon().art("""
    .OOOO..OOO..
    OOOOOOOOOOOO
    OOOOOOOOOOOO
    """, 2, 12).art(parts.SHOVEL, 2, 1, cut=True)
    b["mine"] = Icon().art("""
    .....SSSS.....
    ...SSSSSSSS...
    ..SSSSSSSSSS..
    .SwwwwwwwwwwS.
    SSwkkkkkkkkwSS
    SSwkkkkkkkkwSS
    SSwkkkkkkkkwSS
    SSwkmmmmmmkwSS
    SSwkMogoMMkwSS
    SSwkMMMMMMkwSS
    SSwkkMkkMkkwSS
    """)
    b["windmill"] = Icon().art("""
    ..pppp..
    ..pppp..
    .pppppp.
    .pppppp.
    .ppddpp.
    pppddppp
    pppddppp
    """, 4, 8).art("""
    n.........nn
    nnn......nnn
    .nnn....nnn.
    ..nnw..wnn..
    ...wwwwwn...
    ....wggw....
    ....wggw....
    ...nwwwww...
    ..nnw..wnn..
    .nnn....nnn.
    nnn......nnn
    nn........nn
    """, 2, 1, cut=True)
    blade = Icon()
    parts.gear(blade, "m", 7.5, 7, 6.2, hole=1.2, teeth=12)
    b["sawmill"] = blade.art("tttttttttttttt\nwwwwwwwwwwwwww\nwwdwwwwwdwwwww\nwwwwwdwwwwwwdw", 1, 11, cut=True)
    b["brickworks"] = Icon().art("""
    .........qq.
    ....qqq..qq.
    ..qqqqqqqqq.
    .qqqqqqqqqq.
    .qqqqqqqqqqq
    qqqqkkkkqqqq
    qqqkiiiikqqq
    qqkiiyyiikqq
    qqkiyyyyikqq
    qqkiyYYyikqq
    ssssssssssss
    """)
    b["smelter"] = Icon().art("""
    MM........MM
    MMMMMMMMMMMM
    MiiiyyyyiiiM
    MMMMMMMMMMMM
    .MMMMMMMMMM.
    .MMMMMMMMMM.
    ..MMMMMMMM..
    ...MMMMMM...
    """, 2, 1).art(".i..i..i.\niii.ii.ii\niyyiiyyii\niyyyyyyyi\n.iyyyyyi.", 3, 10)
    b["toolsmith"] = anvil_hammer()
    b["weaver"] = Icon().art("""
    .wwwwwwww.
    wwwwwwwwww
    .rrrrrrrr.
    .r-r-r-rr.
    .rrrrrrrr.
    .rr-r-r-r.
    .rrrrrrrr.
    .r-r-r-rr.
    .rrrrrrrrr
    wwwwwwwwww
    .wwwwwwww.
    """, 2, 2).line("m", 13, 2, 13, 11).art("r\n.r\n.r\nr", 12, 11)
    b["brewery"] = Icon().art(parts.BARREL, 1, 1).art("MMM\n..M", 11, 7).art("""
    .nnn..
    oooomm
    oooo.m
    oooomm
    """, 9, 10, cut=True)
    b["armory"] = Icon().art(parts.SWORD, 1, 1).art(parts.SWORD, 1, 1, flip=True, cut=True).art("""
    mmmmmmm
    mbbgbbm
    mbbgbbm
    mgggggm
    mbbgbbm
    .mbgbm.
    ..mmm..
    """, 4, 5, cut=True)
    b["mint"] = Icon().art("MMMMMMMM\n..MMMM..\n..MMMM..\n..MMMM..\n.MMMMMM.", 4, 1).ell("g", 7.5, 9, 4.6, 2.4, cut=True).art("""
    dddddddddddd
    dddddddddddd
    """, 2, 12, cut=True)
    b["barracks"] = Icon().line("w", 8, 1, 8, 4).art("rrr\nrrrr\nrr", 9, 1).art("""
    .....rrrr.....
    ....rrpprr....
    ...rrrpprrr...
    ..rrrppkprrr..
    .rrrppkkpprrr.
    .rrrpkkkkprrr.
    rrrppkkkkpprrr
    rrppkkkkkkpprr
    rrppkkkkkkpprr
    """, 1, 5, cut=True)
    b["archery_range"] = target().art("""
    ....nn.
    ....rnn
    ...wrr.
    ..w....
    .w.....
    m......
    """, 7, 1, cut=True)
    b["stable"] = horseshoe()
    b["siege_workshop"] = cog_wheel()
    b["watchtower"] = tower()
    b["wall"] = Icon().art("""
    sss..ssss..sss
    sss..ssss..sss
    ssssssssssssss
    """, 1, 3).art("ssss.ssss.ssss\nssss.ssss.ssss", 1, 6, cut=True).art("ss.ssss.ssss.s\nss.ssss.ssss.s", 1, 9, cut=True).art(
        "ssss.ssss.ssss\nssss.ssss.ssss", 1, 12, cut=True)
    b["gate"] = Icon().art("""
    ss.sssssss.sss
    ssssssssssssss
    ssssssssssssss
    ssssskkkksssss
    ssskkMkkMkksss
    sskkkMkkMkkkss
    sskMMMMMMMMkss
    sskkkMkkMkkkss
    sskkkMkkMkkkss
    sskMMMMMMMMkss
    sskkkMkkMkkkss
    sskkkMkkMkkkss
    """)
    b["dock"] = anchor()
    b["trading_post"] = Icon().rect("w", 7, 2, 2, 13).art("""
    wwwwwwwww.
    wggwwwwwww
    wwwwwwwww.
    """, 5, 2, cut=True).art("""
    .wwwwwwww
    wwwwwwggw
    .wwwwwwww
    """, 1, 7, cut=True).art(".fff.\nfffff", 6, 13)
    b["great_library"] = Icon().art("""
    ......g......
    .....ggg.....
    ...ggggggg...
    .....ggg.....
    ......g......
    """, 2, 0).art("""
    nnnnn...nnnnnn
    nnnnnn.nnnnnnn
    nxxxnnnnnxxxnn
    nnnnnnnnnnnnnn
    nxxxnnxnnxxxnn
    nnnnnnxnnnnnnn
    bnnnnnnnnnnnbb
    bbbbbb.bbbbbbb
    """, 1, 6, cut=True)
    b["colossus"] = Icon().art("""
    .g.g..g..g.g.
    ..gg.ggg.gg..
    ..ggggggggg..
    ..GGGGGGGGG..
    ..GGGGGGGGG..
    ..GGkGGGkGG..
    ..GGGGGGGGG..
    ..GGGG-GGGG..
    ..GGG---GGG..
    ...GGGGGGG...
    ....GGGGG....
    ..GGGGGGGGG..
    GGGGGGGGGGGGG
    """)
    b["hanging_gardens"] = Icon().rect("p", 5, 2, 6, 4).rect("p", 3, 6, 10, 4, cut=True).rect("p", 1, 10, 14, 4, cut=True).art("""
    .....ffff.....
    ....ffcfff....
    .....f..f.....
    .....f........
    ..fffffcffff..
    ..fcf.ff.fff..
    ...f..f...f...
    ..........f...
    ffffcffffffcff
    fcf..ff.fcf.ff
    .f...f...f...f
    """, 1, 1)
    b["grand_cathedral"] = Icon().art("""
    ..b........b..
    ..b...gg...b..
    .bbb..gg..bbb.
    .bbb.bbbb.bbb.
    bbbbbbbbbbbbbb
    pppppppppppppp
    ppkpppvvpppkpp
    ppkppvyyvppkpp
    ppppppvvpppppp
    ppkppppppppkpp
    ppkpppddpppkpp
    pppppddddppppp
    pppppddddppppp
    """)
    b["sky_observatory"] = Icon().art("""
    ....vvvvv...
    ..vvvvvkkv..
    .vvvvvkkvvv.
    .vvvvkkvvvvv
    vvvvkkvvvvvv
    vvvvvvvvvvvv
    gggggggggggg
    .ppppppppppp.
    .pykpppppykp.
    .ppppddppppp.
    .ppppddppppp.
    """, 2, 4).line("g", 9, 6, 13, 1, 2, cut=True)
    b["world_tree"] = Icon().art("""
    ......wwww....
    ......www.....
    .....wwwww....
    ....www.www...
    ...ww.w..www..
    """, 1, 10).ell("o", 7.5, 6, 6, 4.6, cut=True).ell("g", 5, 5, 2.6, 2).ell("g", 10, 4, 2.6, 2).ell("g", 9, 7, 3, 2).dot("y", (7, 6), (8, 6), (7, 7), (8, 7), (8, 5))
    return b


FLOWER_SMALL = """
.ccc.
ccccc
ccycc
ccccc
.ccc.
"""
MASK = """
pp.....pp
ppppppppp
pkkpppkkp
ppkpppkpp
ppppppppp
pkpppppkp
pkkkkkkkp
ppkkkkkpp
.ppkkkpp.
..ppppp..
"""


def mortarboard():
    return Icon().art("""
    ......bb......
    ....bbbbbb....
    ..bbbbbbbbbb..
    bbbbbbbbbbbbbb
    ..bbbbbbbbbb..
    ....bbbbbb....
    ......bb......
    """, 1, 2).art("""
    bb....bb
    bbbbbbbb
    bbbbbbbb
    .bbbbbb.
    """, 4, 8).line("g", 13, 5, 13, 10).art("gg\ngg\ngg", 13, 10).dot("g", (7, 5), (8, 5))


def sheep():
    return Icon().rect("d", 4, 11, 2, 3).rect("d", 10, 11, 2, 3).art("""
    ...nnnnnnnn..
    ..nnnnnnnnnn.
    .nnnnnnnnnnnn
    .nnnnnnnnnnnn
    .nnnnnnnnnnnn
    .nnnnnnnnnnnn
    ..nnnnnnnnnn.
    ...nnnnnnnn..
    """, 2, 3).art("""
    .dddd
    ddddd
    dkddd
    dddd.
    ddd..
    """, 1, 5, cut=True)


def great_helm(plume="r"):
    return Icon().art("""
    ..rrrr......
    .rrrrrrr....
    rrr..rrrr...
    """, 2, 1, swap={"r": plume}).art("""
    ..mmmmmm..
    .mmmmmmmm.
    mmm+mmmmmm
    mmmmggmmmm
    mkkkggkkkm
    mmmmggmmmm
    mmkmggmkmm
    mmmmggmmmm
    mmkmggmkmm
    mmmmmmmmmm
    .mmmmmmmm.
    """, 3, 4, cut=True)


def horse(coat="w", bridle=True):
    ic = Icon().art("""
    .....w..w.....
    ....dww.ww....
    ...ddwwwwww...
    ..dddwwwwwww..
    ..ddwwwkwwwww.
    .dddwwwwwwwwww
    .ddwwwwwwwwwww
    .ddwwwwwwwwwkw
    dddwwwwwwwwwww
    ddwwwwww..www.
    ddwwwwww......
    ddwwwwwww.....
    ddwwwwwwww....
    """, 1, 2, swap={"w": coat})
    if bridle:
        ic.line("r", 7, 11, 11, 7).line("r", 11, 7, 11, 11).line("r", 11, 8, 13, 6).dot("g", (11, 8))
    return ic


def units():
    u = {}
    u["settler"] = Icon().art("""
    ..nnn.nnn.nn..
    .nnnnnnnnnnnn.
    nnnnnnnnnnnnnn
    nnn-nnn-nnn-nn
    nnn-nnn-nnn-nn
    nnn-nnn-nnn-nn
    wwwwwwwwwwwwww
    .wwwwwwwwwwww.
    """, 1, 1).ring("d", 4, 11, 2.7, 1, cut=True).ring("d", 11, 11, 2.7, 1, cut=True).dot("d", (4, 11), (11, 11))
    u["scout"] = Icon().art("""
    .....ff......
    ....ffff.....
    ...ffffff....
    ..ffffffff...
    ..fffkkkfff..
    .ffkhhhhkff..
    .ffkkhhkkff..
    .ffhkhhkhff..
    .ffhhhhhhff..
    ..ffhhhhff...
    .fffffffffff.
    fffffggffffff
    fffffffffffff
    """)
    u["caravan"] = donkey()
    u["militia"] = Icon().art("""
    ..........ww.
    .........wwww
    ........wwwww
    .......wwwww.
    ......wwwww..
    .....wwww....
    ....www......
    ...ww........
    ..ww.........
    .ww..........
    ww...........
    """, 1, 2).art("""
    m.m.m........
    m.m.m........
    m.m.m........
    mmmmm........
    ..ww.........
    ...ww........
    ....ww.......
    .....ww......
    ......ww.....
    .......ww....
    ........ww...
    .........ww..
    ..........ww.
    """, 1, 1, cut=True)
    u["spearman"] = Icon().art(parts.SPEAR, 1, 1).ell("b", 5.5, 9, 4.2, cut=True).ring("m", 5.5, 9, 4.2, 1).ell("g", 5.5, 9, 1.2)
    u["swordsman"] = Icon().art(parts.SWORD, 1, 1).art("""
    mmmmmmmm
    mrrrgrrm
    mrrrgrrm
    mggggggm
    mrrrgrrm
    mrrrgrrm
    .mrrgrm.
    ..mmmm..
    """, 7, 7, cut=True)
    u["archer"] = Icon().art(parts.BOW)
    u["crossbowman"] = Icon().art("""
    ......m.......
    .....mmm......
    ..MMMMwMMMM...
    .MM...w...MM..
    MMp...w...pMM.
    M..p..w..p..M.
    ....p.w.p.....
    .....pwp......
    .....www......
    .....www......
    .....wwwM.....
    .....www......
    ......ww......
    ......ww......
    """)
    u["horseman"] = horse()
    u["knight"] = great_helm()
    u["catapult"] = Icon().line("w", 3, 9, 11, 3, 2).ell("S", 12, 3, 2.2, cut=True).rect("w", 7, 5, 2, 7, cut=True).rect("w", 1, 10, 14, 2, cut=True).ring(
        "d", 4, 12, 2.2, 1, cut=True).ring("d", 11, 12, 2.2, 1, cut=True).dot("g", (4, 12), (11, 12))
    u["cannon"] = Icon().art("""
    ...........M..
    .MMMMMMMMMMMM.
    MMMMMMMMMMMMk.
    MMgMMMgMMMMMk.
    MMgMMMgMMMMMk.
    MMMMMMMMMMMMk.
    .MMMMMMMMMMMM.
    """, 1, 2).ell("w", 6, 11, 3.5, cut=True).ell("t", 6, 11, 2.2).ell("d", 6, 11, 0.8)
    u["raider"] = Icon().art("""
    ...rrrrrr....
    ..rrrrrrrr...
    .rrrrrrrrrr..
    .rgrrgrrgrrr.
    .hhhhhhhhh.rr
    .hkkkhhkkh..r
    .hhkkhkkhh...
    .hhhhhhhhh...
    .dhhhhhhhd...
    .ddddkkddd...
    ..dddddddd...
    ...dddddd....
    """, swap={"h": "H"})
    u["raider_archer"] = Icon().art(parts.BOW, 1, 1, swap={"w": "d"}).art("""
    .nnnnn.
    nnnnnnn
    nkknkkn
    nkknkkn
    nnnknnn
    .nnnnn.
    .nknkn.
    """, 8, 8, cut=True)
    u["warlord"] = Icon().art("""
    pp..........pp
    ppp........ppp
    .ppp......ppp.
    """, 1, 1).art("""
    ...MMMMMM...
    ..MMMMMMMM..
    .MMMMMMMMMM.
    .MMMggggMMM.
    .MkkMggMkkM.
    .MkrkMMkrkM.
    .MMMMMMMMMM.
    ..MMkMMkMM..
    ..dddddddd..
    ...dddddd...
    ....dddd....
    """, 2, 3, cut=True)
    return u


def donkey():
    """A laden pack animal, side on."""
    return Icon().art("""
    .........w.w..
    .........www..
    ..rrrr..wwwww.
    .rrrrrr.wwkwww
    .rggggrwwwwwww
    .rrrrrrwwww...
    wrrrrrrwwww...
    wwrrrrwwwww...
    wwwwwwwwwww...
    w.wwwwwwwww...
    ..ww.....ww...
    ..ww.....ww...
    ..dd.....dd...
    """)


def unit_classes(u):
    return {
        "civilian": parts.person("t"),
        "infantry": Icon().art(parts.SWORD),
        "spear": Icon().art(parts.SPEAR),
        "ranged": Icon().art("""
        ...........mm
        ..........mmm
        .........mmm.
        ........w.m..
        .......w.....
        ......w......
        .....w.......
        ....w........
        .r.w.........
        .rw..........
        rrwrr........
        rrrrr........
        .rr..........
        """),
        "cavalry": horseshoe(),
        "siege": cog_wheel(),
    }


def all_icons():
    u = units()
    return {"building": buildings(), "unit": u, "class": unit_classes(u)}
