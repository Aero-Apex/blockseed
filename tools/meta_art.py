"""Draws MetaAE2's own 16x16 pictures: a dark casing with a light of the tier's colour."""
import math, struct, sys, zlib, json, pathlib

OUT = pathlib.Path(__file__).resolve().parent.parent / "metaae2/assets/metaae2/textures"
TIER = {"vault_1": (127, 214, 232), "vault_2": (111, 224, 140), "vault_3": (255, 190, 85), "vault_4": (255, 127, 176)}
WORK = {"miner": (255, 150, 70), "crafter": (120, 170, 255), "grower": (120, 220, 90), "collector": (190, 130, 255), "port": (90, 220, 210)}
CASE = [(24, 27, 36), (36, 41, 54), (50, 57, 74), (70, 79, 101), (98, 110, 137)]

def png(path, w, h, px):
    raw = b"".join(b"\0" + b"".join(bytes(px[y][x]) for x in range(w)) for y in range(h))
    def part(t, d): return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)) + part(b"IDAT", zlib.compress(raw, 9)) + part(b"IEND", b""))

def mix(a, b, t): return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))
def rgba(c, a=255): return (*c, a)
def hue(t):
    return tuple(round(150 + 105 * math.cos(2 * math.pi * (t + k / 3))) for k in range(3))

def casing():
    """The common body: light from the top left, a groove inside the rim, rivets in the corners."""
    p = [[CASE[1]] * 16 for _ in range(16)]
    for y in range(16):
        for x in range(16):
            edge = min(x, y, 15 - x, 15 - y)
            if edge == 0: c = CASE[4] if (x == 0 or y == 0) and x != 15 and y != 15 else CASE[1]
            elif edge == 1: c = CASE[3] if (x == 1 or y == 1) and x != 14 and y != 14 else CASE[2]
            elif edge == 2: c = CASE[0]
            else: c = CASE[1] if (x * 7 + y * 13) % 5 else mix(CASE[1], CASE[2], .5)
            p[y][x] = c
    for x, y in ((1, 1), (14, 1), (1, 14), (14, 14)): p[y][x] = CASE[4]
    return p

def front(color, mark):
    p = casing()
    for y, row in enumerate(mark):
        for x, c in enumerate(row):
            if c == "#": p[3 + y][3 + x] = color
            elif c == "+": p[3 + y][3 + x] = mix(color, (255, 255, 255), .6)
            elif c == "-": p[3 + y][3 + x] = mix(color, CASE[0], .55)
    return p

MARK = {
    "vault": ["----------", "-########-", "-#------#-", "-#-####-#-", "-#-#++#-#-", "-#-#++#-#-", "-#-####-#-", "-#------#-", "-########-", "----------"],
    "miner": ["    --    ", "   -##-   ", "  -#++#-  ", " -#+--+#- ", "-#+-  -+#-", "-#+-  -+#-", " -#+--+#- ", "  -#++#-  ", "   -##-   ", "    --    "],
    "crafter": ["----------", "-##-##-##-", "-#+-#+-#+-", "----------", "-##-++-##-", "-#+-++-#+-", "----------", "-##-##-##-", "-#+-#+-#+-", "----------"],
    "grower": ["   ----   ", "  -#++-   ", " -#+#- -- ", " -##- -#+-", "  --#-##- ", "    -#-   ", "    -#-   ", "  --+#--  ", " -######- ", "  ------  "],
    "collector": ["-#      #-", "#+#    #+#", " #+#  #+# ", "  #+##+#  ", "   -++-   ", "   -++-   ", "  #+##+#  ", " #+#  #+# ", "#+#    #+#", "-#      #-"],
    "port": ["    --    ", "   -##-   ", "  -#++#-  ", " -##++##- ", "   -++-   ", "   -++-   ", " -##++##- ", "  -#++#-  ", "   -##-   ", "    --    "],
}

def plate(color):
    """Sides and top: a strip of light instead of the mark."""
    p = casing()
    for i in range(4, 12):
        p[7][i] = p[8][i] = mix(color, CASE[0], .25 + abs(i - 7.5) * .12)
    return p

def block(name, p): png(OUT / f"block/{name}.png", 16, 16, [[rgba(c) for c in row] for row in p])

