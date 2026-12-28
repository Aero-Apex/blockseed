"""The items of MetaAE2 and MetaGear, and Blockseed's own two pictures."""
from pix import *
RAINBOW = [(255, 92, 104), (255, 168, 64), (255, 226, 84), (92, 222, 110), (64, 188, 250), (168, 108, 250)]

CRYSTAL = """
................
.........aa.....
........aeca....
.......afdcba...
......afedccba..
......aeedccba..
..a...aeedccba..
.aea..aeedccba..
afdba.aeedccba..
aedba.aeedccba..
aedba.aeedccbaa.
aedcbaaeedcbaeda
.aedbaaeedcbaeca
.aaedbaaedcbaeba
...aabaaacbaaba.
.......aaaaaaa.."""
GEM = """
..EEDD..
.EFFEDD.
EFFEDDDC
EFEDDDCC
EEDDDCCB
DDDDCCCB
.DDCCCB.
..CCBB.."""
CORE = """
..000000000000..
.05444444444430.
0543333333333320
0432200000022310
0432xxxxxxxx2310
043xxxxxxxxxx310
043xxxxxxxxxx310
043xxxxxxxxxx310
043xxxxxxxxxx310
043xxxxxxxxxx310
043xxxxxxxxxx310
0432xxxxxxxx2310
0432233333322310
0322222222222110
.02111111111110.
..000000000000.."""
GOLDEN = str.maketrans("012345", "gghijk")
def core(n):
    a = art(CORE.translate(GOLDEN) if n == 0 else CORE)
    if n: return over(over(a, art("BDDB\nBCCB", TIER[n], 4), 6, 1), art(GEM, TIER[n], 8), 4, 4)
    # the last one: every colour at once
    g = [list(r) for r in art(GEM, TIER[1], 8)]
    for y in range(8):
        for x in range(8):
            if g[y][x][3]:
                c = RAINBOW[min(5, (x + y) * 6 // 15)]; v = {"F": .7, "E": .3, "D": 0, "C": -.1, "B": -.25}[GEM.split()[y][x]]
                g[y][x] = (*(int(p + (255 - p) * v) if v > 0 else int(p * (1 + v)) for p in c), 255)
    return over(a, g, 4, 4)
REMOTE = """
...........aa...
..........adea..
..........acda..
...0000000030...
..054444444430..
..04aaaaaaaa20..
..04abbbbbca20..
..04abfbbfca20..
..04abbeebca20..
..04abccccda20..
..04aaaaaaaa20..
..043333333320..
..04j4d4d4Q320..
..043333333210..
..032222222110..
...0000000000..."""
CARD = """
................
.00000000000000.
.05444444444430.
.04xxxxxxxxxx20.
.04xjjxxjjxxx20.
.04xxjjxxjjxx20.
.04xxxkjxxkjx20.
.04xxjixxjixx20.
.04xiixxiixxx20.
.04xxxxxxxxxx20.
.04333333333210.
.03222222222110.
.00000000000000.
..gkgkgkgkgkgg..
..gigigigigigh..
..gggggggggggg.."""
BLADE = """
.............aaa
............afea
...........affea
..........afeda.
.........afeda..
........afeda...
.......afeda....
.00...afeda.....
.040.afeda......
.0430eeda.......
..043jda........
...0j330........
..qs00430.......
.qsr0.0430......
0j30...000......
000............."""
def drill():
    """Lies along the diagonal: handle, motor with a window, gold collar, and a cone with a spiral groove."""
    rows = [["."] * 16 for _ in range(16)]
    for y in range(16):
        for x in range(16):
            s, t = x - y, x + y - 15     # along the drill, and across it
            wide = 1 if s < -8 else 3 if s < -2 else 4 if s < 0 else (15 - s) * .34 if s < 14 else -1
            if abs(t) > wide or s < -12: continue
            k = 0 if t < -wide * .4 else 1 if t < wide * .3 else 2 if t < wide * .75 else 3
            rows[y][x] = "srrq"[k] if s < -8 else "dcbb"[k] if s in (-6, -5) else "4321"[k] if s < -2 else "kjih"[k] if s < 0 else "dcba"[k] if s % 5 in (3, 4) else "5432"[k]
    out = [r[:] for r in rows]
    for y in range(16):
        for x in range(16):
            if rows[y][x] == ".":
                near = [rows[b][a] for a, b in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)) if 0 <= a < 16 and 0 <= b < 16 and rows[b][a] != "."]
                if near: out[y][x] = "q" if near[0] in "qrs" else "g" if near[0] in "ghijk" else "0"
    return art("\n".join(map("".join, out)))
