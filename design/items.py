"""The things Peeko can wear without Peeko, as the window shows them. A hat looks the same there. What goes
around the neck is half hidden on Peeko and glasses show its face, so these are drawn anew."""
import math
from pathlib import Path
from PIL import Image
from wear import FRAME_L, GOGGLE, HATS, INKS, ITEMS

WORN = Path(__file__).parent.parent / "crates" / "app" / "assets" / "worn"
# Peeko's dark frames could not be seen on the dark card
OWN = {**INKS, "A": (98, 90, 128), "L": (228, 241, 252), "M": FRAME_L}
LENS = ["..AAAA..", ".ALLMMA.", "ALLMMMMA", "ALMMMMMA", "AMMMMMMA", ".AMMMMA.", "..AAAA.."]
HALF_BOW = ["uu....", "uTtu..", "uTTttu", "uTttuu", "utttuu", "uttttu", "uttu..", "uu...."]
KNOT = ["...", "...", "uuu", "uTu", "utu", "uuu", "...", "..."]


def pair(lens, arm, bridge, at):
    """Two of them, the lines between and beside them in these rows"""
    gap = [("." if j not in at else arm) for j in range(len(lens))]
    return [g + row + g * bridge + row + g for g, row in zip(gap, lens)]


def filled(rows):
    """With glass inside"""
    inside = lambda row: row.strip(".").replace(".", "M")  # noqa: E731
    return [row.replace(row.strip("."), inside(row)) for row in rows]


def garland():
    around = [math.radians(a) for a in range(0, 360, 4)]
    dots = {(round(10.5 + 8.6 * math.cos(a)), round(7 + 5.6 * math.sin(a))): "D" for a in around}
    centres = [(10.5 + 8.6 * math.cos(math.radians(a)), 7 + 5.6 * math.sin(math.radians(a))) for a in range(18, 378, 36)]
    for x, y in centres:
        for i, j in ((-1, -1), (1, -1), (-1, 1), (1, 1)):
            dots[round(x) + i, round(y) + j] = "eD"[j > 0]
    for n, (x, y) in enumerate(centres):
        for i, j in ((0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)):
            dots[round(x) + i, round(y) + j] = "xmYf"[n % 4] if i or j else "YYxY"[n % 4]
    return ["".join(dots.get((x, y), ".") for x in range(22)) for y in range(15)]


ALONE = {
    **{name: rows for name, (rows, _, _) in HATS.items()},
    "glasses": pair(LENS, "A", 4, (2,)),
    "goggles": pair(filled(GOGGLE), "H", 2, (3, 4)),
    "monocle": ["..gGGg...", ".gLLMMg..", "gLLMMMMg.", "GLMMMMMg.", "GMMMMMMo.", "gMMMMMMo.", ".gMMMMo..", "..gooo.g.", ".......o.", "........g", ".......o."],
    "scarf": [
        "....nnnnnnnnnn....", "..nnbbwwbbwwbbnn..", ".nbbnnnnnnnnnnbbn.", "nwwn..........nwwn", "nbbBn........nBbbn",
        "nbBwwnnnnnnnnwwbbn", ".nwwBBbbwwBBbbwwn.", "..nnbbwwbBbwwbnn..", "....nnnnnBbbbn....", "........nwwwwn....",
        "........nBbbbn....", "........nwwwwn....", "........nBbbbn....", "........w.w.w.....",
    ],
    "bow_tie": [left + knot + left[::-1] for left, knot in zip(HALF_BOW, KNOT)],
    "necklace": [
        "c.............c", "h.............h", "c.............c", ".h...........h.", ".c...........c.", "..hc..hhh..ch..",
        "....hhcCchh....", "....hCcCcCh....", "....hCcCcCh....", ".....hcCch.....", "......h.h......",
    ],
    "garland": garland(),
}  # fmt: skip


def picture(name):
    rows = ALONE[name]
    assert len({len(row) for row in rows}) == 1, name
    image = Image.new("RGBA", (len(rows[0]), len(rows)))
    for y, row in enumerate(rows):
        for x, ink in enumerate(row):
            if ink != ".":
                image.putpixel((x, y), (*OWN[ink], 255))
    return image.crop(image.getbbox())


def export():
    for name in ITEMS:
        picture(name).save(WORN / name / "item.png", optimize=True)


if __name__ == "__main__":
    export()