def item(name, rows, pal):
    png(OUT / f"item/{name}.png", 16, 16, [[pal.get(c, (0, 0, 0, 0)) for c in row.ljust(16)] for row in (rows + [""] * 16)[:16]])

def shades(c):
    return {"o": rgba(mix(c, (8, 8, 14), .82)), "d": rgba(mix(c, (8, 8, 14), .45)), "c": rgba(c), "l": rgba(mix(c, (255, 255, 255), .45)), "w": rgba(mix(c, (255, 255, 255), .85)),
            "0": rgba(CASE[0]), "1": rgba(CASE[1]), "2": rgba(CASE[2]), "3": rgba(CASE[3]), "4": rgba(CASE[4])}

CRYSTAL = ["", "       oo", "      owlo", "     owlco", "     olccdo", "    owlccdo", "    olccddo", "   owlccddo", "   olcccddo", "   olccdddo", "    occdddo", "    occddo", "     ocddo", "      odo", "       o"]
CORE = ["", "  oooooooooooo", " o444444444433o", " o4oooooooooo3o", " o4o0dccccd0o3o", " o4odclllccdo3o", " o4oclwwllcco3o", " o4oclwwllcco2o", " o4ocllllccco2o", " o4occllcccdo2o", " o3odcccccddo2o", " o3o0dcccdd0o2o", " o3oooooooooo2o", " o333322222222o", "  oooooooooooo"]
CARD = ["", "", "  oooooooooooo", " o444444444433o", " o4111111111113", " o41lo11lo11113", " o411lo11lo1113", " o4111lo11lo113", " o411lo11lo1113", " o41lo11lo11113", " o4111111111113", " o3cccccccccc2o", " o333322222222o", "  oooooooooooo"]
REMOTE = ["          oo", "         oclo", "         odco", "   ooooooooo", "  o44444443o", "  o4oooooo3o", "  o4ocllco3o", "  o4olwlco3o", "  o4ocllco2o", "  o4oooooo2o", "  o41c1c1c2o", "  o41111112o", "  o31c1c1c2o", "  o33222222o", "   ooooooooo"]

def main():
    for name, c in TIER.items():
        block(name + "_front", front(c, MARK["vault"])); block(name + "_side", plate(c))
    for name, c in WORK.items():
        block(name + "_front", front(c, MARK[name])); block(name + "_side", plate(c))
    # Creative Items shines through all colours: sixteen frames, one below the other.
    for face in ("front", "side"):
        tall = []
        for f in range(16):
            if face == "front":
                p = casing()
                for y, row in enumerate(MARK["vault"]):
                    for x, ch in enumerate(row):
                        c = hue(f / 16 + (x + y) / 26)
                        p[3 + y][3 + x] = {"#": c, "+": mix(c, (255, 255, 255), .75), "-": mix(c, CASE[0], .6)}[ch]
            else:
                p = casing()
                for i in range(4, 12): p[7][i] = p[8][i] = hue(f / 16 + i / 16)
            for x, y in ((1, 1), (14, 1), (1, 14), (14, 14)): p[y][x] = (255, 226, 140)
            tall += [[rgba(c) for c in row] for row in p]
        png(OUT / f"block/creative_items_{face}.png", 16, 256, tall)
        (OUT / f"block/creative_items_{face}.png.mcmeta").write_text(json.dumps({"animation": {"frametime": 3, "interpolate": True}}))
    item("meta_crystal", CRYSTAL, shades((150, 120, 255)))
    for i, c in enumerate(TIER.values(), 1): item(f"core_{i}", CORE, shades(c))
    # The last core holds every colour.
    rows, gold = [r.ljust(16) for r in (CORE + [""] * 16)[:16]], shades((255, 215, 120))
    lit = {"d": .45, "c": 0, "l": -.35, "w": -.85}
    def dot(x, y):
        c = rows[y][x]
        if c in lit: h = hue((x + y) / 18); return rgba(mix(h, (8, 8, 14), lit[c]) if lit[c] >= 0 else mix(h, (255, 255, 255), -lit[c]))
        return gold.get({"4": "l", "3": "c", "2": "d"}.get(c, c), (0, 0, 0, 0))
    png(OUT / "item/creative_core.png", 16, 16, [[dot(x, y) for x in range(16)] for y in range(16)])
    item("speed_card", CARD, shades((255, 205, 90)))
    item("remote", REMOTE, shades((150, 120, 255)))
if __name__ == "__main__": main()
