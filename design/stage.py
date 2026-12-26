"""What acts with things in them share: telling a story frame by frame, drawing, holding and throwing."""
import math
from PIL import Image
import agents
import wear
from agents import EDGE, between, ease
from poses import CX, GY, H, WAVE

INK = (34, 28, 40)
SPARK = (255, 222, 110)


class Scene(agents.Scene):
    """Peeko on the wide stage. What it plays with takes no clicks. away: how far to the right of its
    place, also beyond the edge"""

    def __init__(self, q, bg, gr, away=0, **pose):
        super().__init__(q, bg, gr, **pose)
        self.q, self.bg, self.gr = q, bg, gr
        down, jump = self.pose["down"], self.pose["jump"]
        self.left = CX - 11 + self.pose["dx"]
        self.head = GY - 21 - jump + down + self.pose["hb"]
        self.body = GY - 9 - jump + down
        for y in range(self.head + 12, self.body):  # a neck, where the head is thrown back
            if y < GY:
                self.im.paste(q["d"], (self.left + 5, y, self.left + 17, y + 1))
        if away:
            here, self.im = self.im, Image.new("RGB", (EDGE, H), bg)
            self.im.paste(gr, (0, GY, EDGE, H))
            self.im.paste(here.crop((0, 0, EDGE, GY)), (away, 0))
            self.left, self.cx, self.hidden = self.left + away, self.cx + away, {(x + away, y) for x, y in self.hidden}
            self.ground = [(a + away, min(EDGE, b + away)) for a, b in self.ground if a + away < EDGE]

    def dot(self, x, y, c, behind=False):
        super().dot(math.floor(x + 0.5), math.floor(y + 0.5), c, behind)  # round() leaves gaps: it goes to even numbers

    def clear(self):
        """Takes Peeko away, to be drawn in another way."""
        self.im.paste(self.bg, (0, 0, EDGE, GY))
        self.im.paste(self.gr, (0, GY, EDGE, H))
        self.ground = []

    def sprite(self, rows, x, y, ink, mirrored=False, behind=False, upside=False):
        """x, y: the middle"""
        left, top = round(x) - len(rows[0]) // 2, round(y) - len(rows) // 2
        for j, row in enumerate(rows[::-1] if upside else rows):
            for i, k in enumerate(row[::-1] if mirrored else row):
                if k != ".":
                    self.dot(left + i, top + j, ink[k], behind)

    def line(self, a, b, colour, wide=1, behind=False):
        n = max(1, round(max(abs(b[0] - a[0]), abs(b[1] - a[1]))))
        for i in range(n + 1):
            self.box(round(between(a[0], b[0], i / n)), round(between(a[1], b[1], i / n)), wide, wide, colour, behind)

    def show_paw(self, x, y):
        """Draws a paw again, in front of what it holds. In the same numbers as the pose."""
        for j, k in enumerate("llcd"):
            self.box(self.left + x, self.body + y + j, 3, 1, self.q[k])

    def wave(self, i):
        """The raised right paw of the pose that greets"""
        spots = [(self.left + 15 + x, self.body - 5 + y, k) for y, row in enumerate(WAVE[i // 2 % 4]) for x, k in enumerate(row) if k != "."]
        for x, y, _ in spots:  # a gap to the gills
            for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                if x + a > self.cx + 10 and 0 <= x + a < EDGE and self.im.getpixel((x + a, y + b)) in (self.q["g"], self.q["g2"]):
                    self.dot(x + a, y + b, self.bg)
        for x, y, k in spots:
            self.dot(x, y, self.q[k])

    def shadow(self, x, w):
        self.ground.append((max(0, round(x - w / 2)), min(EDGE, round(x + w / 2))))

    def stars(self, spots):
        for x, y in spots:
            for a, b in ((0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)):
                self.dot(x + a, y + b, SPARK, True)


class Story:
    """Collects poses and what is drawn with them. A list goes through its values frame by frame,
    a function gets the frame and how much of the part is over."""

    def __init__(self, **always):
        self.always, self.parts = always, []

    def add(self, count, draw=None, **pose):
        def value(v, i):
            t = i / max(1, count - 1)
            return v(i, t) if callable(v) else v[min(i, len(v) - 1)] if isinstance(v, list) else v

        for i in range(count):
            now = {"mouth": "smile", "perk": 0.08, **self.always, **pose}
            self.parts.append(({k: value(v, i) for k, v in now.items()}, draw, i, i / max(1, count - 1)))
        return self

    def play(self, q, bg, gr):
        frames = []
        for pose, draw, i, t in self.parts:
            s = Scene(q, bg, gr, **pose)
            if draw:
                draw(s, i, t)
            frames.append((s.im, s.ground))
        return frames


# Reaching behind its back and coming out with something, as when it takes out its blocks
REACH = [(14, 3), (13, 2), (13, 2), (15, 3)]


def sits_down(story, **pose):
    story.add(1, hb=1, **pose).add(1, hb=1, eyes="shut", jump=1, perk=0.1, **pose).add(1, down=1, eyes="shut", jump=1, perk=0.4, **pose)
    story.add(1, down=3, hb=2, eyes="shut", perk=-0.4, **pose).add(1, down=3, hb=1, perk=0.2, **pose).add(1, down=3, **pose)


def gets_up(story, **pose):
    story.add(1, down=3, **pose).add(1, down=3, hb=2, eyes="shut", perk=-0.2, **pose).add(1, down=1, eyes="shut", jump=1, perk=0.3, **pose)
    story.add(1, jump=1, perk=0.3, **pose).add(1, hb=1, **pose)


def hop(t, height):
    return height * 4 * t * (1 - t)


def path(points, t):
    """Smoothly through points (Catmull-Rom), at an even pace from one to the next."""
    n = len(points) - 1
    k = min(n - 1, int(t * n))
    u = t * n - k
    a, b, c, d = (points[max(0, min(n, i))] for i in (k - 1, k, k + 1, k + 2))
    return tuple(0.5 * (2 * q + (r - p) * u + (2 * p - 5 * q + 4 * r - s) * u * u + (3 * q - p - 3 * r + s) * u**3) for p, q, r, s in zip(a, b, c, d))


def larger(im):
    """Twice the size without steps in the slanted lines (Scale2x)"""
    w, h = im.size
    src, out = im.load(), Image.new("RGB", (w * 2, h * 2))
    to = out.load()
    for y in range(h):
        for x in range(w):
            c, a, d = src[x, y], src[x, max(0, y - 1)], src[x, min(h - 1, y + 1)]
            left, right = src[max(0, x - 1), y], src[min(w - 1, x + 1), y]
            to[2 * x, 2 * y] = a if a == left and a != right and left != d else c
            to[2 * x + 1, 2 * y] = right if a == right and a != left and right != d else c
            to[2 * x, 2 * y + 1] = left if d == left and d != right and left != a else c
            to[2 * x + 1, 2 * y + 1] = right if d == right and d != left and right != a else c
    return out


def turned(s, angle, x, y, middle):
    """Peeko as it is, turned clockwise around its middle, which comes to x, y."""
    pictures = [s.im.crop((0, 0, EDGE, GY))]
    if wear.WORN:  # what it wears turns on its own, or its edge would depend on the colours of Peeko
        with wear.wearing():
            pictures.insert(0, Scene(s.q, s.bg, s.gr, **s.pose).im.crop((0, 0, EDGE, GY)))
        bare, own = pictures[0].load(), pictures[1].load()
        for j in range(GY):
            for i in range(EDGE):
                if own[i, j] == bare[i, j]:
                    own[i, j] = s.bg
    pictures = [larger(larger(picture)).load() for picture in pictures]
    s.clear()
    cos, sin = math.cos(math.radians(angle)), math.sin(math.radians(angle))
    for j in range(GY):
        for i in range(EDGE):
            u, v = i + 0.5 - x, j + 0.5 - y
            a, b = int((middle[0] + u * cos + v * sin) * 4), int((middle[1] - u * sin + v * cos) * 4)
            for big in pictures:
                if 0 <= a < EDGE * 4 and 0 <= b < GY * 4 and big[a, b] != s.bg:
                    s.im.putpixel((i, j), big[a, b])


def ring(s, x, y, r, colour, fill=None, behind=False):
    for j in range(-math.ceil(r), math.ceil(r) + 1):
        for i in range(-math.ceil(r), math.ceil(r) + 1):
            d = math.hypot(i, j)
            if d <= r + 0.3 and (fill or d > r - 0.7):
                s.dot(x + i, y + j, colour if d > r - 0.7 else fill, behind)


__all__ = ["CX", "EDGE", "GY", "INK", "REACH", "SPARK", "Scene", "Story", "between", "ease", "gets_up", "hop", "path", "ring", "sits_down", "turned"]
