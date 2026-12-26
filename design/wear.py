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
BRASS = (138, 88, 26)
FRAME, FRAME_L = (24, 18, 34), (172, 204, 238)
INKS = {
    "b": BLUE, "B": BLUE_L, "n": BLUE_D, "w": WOOL, "W": WOOL_D, "s": STRAW, "S": STRAW_L, "z": STRAW_D,
    "g": GOLD, "G": GOLD_L, "o": GOLD_D, "r": RED, "R": RED_L, "d": RED_D, "p": PETAL, "P": PETAL_D,
    "e": GREEN, "D": GREEN_D, "t": TIE, "T": TIE_L, "u": TIE_D,
}  # fmt: skip


def both(rows):
    """The left half with its mirror image. Upper-case letters are lit, so they stay on the left"""
    dark = {"B": "b", "S": "s", "G": "g", "R": "r"}
    return [row + "".join(dark.get(k, k) for k in row[::-1]) for row in rows]


# What sits on the head: its rows, and where the left end of the first one is on the head from the front.
# Those that are the same on both sides are drawn as a half.
HATS = {
    "beanie": (both(["..........R", ".........Rr", ".........rd", ".......Bbbb", ".....BBbbbb", "....BBbbbbb", "...BBbbbbbb", "...Bbbbbbbb", "..bbbbbbbbb", "..nnnnnnnnn", ".wwwwwwwwww", ".wWwWwWwWwW"]), 0, -10),
    "straw_hat": (both([".........SSSss", ".......SSSssss", "......SSssszss", "......Ssszssss", "......bbbbbbbb", "......nnnnnnnn", "..SSSSSssssszs", "SSsssszsssssss", ".zzzzzzzzzzzzz"]), -3, -7),
    "crown": (both(["....r.....r", "....g.....g", "....Gg...gg", "....Ggg.ggg", "....Ggggggg", "....Ggrgggb", "....ooooooo"]), 0, -6),
    "flower": (["..PpP..", ".PpppP.", "PppGppP", "PpGgopP", "PppoppP", ".PpppP.", "eePpPDe"], -1, -5),
}  # fmt: skip
# Not red: around a neck, or on the floor beside a sleeping head, that looks like blood
SCARF_END = ["Bbn", "wwW", "Bbn", "wwW"]
SCARF_LIES = ["BwBBwB", "bWbbWb"]
BOW = ["Tt...tT", "tTtuTtu", "ttTutTu", "tutuutu", "u.....u"]
BOW_SIDE = ["Tt..", "ttTu", "ttuu", "tu.."]
ITEMS = {**dict.fromkeys(HATS, "head"), "glasses": "face", "monocle": "face", "scarf": "neck", "bow_tie": "neck"}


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
    if worn("head") != "flower":
        if front:
            hat(put, x, y)
    elif near == front:
        rows, _, dy = HATS["flower"]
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
        stamp(put, BOW, middle - 3, y)
    elif name == "bow_tie" and show > 0.2:  # one loop and the knot, which is on the side it looks to
        right = middle >= x + wide / 2
        stamp(put, BOW_SIDE if right else [row[::-1] for row in BOW_SIDE], middle - (3 if right else 0), y)


def on_the_floor(put, x, y, out):
    """Asleep the chin covers the neck, so the end comes out beside the head. x: the right end of the head,
    y: the floor. out: how far it is out, 0 to 1"""
    name = worn("neck")
    if name:
        rows = SCARF_LIES if name == "scarf" else BOW_SIDE
        stamp(put, rows, x - round((len(rows[0]) + 1) * (1 - out)), y - len(rows))


def lens(put, x, y, name):
    """A ring around an eye, whose middle is x, y"""
    dark, light = (BRASS, GOLD_L) if name == "monocle" else (FRAME, FRAME_L)
    for i in (-1, 0, 1):
        for a, b in ((i, -3), (i, 3), (-3, i), (3, i)):
            put(x + a, y + b, dark)
    for a, b in ((-2, -2), (2, -2), (-2, 2), (2, 2)):
        put(x + a, y + b, dark)
    for a, b in ((-1, -3), (-2, -2)):
        put(x + a, y + b, light)


def narrow_lens(put, x, y, name):
    """The same, seen from the side"""
    dark = BRASS if name == "monocle" else FRAME
    for j in range(-2, 3):
        for a in (-2, 2):
            put(x + a, y + j, dark)
    for a in (-1, 0, 1):
        for b in (-3, 3):
            put(x + a, y + b, dark)


def chain(put, x, y):
    """Hangs from the outer side of the monocle"""
    for n, (a, b) in enumerate(((3, 3), (4, 4), (4, 5), (5, 6), (5, 7))):
        put(x + (a if MIRRORED[0] else -a), y + b, (GOLD, BRASS)[n % 2])


def spectacles(put, left, right, y, ends=()):
    """left, right: the middles of the eyes. ends: where the arms of the glasses go behind the head"""
    name = worn("face")
    if name == "monocle":  # on the eye that can still be seen when Peeko looks around the edge
        x = right if MIRRORED[0] else left
        lens(put, x, y, name)
        chain(put, x, y)
    elif name:
        for x in range(left + 4, right - 3):
            put(x, y - 1, FRAME)
        for x in (left, right):
            lens(put, x, y, name)
        for a, b in ends:
            for x in range(a, b):
                put(x, y - 1, FRAME)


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
        put(x + 15, y + 4, FRAME)  # of the far one only the rim, or it runs into the eye
        for j in range(3, 7):
            put(x + 19, y + j, FRAME)
        for i in range(2, 8):
            put(x + i, y + 4, FRAME)


def spectacles_turning(put, x, y, eyes):
    """x: the middle of the head. eyes: for the left and the right one, how far it is to the right and towards us"""
    name = worn("face")
    if not name:
        return
    seen = [(a, z, side) for (a, z), side in zip(eyes, (-1, 1)) if z > 1]
    for a, z, side in seen:
        near = z > 5
        middle = round(x + max(-8, min(8, a)))
        if name == "glasses" or side == (1 if MIRRORED[0] else -1):
            (lens if near else narrow_lens)(put, middle, y, name)
    if name == "glasses" and len(seen) == 2:
        for i in range(round(x + seen[0][0]) + 4, round(x + seen[1][0]) - 3):
            put(i, y - 1, FRAME)


def neck_at_the_edge(put, x, y, tilt):
    """x, y: the middle of the head. The paws hold on to the edge on the right"""
    name = worn("neck")
    down = lambda u, v: (x + u * math.cos(tilt) + v * math.sin(tilt), y - u * math.sin(tilt) + v * math.cos(tilt))  # noqa: E731
    if name == "bow_tie":  # upright, as the eyes are
        a, b = down(-3.5, 8.5)
        stamp(put, BOW, round(a) - 3, round(b) - 2)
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
