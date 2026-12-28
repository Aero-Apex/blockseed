"""Pixel art written as text: one letter is one pixel, one letter is one tone. 16 by 16, as Minecraft's own."""
import struct, zlib
STEEL = [(43, 42, 62), (78, 80, 108), (113, 118, 150), (152, 159, 190), (194, 201, 224), (236, 241, 250)]
VIOLET = [(54, 26, 98), (90, 50, 160), (130, 82, 216), (170, 126, 246), (208, 178, 255), (242, 230, 255)]
GOLD = [(94, 50, 18), (160, 94, 26), (222, 150, 46), (250, 204, 92), (255, 242, 176)]
DARK = [(20, 20, 32), (33, 34, 51), (49, 51, 74)]
WOOD = [(50, 32, 28), (90, 58, 44), (134, 92, 66)]
LEAF = [(24, 66, 30), (48, 118, 42), (96, 178, 58), (172, 226, 98)]
PINK = [(140, 28, 84), (222, 62, 126), (255, 132, 178), (255, 214, 230)]
TIER = {1: [(18, 66, 92), (30, 114, 148), (58, 170, 204), (112, 216, 238), (178, 242, 252), (240, 255, 255)],
        2: [(14, 74, 44), (26, 122, 62), (56, 178, 86), (108, 226, 124), (176, 250, 172), (240, 255, 236)],
        3: [(104, 50, 10), (170, 92, 18), (226, 142, 38), (252, 190, 78), (255, 226, 142), (255, 250, 220)],
        4: [(104, 18, 66), (168, 38, 104), (224, 72, 142), (252, 124, 180), (255, 184, 214), (255, 238, 246)]}
TONES = {"0": STEEL[0], "1": STEEL[1], "2": STEEL[2], "3": STEEL[3], "4": STEEL[4], "5": STEEL[5], **dict(zip("abcdef", VIOLET)), **dict(zip("ghijk", GOLD)),
         **dict(zip("xyz", DARK)), **dict(zip("qrs", WOOD)), **dict(zip("lmno", LEAF)), **dict(zip("PQRS", PINK))}
CLEAR = (0, 0, 0, 0)

def art(text, tier=None, w=16):
    """Reads a picture. A to F are the tones of a tier, or of a given row of colours."""
    t = {**TONES, **(dict(zip("ABCDEF", tier)) if tier else {})}; rows = text.split()
    assert all(len(r) == w for r in rows), [(i, len(r), r) for i, r in enumerate(rows) if len(r) != w]
    return [[CLEAR if c == "." else (*t[c], 255) for c in r] for r in rows]
DARKER = {**{b: a for r in ("012345", "abcdef", "ghijk", "xyz", "qrs", "lmno", "PQRS", "ABCDEF") for a, b in zip(r, r[1:])}}
KEEP = set("0agxqlPA.")
def mirror(text, shade=True, but=""):
    """Half a picture gives the whole one; the right side is a tone darker, away from the light."""
    out = []
    for r in text.split():
        out.append(r + "".join(c if not shade or c in KEEP or c in but or DARKER.get(c) in KEEP else DARKER.get(c, c) for c in reversed(r)))
    return "\n".join(out)
def over(low, top, x0=0, y0=0):
    out = [list(r) for r in low]
    for y, r in enumerate(top):
        for x, p in enumerate(r):
            if p[3] and 0 <= y + y0 < len(out) and 0 <= x + x0 < len(out[0]): out[y + y0][x + x0] = p
    return out
def big(rows, k): return [[p for p in r for _ in range(k)] for r in rows for _ in range(k)]
def save(path, rows):
    path.parent.mkdir(parents=True, exist_ok=True); h, w = len(rows), len(rows[0])
    raw = b"".join(b"\0" + bytes(v for p in r for v in p) for r in rows)
    chunk = lambda t, d: struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
    path.write_bytes(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))
