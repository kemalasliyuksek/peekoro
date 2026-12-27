"""What Peeko can wear. Every pose is drawn in one of four ways (from the front, from the side, around the
edge, turning on the spot), and each of them asks here what to draw on the head, the face and the neck."""
import math
from contextlib import contextmanager

SLOTS = ("neck", "head", "face")  # drawn in this order
WORN = []  # the names of what it wears now
# Peeko walks to the left as a mirrored picture. What it wears on one side has to stay on that side
MIRRORED = [False]

BLUE, BLUE_L, BLUE_D = (63, 111, 181), (110, 156, 216), (44, 80, 138)
WOOL, WOOL_D = (247, 243, 233), (214, 205, 188)
STRAW, STRAW_L, STRAW_D = (226, 186, 104), (246, 218, 148), (176, 134, 66)
GOLD, GOLD_L, GOLD_D = (246, 196, 62), (255, 236, 150), (190, 132, 36)
RED, RED_L, RED_D = (206, 58, 62), (240, 112, 104), (150, 36, 50)
PETAL, PETAL_D = (253, 253, 250), (158, 168, 208)
GREEN, GREEN_D = (58, 146, 98), (36, 104, 72)
TIE, TIE_L, TIE_D = (236, 122, 40), (255, 178, 98), (170, 72, 22)  # no theme has this one
BRASS = (92, 48, 22)
FRAME, FRAME_L = (24, 18, 34), (172, 204, 238)
STAR, STAR_L, STAR_D, STAR_DOT = (240, 112, 48), (255, 170, 92), (128, 42, 26), (255, 226, 170)
SHELL, SHELL_L, SHELL_D = (240, 150, 96), (255, 242, 216), (124, 74, 56)
CAP_D, NAVY, VISOR, VISOR_L = (120, 134, 172), (38, 56, 112), (24, 24, 36), (104, 116, 150)
FELT, FELT_L, FELT_D = (92, 56, 46), (128, 84, 64), (58, 34, 34)
FEATHER, FEATHER_L, FEATHER_D = (38, 176, 178), (150, 232, 222), (20, 108, 122)
YELLOW, VIOLET = (255, 214, 76), (142, 92, 214)
INKS = {
    "b": BLUE, "B": BLUE_L, "n": BLUE_D, "w": WOOL, "W": WOOL_D, "s": STRAW, "S": STRAW_L, "z": STRAW_D,
    "g": GOLD, "G": GOLD_L, "o": GOLD_D, "r": RED, "R": RED_L, "d": RED_D, "p": PETAL, "P": PETAL_D,
    "e": GREEN, "D": GREEN_D, "t": TIE, "T": TIE_L, "u": TIE_D,
    "x": STAR, "X": STAR_L, "v": STAR_D, "l": STAR_DOT, "a": FRAME,
    "c": SHELL, "C": SHELL_L, "h": SHELL_D, "q": CAP_D, "N": NAVY, "k": VISOR, "K": VISOR_L,
    "j": FELT, "J": FELT_L, "i": FELT_D, "f": FEATHER, "F": FEATHER_L, "H": FEATHER_D,
    "Y": YELLOW, "m": VIOLET, "O": BRASS,
}  # fmt: skip


def both(rows):
    """The left half with its mirror image. Upper-case letters are lit, so they stay on the left"""
    dark = {"B": "b", "S": "s", "G": "g", "R": "r"}
    return [row + "".join(dark.get(k, k) for k in row[::-1]) for row in rows]


def feathered(rows, feather, x):
    """The same rows with a feather behind them, which begins at the top in this column"""
    wide = len(rows[-1])
    out = []
    for j in range(max(len(rows), len(feather))):
        row = list(rows[j]) if j < len(rows) else ["."] * wide
        for i, k in enumerate(feather[j] if j < len(feather) else ""):
            if row[x + i] == ".":
                row[x + i] = k
        out.append("".join(row))
    return out


