"""Peeko listens to music: headphones on, a nod, a sway and a hop, headphones off."""
import math
from pathlib import Path
from PIL import Image
import weather
from poses import BG, GR, GY, H, MORPHS, W, cell

BAND, BAND_L = (92, 98, 126), (138, 144, 174)
CUP, CUP_L, CUP_D = (84, 192, 216), (158, 226, 240), (48, 136, 164)
NOTES = [(204, 126, 30), (52, 144, 198), (208, 86, 146)]
weather.AIR.update(NOTES)
SINGLE = [".##.", ".#.#", ".#..", ".#..", "##..", "##.."]
PAIR = [".#####", ".#...#", ".#...#", ".#...#", "##..##", "##..##"]
BEAT = 6
ON, OFF = 16, 88  # the headphones sit on the head from here to there
END = 102


class Scene(weather.Scene):
    def __init__(self, q, bg, gr, **pose):
        super().__init__(q, bg, gr, **pose)
        self.behind = {bg}  # what is behind Peeko does not cover its gills


def headphones(s, up=0, behind=False):
    """up: how far above the head"""
    left, y = s.cx - 11, s.head - up
    # The band follows the head, one pixel thick at its corners
    for x, dy, w in ((4, -2, 14), (2, -1, 18), (1, 0, 3), (18, 0, 3), (0, 1, 2), (20, 1, 2), (-1, 2, 2), (21, 2, 2), (-1, 3, 1), (22, 3, 1)):
        s.box(left + x, y + dy, w, 1, BAND, behind)
    s.box(left + 6, y - 2, 6, 1, BAND_L, behind)
    if behind and up < 6:
        return  # they would show between the gills
    for side in (0, 1):
        x = left + (20 if side else -2)
        s.box(x, y + 4, 4, 6, CUP, behind)
        s.box(x + (0 if side else 3), y + 4, 1, 6, BAND, behind)  # the cushion
        s.box(x + (1 if side else 0), y + 4, 3, 1, CUP_L, behind)
        s.box(x + (1 if side else 0), y + 9, 3, 1, CUP_D, behind)


def note(s, age, x, kind, colour):
    """Rises beside Peeko. Comes and goes as a dot."""
    if not 0 <= age < 20:
        return
    y = 22 - age
    x += round(math.sin(age / 3) * 0.6 - 0.1)
    if age < 2 or age > 17:
        s.box(x + 1, y + 2, 1 if age in (0, 19) else 2, 1 if age in (0, 19) else 2, colour, behind=True)
        return
    for j, row in enumerate(kind):
        for i, k in enumerate(row):
            if k == "#":
                s.dot(x + i, y + j, colour, behind=True)


# frame it starts in, place, kind, colour
SONG = [(20, 2, 0, 0), (29, 46, 0, 1), (38, 2, 0, 2), (45, 46, 0, 0), (56, 2, 0, 1), (64, 45, 1, 2), (70, 2, 0, 0)]


# How far above the head, and where the paws are. Nothing: not there, or down
COMING = {4: (-3, 0), 5: (0, 0), 6: (3, 0), 7: (6, 0), 8: (8, 1), 9: (8, 3), 10: (5, 3), 11: (2, 2), 12: (0, 2), 13: (0, 2), 14: (0, 2), 15: (0, 1)}
LEAVING = {0: (0, 1), 1: (0, 2), 2: (2, 2), 3: (5, 3), 4: (8, 3), 5: (8, 1), 6: (6, 0), 7: (3, 0), 8: (0, 0), 9: (-3, 0)}
PAWS = [None, ((0, 1), (19, 1)), ((-1, -2), (21, -2)), ((-2, -6), (22, -6))]


def music(q, bg, gr):
    frames = []
    for f in range(END):
        pose = {"mouth": "smile", "perk": 0.1}
        up, paws, behind = None, 0, False
        if f < ON:
            up, paws = COMING.get(f, (None, 0))
            behind = f < 9
            if 2 <= f < 12:
                pose["look"] = (0, -1)
            if 5 <= f < 12:
                pose.update(mouth="breath", perk=0.25)
            if f in (12, 13):  # they land
                pose.update(hb=1, eyes="squeezed", mouth="flat", perk=-0.2)
        elif f < OFF:
            up = 0
            at, beat = (f - ON) % BEAT, (f - ON) // BEAT
            pose.update(hb=(1, 2, 1, 0, 0, 0)[at], perk=0.28 if at in (3, 4) else 0.05, eyes="shut" if beat < 2 else "happy")
            if 4 <= beat < 8:  # sways, a paw up on the side it leans to
                side = 1 if beat % 2 else -1
                pose.update(hb=1 if at < 3 else 0, lean=side * (0, 1, 2, 2, 1, 0)[at])
                if side < 0 and 0 < at < 5:
                    pose["right"] = ((21, 1), (23, -2), (23, -2), (21, 1))[at - 1]
            elif 8 <= beat < 10:  # hops
                pose.update(mouth="open", hb=1 if at in (0, 5) else 0, jump=(0, 1, 3, 3, 1, 0)[at], perk=(0, 0.1, 0.4, 0.5, 0.3, 0.1)[at])
                if 1 <= at <= 4:
                    pose.update(left=(-1, 0), right=(20, 0))
            elif beat >= 10:
                pose.update(eyes="open", look=(1, 0) if beat == 10 else (0, 0))
        else:
            up, paws = LEAVING.get(f - OFF, (None, 0))
            behind = f - OFF > 4
            if 1 < f - OFF < 8:
                pose.update(look=(0, -1), perk=0.2)
            if f - OFF == 10:
                pose["eyes"] = "shut"
        if paws:
            pose["left"], pose["right"] = PAWS[paws]
        s = Scene(q, bg, gr, **pose)
        if up is not None:
            headphones(s, up, behind)
            if paws > 1:  # in front of the cups
                y = s.body + s.pose["hb"] + PAWS[paws][0][1]
                for x in (PAWS[paws][0][0], PAWS[paws][1][0]):
                    s.box(s.cx - 11 + x, y, 2, 2, q["l"])
                    s.box(s.cx - 11 + x, y + 2, 2, 1, q["c"])
        for start, x, kind, colour in SONG:
            note(s, f - start, x, (SINGLE, PAIR)[kind], NOTES[colour])
        frames.append((s.im, s.pose["dx"]))
    return frames


ACTS = {"music": music}


def preview(q, bg, gr):
    idle = [cell(q, 0, f, bg, gr) for f in range(24)]
    return idle[:10] + [im for im, _ in music(q, bg, gr)] + idle[:12]


if __name__ == "__main__":
    size = 7
    rows = [preview(MORPHS[0], BG, GR), preview(MORPHS[0], (246, 246, 248), (222, 222, 228))]
    frames = []
    for pair in zip(*rows):
        sheet = Image.new("RGB", (2 * W * size + 8, H * size), (20, 20, 22))
        for i, im in enumerate(pair):
            sheet.paste(im.resize((W * size, H * size), 0), (i * (W * size + 8), 0))
        frames.append(sheet)
    out = Path(__file__).parent / "gifs" / "music.gif"
    frames[0].save(out, save_all=True, append_images=frames[1:], duration=100, loop=0)