MAGNET = """
................
.00000..
.05430..
.05430..
.00000..
.aeeca..
.aedca..
.aedca..
.aedca..
.aedca..
.aedcaaa
.aeddccc
..aedddd
..aacddd
....aacc
......aa"""
HELMET = """
........
.....000
...00544
..05544d
.054443d
.054433c
.0443333
.0400000
.040deef
.040bcdd
.0430000
.0443323
.0433201
..043201
...00000
........"""
CHEST = """
........
..0000..
.0544430
05444433
05443334
04304433
0430433a
02203dde
00003dcd
...0433a
...04333
...0bccd
...04332
...04322
...03222
...00000"""
LEGS = """
........
...00000
..054444
..0333gj
..0444gi
..044332
..044320
..04432.
..0dea0.
..0cdb0.
..04320.
..04320.
..04320.
..03220.
..00000.
........"""
BOOTS = """
........
........
........
..0000..
.054430.
.044320.
.0dea20.
.0cdb20.
.044320.
.044320.
0544320.
0443220.
0322220.
0dccbb0.
0000000.
........"""
HEART = """
....ll....lll...
...lnol..lonnl..
...lmnnllnnmml..
....lmmnmmmll...
.....llmmll.....
...gggjmkggg....
..gkkjjjjjjig...
.gkkjQQjQQjiig..
.gkjQSRQRRQiig..
.gjjQRRRRRQiig..
.gjjQRRRRPQihg..
.gjijQRRPQiihg..
.gijijQPQiihg...
..giiijQiihhg...
...gghhhhhgg....
.....ggggg......"""
SEED = """
..ll.ll..
.lnolonl.
..lmnml..
.ggkjigg.
gkkjjjiig
gkjQjQihg
gjiQRQihg
.giiQihg.
..ggggg.."""
# --- the armour as it is worn: every side of every part, 64 by 32 --------------------------------------------
def pair(text, shade=False): return mirror(text, shade).split()
FACE = pair("""
544d
433d
333c
1000
0dee
1000
4321
3221""")
CHEEK = """
44444443
43333332
43222232
432bb232
432dc232
43222232
43333332
22222221""".split()
NAPE = pair("""
4444
4333
3111
4333
3111
4333
3333
2222""")
CROWN = pair("""
433d
433d
433d
433d
433d
433d
433d
433d""")
CHESTW = pair("""
4430
4443
4433
433b
33bd
433b
4333
bccd
1111
4332
4332
3222""")
WINGS = pair("""
4433
4111
41dc
41cb
41cb
4111
4333
bccc
1111
4333
4333
3222""")
RIBS = """
4433
4332
3111
4332
3111
4332
3221
cccc
1111
4332
4332
2222""".split()
COLLAR = pair("""
4430
4300
4300
4433""")
ARM = """
5443
4332
4332
cccb
1111
3222
3222
4332
4dc2
4332
2221
....""".split()
CAP = """
5444
4dc3
4cb3
3332""".split()
BOOT = """
....
....
....
....
....
....
4433
dccb
4332
4332
4332
cbbb""".split()
SOLE = ["1111"] * 4
THIGH = """
4433
4332
4332
4332
cddc
1111
4433
4332
3322
....
....
....""".split()
BELT = pair("""
....
....
....
....
....
....
....
4444
333j
333i
2222
....""")
BELTBACK = [r.replace("j", "3").replace("i", "3").replace("h", "2") for r in BELT]
BELTSIDE = [r[:4] for r in BELTBACK]
def sheet(*parts):
    out = [["."] * 64 for _ in range(32)]
    def put(rows, x, y):
        for j, r in enumerate(rows or []):
            for i, c in enumerate(r): out[y + j][x + i] = c
    for x, y, w, h, d, front, back, side, top, bottom in parts:
        put(top, x + d, y); put(bottom, x + d + w, y); put(side, x, y + d); put(front, x + d, y + d); put([r[::-1] for r in side], x + d + w, y + d); put(back, x + 2 * d + w, y + d)
    return art("\n".join(map("".join, out)), w=64)
