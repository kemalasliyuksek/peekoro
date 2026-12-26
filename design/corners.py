"""Little things Peeko does while it hides: only its paws are there, and now and then something else.
Every one starts and ends with the paws at rest."""
import math
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont
from agents import between, ease
from edge_peek import E, EH, edge
from pastimes import FILM, FILM_D, GLINT, OPEN, HALF, SHUT, WING
from poses import BG, MORPHS
from stage import path

KEY = (1, 2, 3)
UPPER, LOWER, REST = 37, 44, 3  # where the paws hold on, and how much of each shows
TIP = [".oooo", "olllc", "olllc", "olllc", ".oooo"]
TOY, TOY_L, TOY_D, STRING = (226, 84, 84), (250, 150, 130), (166, 48, 62), (170, 160, 176)


class Corner:
    def __init__(self, q, bg, im=None):
        self.q, self.bg, self.im = q, bg, im or Image.new("RGB", (E, EH), bg)

    def dot(self, x, y, c):
        x, y = math.floor(x + 0.5), math.floor(y + 0.5)
        if 0 <= x < E and 0 <= y < EH:
            self.im.putpixel((x, y), c)

    def paw(self, y, wide=REST):
        ink = {"o": self.q["d"], "l": self.q["l"], "c": self.q["c"]}
        for j, row in enumerate(TIP):
            for i in range(round(wide)):
                k = row[min(i, 4)]
                if k != ".":
                    self.dot(E - round(wide) + i, round(y) + j, ink[k])

    def paws(self, upper=REST, lower=REST, high=UPPER, low=LOWER):
        self.paw(high, upper)
        self.paw(low, lower)

    def disc(self, x, y, r, c):
        for j in range(math.floor(y - r), math.ceil(y + r) + 1):
            for i in range(math.floor(x - r), math.ceil(x + r) + 1):
                if math.hypot(i - x, j - y) <= r + 0.2:
                    self.dot(i, j, c)

    def sprite(self, rows, x, y, ink):
        for j, row in enumerate(rows):
            for i, k in enumerate(row):
                if k != ".":
                    self.dot(x - len(row) // 2 + i, y - len(rows) // 2 + j, ink[k])

    def bubble(self, x, y, r):
        x, y = round(x), round(y)
        for j in range(-math.ceil(r), math.ceil(r) + 1):
            for i in range(-math.ceil(r), math.ceil(r) + 1):
                if r - 0.7 < math.hypot(i, j) <= r + 0.3:
                    self.dot(x + i, y + j, FILM_D if i + j > r else FILM)
        self.dot(x - round(r * 0.4), y - round(r * 0.4), GLINT)


def steps(*parts):
    """(value, frames) one after the other, gliding from each to the next."""
    out = [parts[0][0]] * parts[0][1]
    for value, count in parts[1:]:
        last = out[-1]
        out += [between(last, value, ease((i + 1) / count)) for i in range(count)]
    return out


def bubble(q, bg):
    """One floats out from behind the edge. One paw pats it away, then the other, and it pops further up."""
    way = [(0, 57, 53), (9, 45, 51), (15, 40, 46), (17, 35, 43), (20, 34, 41), (28, 39, 38), (30, 34, 34), (33, 33, 31), (50, 38, 11)]
    frames, count = [], 51
    # They stop where it begins
    low, high = steps((3, 12), (7, 3), (7, 2), (3, 4), (3, 40)), steps((3, 25), (8, 3), (8, 2), (3, 4), (3, 40))
    for f in range(count + 6):
        s = Corner(q, bg)
        g = min(f, count - 1)
        (a, *here), (b, *there) = next(pair for pair in zip(way, way[1:]) if pair[0][0] <= g <= pair[1][0])
        x, y = (between(u, v, (g - a) / (b - a)) for u, v in zip(here, there))
        s.paws(high[f], low[f])
        if f < count:
            s.bubble(x, y, 4)
        elif f < count + 3:
            for a in range(6):
                d = 4 + 1.6 * (f - count)
                s.dot(x + d * math.cos(a * math.pi / 3 + 0.4), y + d * math.sin(a * math.pi / 3 + 0.4) + (f - count), FILM)
        frames.append(s.im)
    return frames


def tail(q, bg):
    """The tip of its tail comes out above the paws, sways and goes back in."""
    out = steps((0, 2), (17, 9), (17, 34), (0, 9), (0, 2))
    frames = []
    shade = tuple((3 * a + 2 * b) // 5 for a, b in zip(q["c"], q["d"]))
    for f, far in enumerate(out):
        s = Corner(q, bg)
        points = []
        for i in range(30):
            u = i / 29
            sway = math.sin((f - 11) * 0.36 - u * 2) * 5.5 * u**1.3 * max(0, far / 17 - 0.4) / 0.6
            points.append((E + 3 + 19 - far - u * 19, 27 - 7 * u**1.6 + sway, 3.4 * (1 - u**1.7) ** 0.9 + 0.5))
        if far > 0:
            for extra, dy, c in ((0.6, 0.7, q["g"]), (0.6, -0.8, q["g2"]), (0, 0, shade)):
                for x, y, w in points:
                    s.disc(x, y + dy, w + extra, c)
        s.paws()
        frames.append(s.im)
    return frames


def drum(q, bg):
    """Drums a little rhythm on the edge."""
    up, down, rest = (3, 5, 5, 3), 3, 3
    beats = [(0, 0), (4, 1), (8, 0), (10, 1), (12, 0), (18, 1), (22, 0), (24, 1), (26, 0), (30, 0), (30, 1)]
    frames = []
    for f in range(38):
        wide, high = [rest, rest], [0, 0]
        for at, side in beats:
            if 0 <= f - at - 1 < 4:
                wide[side] = up[f - at - 1]
                high[side] = (0, -1, 0, 0)[f - at - 1]
        s = Corner(q, bg)
        s.paws(*wide, UPPER + high[0], LOWER + high[1])
        frames.append(s.im)
    return frames


def peep(q, bg):
    """Looks around the edge with one eye, and is gone again."""
    far = steps((0, 2), (0.8, 8), (0.8, 20), (0, 6), (0, 3))
    frames = []
    for i, e in enumerate(far):
        t = min(1, e / 0.8)
        f = 17
        if e > 0.75 and i in (17, 18, 22, 23):
            f = 19  # its eye shuts
        gaze = (-1, 0) if 13 <= i < 17 else (0, 0) if i < 24 else (0, 1)
        im = edge(q, 9 + 5.9 * t if e < 0.75 else f, bg, scene=False, e=e, gaze=gaze, mouth="smile")
        im.paste(bg, (0, 0, E, 25))  # so little of the tail looks like something else
        s = Corner(q, bg, im.crop((0, 0, E, EH)))
        if e <= 0.3:
            s.paws(3 + (t > 0.1) + (t > 0.25), 3 + (t > 0.1) + (t > 0.25))
        frames.append(s.im)
    return frames


def yoyo(q, bg):
    """Lets a yo-yo go down and come up again, three times."""
    wide = steps((3, 2), (9, 4), (9, 36), (3, 4), (3, 2))
    frames = []
    for f, w in enumerate(wide):
        s, x = Corner(q, bg), E - round(w) + 1
        turn = (f - 7) / 11
        deep = 11 * abs(math.sin(math.pi * turn)) if 0 <= turn <= 3 else 0
        top = LOWER + 3 - 6
        if f >= 2 and w > 3:
            y = round(top + 7 + deep)
            for j in range(LOWER + 1, y):
                s.dot(x + 1, j, STRING)
            s.disc(x + 1, y, 2.6, TOY)
            for a in range(2):  # it spins
                c = math.pi * a + f * 0.9
                s.dot(x + 1 + 1.5 * math.cos(c), y + 1.5 * math.sin(c), TOY_L)
            s.dot(x + 1, y, TOY_D)
        lift = 3 * min(1, (w - 3) / 6)
        s.paws(lower=w, high=UPPER - lift, low=LOWER - lift)
        frames.append(s.im)
    return frames


def butterfly(q, bg):
    """A butterfly comes from behind the edge and rests on its paw, which keeps quite still."""
    coming, going = [(58, 12), (44, 9), (33, 17), (38, 28), (46, 33)], [(46, 33), (37, 26), (31, 14), (43, 7), (59, 12)]
    wings, frames = [OPEN, HALF, SHUT, HALF], []
    wide = steps((3, 17), (8, 5), (8, 32), (3, 5), (3, 20))
    resting = [OPEN] * 3 + [HALF] + [SHUT] * 8 + [HALF]  # mostly shut, or it would draw the eye
    for f in range(74):
        s = Corner(q, bg)
        sits = 24 <= f < 52
        s.paws(upper=wide[f])
        if f < 24:
            x, y = path(coming, f / 23)
        elif sits:
            x, y = 46, 33
        else:
            x, y = path(going, (f - 51) / 22)
        s.sprite((wings[f % 4] if not sits else resting[(f - 24) % 13]), round(x), round(y + (0 if sits else math.sin(f * 1.6) * 0.8)), WING)
        frames.append(s.im)
    return frames


def slip(q, bg):
    """One paw slips off the edge. It holds on with the other, hangs there and climbs back in three pulls."""
    low = [44] * 3 + [45] * 4 + [46] * 4 + [51, 56, 57] + [56] * 6
    wide = [3] * len(low)
    for y in (52, 48, 44):  # reaches out, takes hold higher up and pulls
        low += [low[-1] - 1, y, y, y, y]
        wide += [5, 5, 4, 3, 3]
    low, wide = low + [44] * 3, wide + [3] * 3
    high = steps((3, 11), (6, 2), (6, 17), (3, 6), (3, 10))
    frames = []
    for f, (y, w) in enumerate(zip(low, wide)):
        s = Corner(q, bg)
        s.paws(high[f], w, UPPER + (high[f] > 5), y)
        frames.append(s.im)
    return frames


ACTS = {"bubble": bubble, "tail": tail, "drum": drum, "peep": peep, "yoyo": yoyo, "butterfly": butterfly, "slip": slip}


if __name__ == "__main__":
    size, dark, light = 4, BG, (246, 246, 248)
    wide, tall = (E + 8) * size, EH * size
    films = [{ground: act(MORPHS[0], ground) for ground in (dark, light)} for act in ACTS.values()]
    count = max(len(film[dark]) for film in films) + 12
    font = ImageFont.load_default(16)
    frames = []
    for f in range(count):
        sheet = Image.new("RGB", (4 * wide, 4 * tall), (18, 18, 20))
        pen = ImageDraw.Draw(sheet)
        for n, film in enumerate(films):
            for half, ground in enumerate((dark, light)):
                x, y = n % 4 * wide, (n // 4 + 2 * half) * tall
                im = film[ground][f] if f < len(film[ground]) else film[ground][-1]
                sheet.paste(im.resize((E * size, tall), 0), (x, y))
                pen.rectangle((x + E * size, y, x + wide - 1, y + tall - 1), (18, 18, 20))
                pen.rectangle((x + E * size, y, x + E * size + 3, y + tall - 1), (92, 94, 102))
                pen.line((x, y, x + wide, y), (92, 94, 102))
                pen.text((x + 8, y + 6), str(n + 1), fill=(150, 150, 158), font=font)
        frames.append(sheet)
    out = Path(__file__).parent / "gifs" / "corners.gif"
    frames[0].save(out, save_all=True, append_images=frames[1:], duration=100, loop=0)
    print(count, {name: len(film[dark]) for name, film in zip(ACTS, films)})