# What sits on the head: its rows, and where the left end of the first one is on the head from the front.
# Those that are the same on both sides are drawn as a half.
HATS = {
    "beanie": (both(["..........R", ".........Rr", ".........rd", ".......Bbbb", ".....BBbbbb", "....BBbbbbb", "...BBbbbbbb", "...Bbbbbbbb", "..bbbbbbbbb", "..nnnnnnnnn", ".wwwwwwwwww", ".wWwWwWwWwW"]), 0, -10),
    "straw_hat": (both([".........SSSss", ".......SSSssss", "......SSssszss", "......Ssszssss", "......bbbbbbbb", "......nnnnnnnn", "..SSSSSssssszs", "SSsssszsssssss", ".zzzzzzzzzzzzz"]), -3, -7),
    "crown": (both(["....r.....r", "....g.....g", "....Gg...gg", "....Ggg.ggg", "....Ggggggg", "....Ggrgggb", "....ooooooo"]), 0, -6),
    "flower": (["..PpP..", ".PpppP.", "PppGppP", "PpGgopP", "PppoppP", ".PpppP.", "eePpPDe"], -1, -5),
    "starfish": (["....v....", "...vXv...", "...vXv...", "vvvXxxvvv", "vXXxlxxxv", ".vxlxlxv.", "..vxxxv..", ".vXxvxxv.", ".vvv.vvv."], -3, -7),
    "sailor_cap": (both([".....qqqqqq", "...qqwwwwww", "..qwwwwwwww", "..qwwwwwwww", "...qWWWWWWW", "...NNNNNNNg", "...NNNNNNgG", "...NNNNNNNg", "...kkkkkkkk", "....kKKKkkk"]), 0, -8),
    "pirate_hat": (feathered(["." * 30] * 5 + both(["...........gggg", ".........ggjjjj", ".......ggJjjjjj", ".....ggJjjjjjjC", "..gggJjjjjjjjCC", "ggJjjjjjjjjjjcC", "gjjjjjjjjjjjjjc", ".iiiiiiiiiiiiii", "....iiiiiiiiiii"]), ["....HHH...", "..HHFFfHH.", ".HFFFffH.H", ".HFfFfHH..", "HFfFfH....", "HFFfHH....", "HFffH.....", "HFfH......", ".HfH......"], 19), -4, -12),
}  # fmt: skip
# Not red: around a neck, or on the floor beside a sleeping head, that looks like blood
SCARF_END = ["Bbn", "wwW", "Bbn", "wwW"]
SCARF_LIES = ["BwBBwB", "bWbbWb"]
BOW = ["uu.....uu", "uTtuuuTtu", "uTttTtttu", "uttuuuttu", "uu.....uu"]
BOW_SIDE = ["uu.....", "uTtu.uu", "uTtuTtu", "uttu.uu", "uu....."]  # the far loop is narrow
PENDANT = ["..hhh..", ".hcCch.", "hCcCcCh", "hCcCcCh", ".hcCch.", "..h.h.."]
# One blossom below the mouth and one on each side of it, each with the vine behind it
BLOSSOMS = {-1: ["DmDe", "mYmD", "DmDe"], 0: ["DxDe", "xpxD", "DxDe"], 1: ["DfDe", "fpfD", "DfDe"]}
GARLAND_LIES = ["DxDeDmD", "xpxDmYm", "DxDeDmD"]
LYING = {"scarf": SCARF_LIES, "bow_tie": BOW, "necklace": PENDANT, "garland": GARLAND_LIES}
GOGGLE = ["..HHHHH..", ".HFFfffH.", "HFF...ffH", "HF.....fH", "Hf.....fH", "Hf.....fH", ".Hf...fH.", "..HHHHH.."]
GOGGLE_NARROW = ["..HHH..", ".HFffH.", "HF...fH", "HF...fH", "Hf...fH", "Hf...fH", ".Hf.fH.", "..HHH.."]
# Bright inside and dark outside, so that one of them stands out in every theme. The side to the mouth has
# only one line, or it would cover it
MONOCLE = ["..OOOO..", ".OGGGgO.", "OGG...gO", "OG.....o", "OG.....o", "Og.....o", "Ogg...oO", ".OgggoO.", "..OOOO.."]
MONOCLE_NARROW = ["..OO..", ".OGgO.", "OG...o", "OG...o", "OG...o", "Og...o", "Og...o", ".OgoO.", "..OO.."]
ON_ONE_SIDE = ("flower", "starfish")
ARMS = {"goggles": FEATHER_D}
PAIRS = ("glasses", "goggles")  # for both eyes
ITEMS = {
    **dict.fromkeys(HATS, "head"), **dict.fromkeys(("glasses", "monocle", "goggles"), "face"),
    **dict.fromkeys(("scarf", "bow_tie", "necklace", "garland"), "neck"),
}  # fmt: skip


@contextmanager
def wearing(*names):
    before = list(WORN)
    WORN[:] = sorted(names, key=lambda name: SLOTS.index(ITEMS[name]))
    try:
        yield
    finally:
        WORN[:] = before


@contextmanager
def mirrored():
    MIRRORED[0] = not MIRRORED[0]
    try:
        yield
    finally:
        MIRRORED[0] = not MIRRORED[0]


def worn(slot):
    return next((name for name in WORN if ITEMS[name] == slot), None)


def rows_of(name):
    """In the 22 columns of a head: the rows, the first column and the first row"""
    rows, x, y = HATS[name]
    return ([row[::-1] for row in rows], 22 - x - len(rows[0]), y) if MIRRORED[0] else (rows, x, y)


