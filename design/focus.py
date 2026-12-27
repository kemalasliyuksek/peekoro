"""Reading a book at the edge while the user focuses. Hardly anything moves: it may be there for an hour and must
not draw the eye."""
import math
from pathlib import Path
from PIL import Image
from agents import ease
from corners import Corner, LOWER, REST
from edge_peek import E, EH, edge
from pastimes import COVER, COVER_D, COVER_L, PAGE
from poses import BG, MORPHS
from stage import SPARK

OUT = 0.8  # how far it leans out: one eye is enough to read
HELD = (44, 42)  # the middle of the upper rim of the book
FISH = ((2, 3), (1, 4), (2, 4), (3, 4), (2, 5), (4, 3), (4, 5))  # small, or the paw hides its tail
RIM = (172, 158, 134)  # sets a turning page off from its pale face
HAND = [".ooo.", "olllo", "olllo", "olllo", ".ooo."]  # comes around the cover from behind


def book(s, x, y, leaf=None):
    """Seen from outside. leaf: how far a page has turned, 0 to 1"""
    if leaf is not None:  # stands up behind the cover as it turns
        a = math.pi * leaf
        u, v = 7 * math.cos(a), 1.4 * math.sin(a)  # no higher, or it covers the eye
        for k in range(29):
            for up in range(1, 2 + round(v * k / 28)):
                s.dot(x - 0.5 + u * k / 28, y - 1 - up, PAGE)
            s.dot(x - 0.5 + u * k / 28, y - 2 - round(v * k / 28), RIM)
        for up in range(1, 2 + round(v)):
            s.dot(x - 0.5 + u, y - 1 - up, RIM)
    for side in (-1, 1):
        for i in range(8):
            u = x - 1 - i if side < 0 else x + i
            if i < 7:
                s.dot(u, y - 1, PAGE if i else RIM)
            if 0 < i < 6:
                s.dot(u, y - 2, PAGE)
            for j in range(9):
                s.dot(u, y + j, COVER_D if j == 8 or i == 0 else COVER_L if j == 0 or i == 7 and side < 0 else COVER)
    for a, b in FISH:
        s.dot(x + a, y + b, SPARK)


def scene(q, bg, e=OUT, leaf=None, up=0, high=0, face=17, gaze=(0, 1), mouth="smile"):
    """e: how far it is out, with its book. high: how much of the upper paw is at the edge."""
    if e > 0:
        im = edge(q, face if e >= OUT else 9 + 5.9 * e / OUT, bg, scene=False, e=e, gaze=gaze, mouth=mouth, paws=False, tail=False)
        s = Corner(q, bg, im.crop((0, 0, E, EH)))
        x, y = round(HELD[0] + 30 * (OUT - e)), HELD[1] - up
        book(s, x, y, leaf)
        for j, row in enumerate(HAND):
            for i, k in enumerate(row):
                if k != ".":
                    s.dot(x - 9 + i, y + 2 + j, q["d"] if k == "o" else q["l"])
    else:
        s = Corner(q, bg)
    s.paws(high, REST, low=LOWER - up)
    return s.im


def begins(q, bg):
    """One paw goes to fetch the book, and Peeko leans out with it. The other keeps its place and holds it."""
    frames = [scene(q, bg, 0, high=w) for w in (3, 3, 2, 1, 0, 0, 0, 0, 0, 0)]
    frames += [scene(q, bg, OUT * ease((i + 1) / 12), gaze=(0, 0)) for i in range(12)]
    return frames + [scene(q, bg, gaze=(0, 0))] * 5


def lines(q, bg):
    """Two lines from left to right, with less than three pictures a second. Nothing but the eye moves, and the
    first picture is also the one it rests in."""
    return [scene(q, bg, gaze=(x, 1)) for x in (-1, 0, 1) * 2 for _ in range(2)]


def turns(q, bg):
    """Reads the line to its end, turns the page and blinks."""
    shape = [None, 0.08, 0.2, 0.35, 0.5, 0.65, 0.8, 0.92, None]
    look = [1, 1, 1, 0, 0, 0, -1, -1, -1]
    frames = [scene(q, bg, gaze=(x, 1)) for x in (0, 0, 0, 0, 1, 1, 1, 1)]
    frames += [scene(q, bg, leaf=t, gaze=(x, 1)) for t, x in zip(shape, look)]
    return frames + [scene(q, bg, gaze=(-1, 1))] * 4 + [scene(q, bg, gaze=(-1, 1), face=19)] * 2 + [scene(q, bg, gaze=(-1, 1))]


def giggles(q, bg):
    """Something in it is funny."""
    hops = [0, 0, 0, 1, 0, 1, 0, 1, 0, 0, 0, 0]
    return [scene(q, bg, gaze=(0, 1), mouth="o" if 2 < i < 9 else "smile", face=19 if 2 < i < 9 else 17, up=h) for i, h in enumerate(hops)]


def ends(q, bg):
    """Looks up and takes the book along."""
    frames = [scene(q, bg, gaze=(0, 0))] * 5
    frames += [scene(q, bg, OUT * (1 - ease((i + 1) / 10)), gaze=(0, 0)) for i in range(10)]
    return frames + [scene(q, bg, 0, high=w) for w in (0, 0, 0, 1, 2, 3, 3, 3)]


SHEETS = {"begin": begins, "lines": lines, "page": turns, "giggle": giggles, "end": ends}
SLOW = 4  # so many times as long as all else each picture of the lines stands: LINE_TIME in crates/core/src/pet.rs


def story(q, bg):
    """What comes in a few minutes, with much shorter rests"""
    part = {name: draw(q, bg) for name, draw in SHEETS.items()}
    part["lines"] = [im for im in part["lines"] for _ in range(SLOW)]
    rest = part["lines"][:1] * 20
    order = ("begin", "lines", rest, "page", rest, "lines", rest, "giggle", rest, "lines", "end")
    return [im for name in order for im in (name if isinstance(name, list) else part[name])]


if __name__ == "__main__":
    size, dark, light = 6, BG, (246, 246, 248)
    wide, tall = (E + 10) * size, EH * size
    films = [story(MORPHS[0], ground) for ground in (dark, light)]
    frames = []
    for pair in zip(*films):
        sheet = Image.new("RGB", (2 * wide, tall), (18, 18, 20))
        for n, im in enumerate(pair):
            sheet.paste(im.resize((E * size, tall), 0), (n * wide, 0))
            sheet.paste((92, 94, 102), (n * wide + E * size, 0, n * wide + E * size + 4, tall))
        frames.append(sheet)
    out = Path(__file__).parent / "gifs" / "focus.gif"
    frames[0].save(out, save_all=True, append_images=frames[1:], duration=100, loop=0)
    print(len(frames))