def worn():
    """The sheet for helmet, chestplate and boots, and the one for the leggings."""
    return (sheet((0, 0, 8, 8, 8, FACE, NAPE, CHEEK, CROWN, None), (16, 16, 8, 12, 4, CHESTW, WINGS, RIBS, COLLAR, None), (40, 16, 4, 12, 4, ARM, ARM, ARM, CAP, None), (0, 16, 4, 12, 4, BOOT, BOOT, BOOT, None, SOLE)),
            sheet((0, 16, 4, 12, 4, THIGH, THIGH, THIGH, None, None), (16, 16, 8, 12, 4, BELT, BELTBACK, BELTSIDE, None, None)))

def boots(): return art("\n".join(r + "".join(reversed(r)) for r in BOOTS.split()))
ITEMS = {"meta_crystal": lambda: art(CRYSTAL), **{f"core_{i}": (lambda i=i: core(i)) for i in range(1, 5)}, "creative_core": lambda: core(0), "speed_card": lambda: art(CARD), "remote": lambda: art(REMOTE)}
HAMMER = """
.......0000.....
......0fed50....
.....0fed4430...
....0fed443320..
....0ed4433210..
....0d44332k0...
.....04332kj00..
......032kjhdc0.
.......0kjhdcb0.
......0qr0dcba0.
.....0qr0.0ba0..
....0sr0...00...
...0sr0.........
..0sr0..........
.0kj0...........
.000............"""
def bow(pull):
    """An arc of steel with violet tips; the string bends the further it is drawn."""
    g = [["."] * 16 for _ in range(16)]
    import math
    for i in range(0, 101):
        a = math.radians(-128 + i * 1.66); r = 10.4
        x, y = 13.0 - 0 + r * math.cos(a) * -1 * .98, 13.0 + r * math.sin(a) * .98
        x, y = 12.6 - r * math.cos(math.radians(i * .9)), 12.6 - r * math.sin(math.radians(i * .9))
        for k, (dx, c) in enumerate((((0), "4"), ((1), "2"))):
            X, Y = int(round(x + dx * .75)), int(round(y + dx * .75)); t = i / 100
            if 0 <= X < 16 and 0 <= Y < 16: g[Y][X] = ("fd" if min(t, 1 - t) < .16 else "kh" if .42 < t < .58 else "42")[k]
    a, b = (2, 13), (13, 2); mid = (7.5 + pull * 1.35, 7.5 + pull * 1.35)
    for (x0, y0), (x1, y1) in ((a, mid), (mid, b)):
        for i in range(24):
            X, Y = int(round(x0 + (x1 - x0) * i / 23)), int(round(y0 + (y1 - y0) * i / 23))
            if 0 <= X < 16 and 0 <= Y < 16 and g[Y][X] == ".": g[Y][X] = "5"
    if pull:
        for i in range(11):
            X = Y = int(round(mid[0])) - i
            if 0 <= X < 16: g[Y][X] = "f" if i > 9 else "e" if i > 8 else "s" if i % 2 else "r"
    return art("\n".join(map("".join, g)))