def stamp(put, rows, x, y):
    for j, row in enumerate(rows):
        for i, k in enumerate(row):
            if k != ".":
                put(x + i, y + j, INKS[k])


def hat(put, x, y):
    """x, y: the upper left corner of a head of 22 columns"""
    if name := worn("head"):
        rows, dx, dy = rows_of(name)
        stamp(put, rows, x + dx, y + dy)


def hat_turning(put, x, y, side, near, front):
    """What sits on one side goes around with the head. side: how far that side is to the right of the middle.
    near: whether it is on our side. front: whether the head is drawn already"""
    name = worn("head")
    if name not in ON_ONE_SIDE:
        if front:
            hat(put, x, y)
    elif near == front:
        rows, _, dy = HATS[name]
        stamp(put, rows, round(x + 10.5 + side - len(rows[0]) / 2), y + dy)


def collar(put, x, y, wide, middle, show=1.0):
    """x, y: where the row below the chin begins. middle: below the mouth. show: how much of what hangs
    at the front can be seen, from the side or from behind"""
    name = worn("neck")
    if name == "scarf":
        for i in range(wide):
            for j, k in enumerate("wwW" if i % 5 > 2 else "Bbn"):
                put(x + i, y + j, INKS[k])
        if show > 0.3:
            end = middle - 6 if MIRRORED[0] else middle + 3
            stamp(put, SCARF_END, max(x + 1, min(x + wide - 4, end)), y + 3)
    elif name == "bow_tie" and show > 0.8:
        stamp(put, BOW, middle - 4, y)
    elif name == "bow_tie" and show > 0.2:  # the far loop is on the side it looks to
        right = middle >= x + wide / 2
        stamp(put, BOW_SIDE if right else [row[::-1] for row in BOW_SIDE], middle - (4 if right else 2), y)
    elif name == "necklace":
        for i in range(2, wide - 2):
            put(x + i, y + sag(x + i, x, wide, middle, 1), INKS["C" if i % 3 == 1 else "h"])
        if show > 0.3:
            stamp(put, PENDANT, max(x, min(x + wide - 7, middle - 3)), y + 2)
    elif name == "garland":
        for i in range(1, wide - 1):
            for j, k in enumerate(blossom(x + i - middle, show > 0.3)):
                if k != ".":  # a whole blossom hangs equally deep
                    put(x + i, y + j + sag(middle + (x + i - middle + 1) // 4 * 4, x, wide, middle, 2 * show), INKS[k])


def blossom(i, sides=True):
    """A column of the garland, from above. i: how far it is to the right of the mouth"""
    n = (i + 1) // 4
    return [row[(i + 1) % 4] for row in BLOSSOMS[n]] if n == 0 or sides and n in BLOSSOMS else ["De"[i % 2], "eD"[i % 2], "."]


def sag(i, x, wide, middle, deep):
    """How far down something hangs in this column: most below the mouth"""
    far = max(middle - x, x + wide - 1 - middle, 1)
    return round(deep * (1 - ((i - middle) / far) ** 2))


def on_the_floor(put, x, y, out):
    """Asleep the chin covers the neck, so the end comes out beside the head. x: the right end of the head,
    y: the floor. out: how far it is out, 0 to 1"""
    name = worn("neck")
    if name:
        rows = LYING[name]
        stamp(put, rows, x - round((len(rows[0]) + 1) * (1 - out)), y - len(rows))


def monocle(put, rows, x, y):
    """x, y: the middle of the eye"""
    wide = len(rows[0])
    if MIRRORED[0]:
        stamp(put, [row[::-1] for row in rows], x - wide // 2 + 1, y - 4)
    else:
        stamp(put, rows, x - wide // 2, y - 4)


def lens(put, x, y, name):
    """A ring around an eye, whose middle is x, y"""
    if name == "goggles":
        stamp(put, GOGGLE, x - 4, y - 4)
        return
    if name == "monocle":
        monocle(put, MONOCLE, x, y)
        return
    dark, light = FRAME, FRAME_L
    for i in (-1, 0, 1):
        for a, b in ((i, -3), (i, 3), (-3, i), (3, i)):
            put(x + a, y + b, dark)
    for a, b in ((-2, -2), (2, -2), (-2, 2), (2, 2)):
        put(x + a, y + b, dark)
    for a, b in ((-1, -3), (-2, -2)):
        put(x + a, y + b, light)


def narrow_lens(put, x, y, name):
    """The same, seen from the side"""
    if name == "goggles":
        stamp(put, GOGGLE_NARROW, x - 3, y - 4)
        return
    if name == "monocle":
        monocle(put, MONOCLE_NARROW, x, y)
        return
    dark = FRAME
    for j in range(-2, 3):
        for a in (-2, 2):
            put(x + a, y + j, dark)
    for a in (-1, 0, 1):
        for b in (-3, 3):
            put(x + a, y + b, dark)


def chain(put, x, y):
    """Hangs from the outer side of the monocle"""
    for n, (a, b) in enumerate(((4, 3), (4, 4), (5, 5), (5, 6), (4, 7), (4, 8))):
        put(x + (a if MIRRORED[0] else -a), y + b, (BRASS, GOLD_L)[n % 2])


def spectacles(put, left, right, y, ends=()):
    """left, right: the middles of the eyes. ends: where the arms of the glasses go behind the head"""
    name = worn("face")
    if name == "monocle":  # on the eye that can still be seen when Peeko looks around the edge
        x = right if MIRRORED[0] else left
        lens(put, x, y, name)
        chain(put, x, y)
    elif name:
        for x in range(left + 4, right - 3):
            put(x, y - 1, ARMS.get(name, FRAME))
        for x in (left, right):
            lens(put, x, y, name)
        for a, b in ends:
            for x in range(a, b):
                put(x, y - 1, ARMS.get(name, FRAME))


def spectacles_from_the_side(put, x, y):
    """x, y: the upper left corner of the head, which looks to the right"""
    name = worn("face")
    if name == "monocle" and MIRRORED[0]:
        narrow_lens(put, x + 17, y + 5, name)
    elif name == "monocle":
        lens(put, x + 11, y + 5, name)
        chain(put, x + 11, y + 5)
    elif name:
        lens(put, x + 11, y + 5, name)
        put(x + 15, y + 4, ARMS.get(name, FRAME))  # of the far one only the rim, or it runs into the eye
        for j in range(3, 7):
            put(x + 19, y + j, ARMS.get(name, FRAME))
        for i in range(2, 8):
            put(x + i, y + 4, ARMS.get(name, FRAME))


def spectacles_turning(put, x, y, eyes):
    """x: the middle of the head. eyes: for the left and the right one, how far it is to the right and towards us"""
    name = worn("face")
    if not name:
        return
    seen = [(a, z, side) for (a, z), side in zip(eyes, (-1, 1)) if z > 1]
    for a, z, side in seen:
        near = z > 5
        most = 8 if name in PAIRS else 10  # a single one follows the eye to the edge of the head
        middle = round(x + max(-most, min(most, a)))
        if name in PAIRS or side == (1 if MIRRORED[0] else -1):
            (lens if near else narrow_lens)(put, middle, y, name)
    if name in PAIRS and len(seen) == 2:
        for i in range(round(x + seen[0][0]) + 4, round(x + seen[1][0]) - 3):
            put(i, y - 1, ARMS.get(name, FRAME))


def neck_at_the_edge(put, x, y, tilt):
    """x, y: the middle of the head. The paws hold on to the edge on the right"""
    name = worn("neck")
    down = lambda u, v: (x + u * math.cos(tilt) + v * math.sin(tilt), y - u * math.sin(tilt) + v * math.cos(tilt))  # noqa: E731
    if name == "bow_tie":  # upright, as the eyes are
        a, b = down(-3.5, 8.5)
        stamp(put, BOW, round(a) - 4, round(b) - 2)
    elif name == "necklace":
        for i in range(48):
            put(*down(-6.5 + i / 4, 6.5 + sag(i, 0, 48, 14, 1)), INKS["C" if i // 4 % 3 == 1 else "h"])
        a, b = down(-3, 8)
        stamp(put, PENDANT, round(a) - 3, round(b))
    elif name == "garland":
        for i in range(48):
            for j in range(12):
                u = i // 4 - 3
                if (k := blossom(u)[j // 4]) != ".":
                    put(*down(-6.5 + i / 4, 5.5 + j / 4 + sag((u + 1) // 4 * 16 + 14, 0, 48, 14, 2)), INKS[k])
    elif name == "scarf":
        a, b = down(-5, 8)
        stamp(put, SCARF_END, round(a), round(b) + 1)
        for i in range(48):  # in small steps, or it gets holes
            for j in range(16):
                u, v = -6.5 + i / 4, 5 + j / 4
                put(*down(u, v), INKS[("wwW" if i // 4 % 5 > 2 else "Bbn")[(v >= 7) + (v >= 8)]])


def hat_at_the_edge(put, x, y, tilt, wide, high):
    """Around the edge the head is tilted, so what it wears is too. x, y: the middle of the head"""
    if not worn("head"):
        return
    spots = {}
    hat(lambda i, j, c: spots.update({(i, j): c}), 0, 0)
    cos, sin = math.cos(tilt), math.sin(tilt)
    for b in range(high):
        for a in range(wide):
            u, v = (a - x) * cos - (b - y) * sin, (a - x) * sin + (b - y) * cos
            if colour := spots.get((math.floor(u + 11), math.floor(v + 6))):
                put(a, b, colour)