GOLDCROWN = """
................
.......ff.......
......0ed0......
.00....kj....00.
0on0..0kj0..0RQ0
0nm0..0kj0..0QP0
0kj0.0kjji0.0ji0
0kjj0kjjjii0iii0
0kjjkjjjjjiijii0
0kjjjjjeejjiiih0
0jjnjjedccjiQih0
0jjjjjjcbjiiiih0
0ghghghghghghgg0
0kjjjjjjjjiiiih0
.00000000000000.
................"""
def crown_worn():
    band = lambda gem: ["k..j..k." if gem else ".k..j..j", "j..kj..j" if gem else "jj.kj.ji", "jjikjiji", "jjj" + gem + "iih" if gem else "jjjjiiih", "hghghghg"[:8], *["." * 8] * 3]
    front, side = band("ed"), band("")
    return sheet((32, 0, 8, 8, 8, front, side, side, None, None))
MODULE = """
................
.kkjjjjjjjjjjih.
.k0000000000001h
.j0yyyyyyyyyy1h.
.j0yyyyyyyyyy1h.
.j0yyyyyyyyyy1h.
.j0yyyyyyyyyy1h.
.j0yyyyyyyyyy1h.
.j0yyyyyyyyyy1h.
.j0yyyyyyyyyy1h.
.j0yyyyyyyyyy1h.
.j0yyyyyyyyyy1h.
.i011111111111h.
.ihhhhhhhhhhhhg.
..4.4.4..4.4.4..
..2.2.2..2.2.2.."""
SIGNS = {"speed": ((250, 200, 60), "E.E.....\nDE.E....\n.DE.E...\n..DE.E..\n..CD.D..\n.CD.D...\nCD.D....\nC.C....."),
 "reach": ((90, 200, 250), "......EE\n.....EED\n....ED.D\n...ED...\n..ED....\nD.D.....\nDD......\nDDC....."),
 "magnet": ((236, 70, 84), "FF....FF\nFE....EF\nDD....DD\nDD....DD\nDD....DC\nCDD..DDC\n.CDDDDC.\n..CCCC.."),
 "sight": ((120, 230, 130), "........\n..EEEE..\n.E.DD.E.\nE.DFFD.E\nE.DFFD.E\n.D.DD.D.\n..DDDD..\n........"),
 "smelt": ((255, 130, 40), "...E....\n..EE..E.\n..EDE.E.\n.EDDEEE.\n.EDFDDE.\nEDFFFDDE\nCDFFFDDC\n.CDDDDC."),
 "bee": ((250, 186, 50), ".FF..FF.\n.FFF.FF.\n..FFFF..\n.EAEAEE.\nEEAEAEAE\nDDADADAD\n.DADADD.\n........")}
def module(k):
    from pix_blocks import row, paint
    c, sign = SIGNS[k]; g = art(MODULE.replace("1h.", "1h.").replace("\n.k0000000000001h", "\n.k000000000001h.")); return paint(g, sign, 4, 4, row(*c))
GEAR = {"crown_of_creation": lambda: art(GOLDCROWN), "meta_drill": drill, "meta_hammer": lambda: art(HAMMER), "meta_bow": lambda: bow(0), "meta_blade": lambda: art(BLADE), "meta_magnet": lambda: art("\n".join(["." * 16] + mirror("\n".join(MAGNET.split()[1:])).split())),
        "meta_helmet": lambda: art(mirror(HELMET)), "meta_chestplate": lambda: art(mirror(CHEST)), "meta_leggings": lambda: art(mirror(LEGS)), "meta_boots": boots}
def heart(): return art(HEART)
def seed(): return art(SEED, w=9)

def main():
    """The two pictures Blockseed uses, and the icons of the other mods."""
    import pathlib, pix_blocks as B
    root = pathlib.Path(__file__).resolve().parent.parent; save(root / "tools/art/heart.png", heart()); save(root / "tools/art/seed.png", seed())
    save(root / "metaae2/icon.png", big(B.flat("creative_items"), 16)); save(root / "metapower/icon.png", big(B.flat("creative_power"), 16))
    save(root / "metagear/icon.png", big([[q if q[3] else (*DARK[2], 255) for q in r] for r in GEAR["meta_chestplate"]()], 16))
if __name__ == "__main__": main()
