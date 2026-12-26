"""What Peeko does to pass the time: bubbles, a paper plane, a butterfly, a sneeze, a ball, a
game, a book, a somersault and a telescope."""
import math
import sys
from pathlib import Path
from PIL import Image
from poses import BG, GR, H, MORPHS, cell
from stage import CX, EDGE, GY, INK, REACH, SPARK, Story, between, ease, gets_up, hop, path, ring, sits_down, turned

GLINT = (244, 250, 255)
# ---------------------------------------------------------------- bubbles
FILM, FILM_D = (150, 206, 242), (110, 168, 222)
WAND = (250, 176, 72)
BIG = 4.4  # the one that lands on the nose
DROPS = [(-4, -2), (4, -2), (-5, 1), (5, 1), (-2, -5), (2, -5), (0, 4)]


def bubble(s, x, y, r):
    x, y = math.floor(x + 0.5), math.floor(y + 0.5)
    if r < 1.2:
        return s.box(x, y, 2 if r > 0.6 else 1, 2 if r > 0.6 else 1, FILM)
    if not type(s).alone:  # a tint, so that it looks round
        for j in range(math.floor(y - r), math.ceil(y + r) + 1):
            for i in range(math.floor(x - r), math.ceil(x + r) + 1):
                inside = 0 <= i < EDGE and 0 <= j < GY and math.hypot(i - x, j - y) < r
                if inside and s.im.getpixel((i, j)) != s.bg:  # nothing to tint where one sees through
                    s.dot(i, j, tuple(round(u * 0.7 + v * 0.3) for u, v in zip(s.im.getpixel((i, j)), FILM)))
    ring(s, x, y, r, FILM)
    s.dot(x + round(r * 0.7), y + round(r * 0.7), FILM_D)
    if r > 1.9:
        s.dot(x - round(r * 0.4), y - round(r * 0.5), GLINT)
        if r > 3:
            s.dot(x - round(r * 0.4) - 1, y - round(r * 0.5) + 1, GLINT)


def wand(s, hand, up=6):
    x, y = s.left + hand[0], s.body + hand[1]
    s.line((x, y), (x - 1, y - up + 3), WAND)
    ring(s, x - 2, y - up, 2, WAND)
    s.show_paw(hand[0] - 1, hand[1])


def bubbles(q, bg, gr):
    at_mouth = (13, 3)
    flying = []  # born in frame, where, size, drift

    def loose(s, now):
        for born, x, y, r, drift in flying:
            age = now - born
            top = y - age * 0.95
            if age > 0 and top > 3:
                bubble(s, x + drift * age + math.sin(age / 3), top, r)
            elif age > 0 and top > 1:  # bursts up there
                for a, b in DROPS[:4]:
                    s.dot(x + drift * age + a * 0.6, top + b * 0.6, FILM)

    story = Story()
    clock = lambda: len(story.parts)  # noqa: E731

    def part(count, draw=None, **pose):
        start = clock()
        story.add(count, lambda s, i, t: (loose(s, start + i), draw and draw(s, i, t)), **pose)

    part(3, look=(0, 0))
    part(4, right=REACH, look=[(1, 0), (1, 0), (1, 0), (0, 1)], lean=[0, 1, 1, 0])
    way = [(18, 3), (19, 2), (16, 2), at_mouth]
    part(4, lambda s, i, t: wand(s, way[i]), right=way, look=(0, 1), perk=0.15)

    def blow(r, x, drift, frames):
        part(2, lambda s, i, t: wand(s, at_mouth), right=at_mouth, mouth="open", hb=0, perk=0.3)
        spot = CX, GY - 9 - 3
        part(frames, lambda s, i, t: (wand(s, at_mouth), bubble(s, spot[0] - 1, spot[1] + 1 - r * t, max(0.7, r * t))),
             right=at_mouth, mouth="breath", hb=1, perk=-0.1, eyes="shut" if r < 3 else "squeezed")
        flying.append((clock() - 1, spot[0] - 1, spot[1] + 1 - r, r, drift))
        part(3, lambda s, i, t: wand(s, at_mouth), right=at_mouth, look=(1 if drift > 0 else -1, -1), perk=0.2)

    blow(2.5, 0, 0.75, 4)
    blow(2.5, 0, -0.75, 4)
    part(3, lambda s, i, t: wand(s, at_mouth), right=at_mouth, eyes="happy", hb=[0, 1, 0])
    # the big one goes up, thinks better of it and comes down on the nose
    part(3, lambda s, i, t: wand(s, at_mouth), right=at_mouth, mouth="open", hb=[0, -1, -1], perk=0.45)
    part(9, lambda s, i, t: (wand(s, at_mouth), bubble(s, CX + 1, GY - 13 - BIG * t, max(0.8, BIG * t))),
         right=at_mouth, mouth="breath", hb=1, eyes="squeezed", perk=-0.2)
    drop = [(CX + 1, 23), (CX + 7, 14), (CX + 3, 6), (CX - 4, 8), (CX - 1, 20)]
    back = [at_mouth, (16, 2), (19, 2), (18, 3), (15, 3), (13, 2), (14, 3)]
    part(20, lambda s, i, t: (wand(s, back[max(0, i - 6)]) if i < 10 else None, bubble(s, *path(drop, t), BIG)),
         right=lambda i, t: back[i - 6] if 6 <= i < 13 else at_mouth if i < 6 else None,
         look=lambda i, t: (1 if t < 0.35 else -1 if 0.5 < t < 0.85 else 0, -1), mouth="smile", perk=0.2)
    part(9, lambda s, i, t: bubble(s, s.cx, s.head + 5 - s.pose["hb"], BIG), mouth="flat", perk=0.35, eyes="wide", hb=0)

    def pop(s, i, t):
        if i == 0:  # the skin tears
            for n in range(24):
                if n % 4:
                    s.dot(s.cx + 5.2 * math.cos(n * math.pi / 12), s.head + 5 + 5.2 * math.sin(n * math.pi / 12), FILM_D)
            return
        for a, b in DROPS:
            s.box(s.cx + a * (1 + 0.55 * i), s.head + 5 + b * (1 + 0.45 * i) + i * i * 0.3, 2 if i < 3 else 1, 2 if i < 3 else 1, FILM_D)

    part(5, pop, eyes="squeezed", mouth="flat", perk=-0.35, hb=1, lean=[0, 1, -1, 0])
    part(2, eyes="shut", mouth="flat", perk=-0.1)
    part(8, eyes="happy", mouth="open", hb=lambda i, t: i % 2, perk=0.25)
    part(3)
    return story.play(q, bg, gr)


# ---------------------------------------------------------------- paper plane
PAPER = {"W": (176, 214, 250), "L": (112, 166, 226), "D": (66, 108, 172)}  # white would be lost on a light screen
PLANE = ["WWD........", ".WWWWD.....", "..WWWWWWWD.", ".LLLLLLLLLW", "...DLLLD...", "....DD....."]
DIVE = ["WL...", "WWL..", ".WLL.", ".WWLD", "..WLD", "..WWL", "...WD", "...W."]
FLAT = [".....WWW...", "LLWWWWWWWWW", ".DDDDDDDDD."]


def plane(q, bg, gr):
    story = Story()
    story.add(3)
    story.add(4, right=REACH, look=[(1, 0), (1, 0), (1, 0), (0, 1)], lean=[0, 1, 1, 0])

    def held(way):
        return lambda s, i, t: (s.sprite(PLANE, s.left + way[min(i, len(way) - 1)][0] + 6, s.body + way[min(i, len(way) - 1)][1] - 1, PAPER), s.show_paw(*way[min(i, len(way) - 1)]))

    out = [(17, 3), (19, 1), (20, -1), (20, -2), (20, -2), (20, -2), (19, -2), (18, -2), (17, -2), (17, -2)]
    story.add(10, held(out), right=out, look=[(0, 1)] * 2 + [(1, 0)] * 8, mouth=["smile"] * 3 + ["flat"] * 7, lean=[0] * 6 + [0, 1, 1, 1], perk=0.15)
    away = [(41, 29), (48, 22), (62, 14)]
    story.add(7, lambda s, i, t: s.sprite(PLANE, *path(away, (i + 1) / 7), PAPER), right=[(21, -2), (22, 0), (20, 1), None], lean=[-1, -2, -1, 0], look=(1, -1), mouth="open", perk=0.4)
    story.add(8, look=(1, -1), hb=lambda i, t: i // 4 % 2, perk=0.2)
    story.add(3, eyes=["shut", "open", "open"], mouth="flat")
    # it has given up on it
    story.add(9, look=[(0, 0)] * 2 + [(-1, 0)] * 7, lean=[0, 0, 1, 1, 1, 1, 1, 1, 1], mouth="flat", hb=lambda i, t: i // 4 % 2, perk=0)
    back = [(62, 12), (50, 17), (39, 24)]
    story.add(5, lambda s, i, t: s.sprite(PLANE, *path(back, t), PAPER, mirrored=True), look=(-1, 0), lean=1, mouth="flat", perk=0)
    fall = [(41, 24), (44, 21), (46, 26), (46, 33), (45, 39)]

    def drops(s, i, t):
        x, y = path(fall, min(1, i / 6))
        if i > 5:
            s.shadow(45, 11)
        s.sprite(DIVE if i < 5 else PLANE if i == 5 else FLAT, x, min(y, GY - 4 if i == 5 else GY - 2), PAPER, mirrored=True)
        if i < 4:
            s.stars([(s.cx + 13 + i, s.head - 2 - i), (s.cx + 8, s.head - 5 - i)])

    story.add(7, drops, eyes="squeezed", mouth="wavy", lean=[3, 2, 2, 1, 1, 0, 0], perk=[0.7, 0.5, -0.4, -0.3, -0.2, -0.1, 0], hb=[0, 1, 1, 1, 0, 0, 0])

    def lies(s, i, t):
        s.shadow(45, 11)
        s.sprite(FLAT, 45, GY - 2, PAPER, mirrored=True)

    story.add(7, lies, look=(1, 1), mouth=["flat"] * 3 + ["breath"] * 4, perk=0.1, eyes=["open"] * 3 + ["wide", "wide", "open", "open"])
    story.add(9, lies, eyes="happy", mouth="open", hb=lambda i, t: i % 2, perk=0.25)

    def drawn(s, i, t):
        x = (45, 45, 41, 37)[i]
        s.shadow(x, 9)
        s.sprite(FLAT, x, GY - 2, PAPER, mirrored=True)
        s.show_paw((21, 23, 21, 18)[i], 3)

    story.add(4, drawn, right=[(19, 3), (22, 3), (21, 3), (18, 3)], dx=[0, 2, 1, 0], look=(1, 1), lean=[0, -1, -1, 0], perk=0.1)
    lifted = [(20, 1), (20, -1), (20, -1), (19, 1), (17, 2)]
    story.add(5, held(lifted), right=lifted, look=[(1, 0)] * 3 + [(0, 0)] * 2, eyes=["open", "happy", "happy", "open", "open"], perk=0.15)
    story.add(1, lambda s, i, t: s.sprite(PLANE, s.left + 21, s.body + 2, PAPER, behind=True), right=(15, 3), look=(1, 0), lean=1)
    story.add(3, right=REACH[1:], look=(1, 0), lean=[1, 1, 0])
    story.add(4, eyes=["shut", "open", "open", "open"])
    return story.play(q, bg, gr)


# ---------------------------------------------------------------- butterfly
WING = {"a": (255, 170, 60), "b": (255, 214, 110), "k": (92, 58, 70), "w": (255, 244, 214)}
OPEN = ["...k.k...", "aaa.k.aaa", "abbakabba", ".abakaba.", "..aakaa..", ".ab.k.ba.", ".aa...aa."]
HALF = [".k.k.", "aa.aa", "abkba", "abkba", ".aka.", "abkba", "a...a"]
SHUT = ["..k.k", ".aak.", "abbk.", "abak.", ".aak.", ".bak.", ".aa.."]
SIDEWAYS = {0: OPEN, 1: HALF, 2: SHUT, 3: HALF}


def greets(story, draw=None, **pose):
    """Raises its right paw and waves."""
    up = [(18, 0), (20, -1)]
    pose = {"perk": 0.3, "hb": 0, **pose}
    story.add(2, draw, right=up, **pose)
    story.add(12, lambda s, i, t: (draw and draw(s, i, t), s.wave(i)), right=(18, 0), **pose)
    story.add(2, draw, right=up[::-1], **pose)


def butterfly(q, bg, gr):
    story = Story()
    flutter = lambda i: SIDEWAYS[i % 4]  # noqa: E731
    coming = [(60, 14), (47, 18), (40, 8), (26, 5), (12, 9), (8, 18), (14, 10), (26, 4), (33, 10), (26, 22)]

    def gaze(x, y):
        return (-1 if x < 20 else 1 if x > 32 else 0, -1 if y < 18 else 0)

    story.add(3)
    story.add(44, lambda s, i, t: s.sprite(flutter(i), *(p + d for p, d in zip(path(coming, t), (0, math.sin(i * 1.6) * 0.8))), WING),
              look=lambda i, t: gaze(*path(coming, t)), lean=lambda i, t: -gaze(*path(coming, t))[0] if i % 44 > 5 else 0,
              mouth=lambda i, t: "breath" if 6 < i < 14 else "smile", hb=lambda i, t: i // 5 % 2, perk=lambda i, t: 0.1 + 0.25 * t)

    def sits(slow):
        return lambda s, i, t: s.sprite((OPEN, OPEN, OPEN, HALF)[i // slow % 4], s.cx, s.head + 5, WING)

    story.add(4, sits(1), eyes="wide", mouth="flat", perk=0.6, hb=[1, 0, 0, 0])
    story.add(16, sits(2), eyes="wide", mouth="flat", perk=0.45, hb=0)
    # holds its breath, and it tickles
    story.add(12, sits(2), eyes="squeezed", mouth="wavy", perk=lambda i, t: 0.4 - 0.5 * t, lean=lambda i, t: (0, 1, 0, -1)[i % 4] if i > 3 else 0, hb=1)
    going = [(26, 22), (20, 12), (31, 5), (43, 10), (62, 4)]
    story.add(16, lambda s, i, t: s.sprite(flutter(i), *path(going, t), WING), look=lambda i, t: gaze(*path(going, t)), mouth=["open"] * 8 + ["smile"] * 8, perk=0.3)
    greets(story, look=(1, -1), mouth="open")
    story.add(4, eyes=["shut", "open", "open", "open"])
    return story.play(q, bg, gr)


# ---------------------------------------------------------------- sneeze
MIST = [(210, 232, 250), (160, 204, 240)]


def sneeze(q, bg, gr):
    story = Story()
    story.add(3)
    story.add(4, look=(0, 1), mouth="flat", perk=0)
    story.add(4, mouth="wavy", lean=[1, -1, 1, -1], perk=-0.1, look=(0, 1))
    for high, back in ((0.25, 0), (0.75, -2)):  # ah... ah...
        story.add(6, eyes=["open", "shut"], mouth=["flat", "breath", "breath", "open", "open", "open"], hb=[1, 0, 0, back // 2, back, back], perk=lambda i, t, high=high: high * t)
        story.add(4, eyes=["shut", "open", "open", "open"], mouth="breath", perk=high / 3, hb=0)
    story.add(8, eyes=["open"] * 3 + ["shut"] + ["open"] * 4, mouth="flat", look=[(0, 0)] * 4 + [(1, 0)] * 4, lean=[0] * 4 + [-1] * 4, perk=0)
    story.add(5, eyes="happy", hb=[0, 1, 0, 1, 0])
    # and then it does come
    story.add(3, eyes="wide", mouth="breath", perk=[0.5, 0.7, 0.8], hb=[0, -1, -1])
    story.add(2, eyes="squeezed", mouth="open", perk=0.9, hb=-2)

    def spray(s, i, t):
        x, y = s.cx, s.head + 8
        for n in range(5):  # one cloud, then puffs that fly apart
            a = math.pi * (0.04 + 0.23 * n)
            d, r = (2, 7, 13, 19, 23, 0)[i], (1.6, 2.3, 2, 1.5, 0.6, 0)[i]
            if r > 1:
                ring(s, x + d * math.cos(a) * 1.1, min(GY - 1 - r, y + d * math.sin(a) * 0.5 + i), r, MIST[1], MIST[0])
            elif r:
                s.box(x + d * math.cos(a) * 1.1, GY - 2, 2, 1, MIST[1])
        if 1 <= i < 5:
            for n in range(8):
                a = math.pi * (n + 0.5) / 8
                d = 5 + 4.2 * i
                s.box(x + d * math.cos(a) * 1.2, min(GY - 2, y + d * math.sin(a) * 0.35 + i), 2 if i < 3 else 1, 1, MIST[n % 2])

    story.add(6, spray, down=[0, 1, 3, 3, 3, 3], jump=[2, 5, 4, 0, 1, 0], hb=[2, 1, 0, 2, 0, 1], eyes="squeezed", mouth="open", perk=[-0.8, -0.6, 0.5, -0.6, 0.2, -0.2],
              left=[(-2, 2), (-3, 0), (-2, 0), (0, 3), None], right=[(21, 2), (22, 0), (21, 0), (19, 3), None], feet=[(0, 0), (0, 0), (2, 2), (0, 0)])
    story.add(9, down=3, eyes="wide", mouth="breath", perk=0.3, hb=0, feet=lambda i, t: (i // 2 % 2, i // 2 % 2) if i > 4 else (0, 0))
    story.add(6, down=3, eyes=["shut", "open", "shut", "open", "open", "open"], mouth="flat", perk=0.05, look=(0, 1))
    story.add(9, down=3, eyes="happy", mouth="open", hb=lambda i, t: i % 2, perk=0.25, feet=lambda i, t: ((i // 2) % 2, (i // 2 + 1) % 2))
    gets_up(story)
    story.add(2)
    return story.play(q, bg, gr)


# ---------------------------------------------------------------- ball
STRIPES = [(236, 88, 96), (250, 249, 244), (72, 152, 214), (250, 204, 96)]
RIM = (70, 74, 110)


def ball(s, x, y, turn, flat=0):
    r = 4.4
    for j in range(-5, 6):
        for i in range(-5, 6):
            d = math.hypot(i / (1 + 0.12 * flat), j / (1 - 0.16 * flat))
            if d > r + 0.2:
                continue
            a = (math.atan2(j, i) - turn) % (2 * math.pi)
            c = STRIPES[int(a / (math.pi / 2)) % 4]
            if d < 1.2:
                c = STRIPES[1]
            elif d > r - 0.75:
                c = tuple(round(u * 0.72 + v * 0.28) for u, v in zip(c, RIM))
            s.dot(x + i, y + j, GLINT if (i, j) in ((-2, -2), (-1, -3)) else c)
    s.shadow(x, max(3, 9 - (GY - y) / 6)) if y > 26 and not 13 < x < 39 else None


def ball_game(q, bg, gr):
    story = Story()
    top = GY - 21 - 5  # the ball on the head
    floor = GY - 5
    story.add(3)
    # bounces in from the edge
    into = [(60, floor - 12), (53, floor), (47, floor - 13), (41, floor - 24), (34, 9), (CX, top)]
    story.add(4, lambda s, i, t: ball(s, between(60, 50, t), floor - 14 + 14 * t * t, -i * 0.5), look=(1, 0), perk=0.15)
    story.add(9, lambda s, i, t: ball(s, between(49, CX, (i + 1) / 9), between(floor, top, (i + 1) / 9) - hop((i + 1) / 9, 19), -2 - i * 0.5),
              look=lambda i, t: (1 if i < 6 else 0, -1 if i > 1 else 0), mouth="breath", perk=0.3)
    turn = [-6.5]

    def header(height, x0, x1, frames, face):
        start = turn[0]
        story.add(2, lambda s, i, t: ball(s, x0, top + s.pose["hb"], start, 1 - i), hb=[2, 1], eyes="shut" if face != "proud" else "happy", perk=-0.3, dx=round(x0 - CX), mouth="flat")
        story.add(frames, lambda s, i, t: ball(s, between(x0, x1, (i + 1) / (frames + 1)), top - hop((i + 1) / (frames + 1), height), start - (i + 1) * 0.35),
                  hb=[-1, 0, 0, 1], jump=[2, 1, 0], dx=lambda i, t: round(between(x0, x1, ease(t)) - CX),
                  look=(0, -1), eyes="happy" if face == "proud" else "open", mouth="open" if face != "calm" else "smile", perk=[0.5, 0.4, 0.2])
        turn[0] = start - (frames + 1) * 0.35

    header(9, CX, CX - 3, 6, "calm")
    header(10, CX - 3, CX + 2, 7, "calm")
    header(9, CX + 2, CX, 6, "calm")
    header(10, CX, CX, 7, "proud")
    header(10, CX, CX, 7, "proud")
    last = turn[0]
    # shuts its eyes, sure of itself, and steps out of the way
    story.add(3, lambda s, i, t: ball(s, CX + i * 0.6, top - hop((i + 1) / 9, 11), last - i * 0.35), eyes="happy", mouth="smile", jump=[2, 1, 0], perk=0.3, dx=[0, -1, -3])
    off = [(CX + 2, 6), (35, 5), (42, 9), (46, 17)]  # past the gills
    story.add(5, lambda s, i, t: ball(s, *path(off, t), last - 1 - i * 0.35), eyes="happy", dx=-5, hb=[0, 0, 2, 0, 0], jump=[0, 0, 0, 3, 1], mouth=["smile", "smile", "flat", "open", "open"], perk=0.25)  # nods at nothing
    story.add(4, lambda s, i, t: ball(s, between(46, 47, t), between(22, floor, t * t), last - 3, i == 3), dx=-5, eyes=["happy", "wide", "wide", "wide"], mouth=["smile", "breath", "breath", "breath"], perk=[0.2, 0.6, 0.6, 0.5], look=(1, 0))
    story.add(9, lambda s, i, t: ball(s, between(47, 62, (i + 1) / 9), floor - (hop(((i + 1) / 6) % 1, 9 if i < 5 else 4)), last - 3 + i * 0.45), dx=[-5, -5, -4, -3, -2, -1, 0, 0, 0],
              look=(1, 0), mouth="breath", perk=0.2, right=[(19, 1), (21, 0), (22, 0), (22, 0), (22, 0), (21, 0), (20, 1), (19, 2), None])
    story.add(7, look=(1, 0), mouth="flat", perk=-0.15, hb=[0, 0, 1, 1, 1, 1, 0])
    story.add(4, eyes=["shut", "open", "open", "open"], mouth=["flat", "smile"])
    return story.play(q, bg, gr)


# ---------------------------------------------------------------- game
CASE, CASE_L, CASE_D = (92, 98, 126), (138, 144, 174), (62, 66, 90)
PAD, PAD_L, PAD_D = (92, 184, 178), (150, 220, 212), (58, 134, 136)
SKY, SEA, SAND, WALL = (40, 46, 96), (56, 68, 132), (238, 196, 110), (126, 214, 132)
LOST, WON = (232, 88, 96), (255, 222, 110)
SCREEN = 17, 12


def television(s, x, picture):
    """x: its left edge. picture draws with put(x, y, colour) on the screen."""
    wide, high = SCREEN
    top = GY - high - 6
    s.box(x, top, wide + 2, high + 2, CASE)
    s.box(x, top, wide + 2, 1, CASE_L)
    s.box(x, top + high + 2, wide + 2, 1, CASE_D)
    for a in (3, wide - 3):
        s.box(x + a, top + high + 3, 2, 3, CASE_D)
    for i in range(4):  # the aerial
        s.dot(x + 8 - i, top - 1 - i, CASE_L)
        s.dot(x + 10 + i, top - 1 - i, CASE_L)
    s.box(x + 1, top + 1, wide, high, SKY if picture else INK)

    def put(a, b, c):
        a, b = math.floor(a + 0.5), math.floor(b + 0.5)
        if 0 <= a < wide and 0 <= b < high:
            s.dot(x + 1 + a, top + 1 + b, c)

    if picture:
        picture(put)
    s.shadow(x + wide / 2 + 1, wide)


def level(at, height, walls, goal=None):
    """A fish swims over the walls. at: how far it has come"""
    def picture(put):
        for a in range(SCREEN[0]):
            put(a, 11, SAND)
            put(a, 10, SAND if (a + at) % 5 else SEA)
            if (a + at // 2) % 9 == 0:
                put(a, 2 + (a + at // 2) // 9 % 3, SEA)
        for wall, tall in walls:
            for b in range(tall):
                for a in (0, 1):
                    put(wall - at + a, 9 - b, WALL)
        if goal is not None:
            for b in range(8):
                put(goal - at, 9 - b, GLINT)
            for a, b in ((1, 7), (2, 7), (3, 7), (1, 6), (2, 6), (1, 5)):
                put(goal - at + a, 9 - b, LOST)
        for a, b in ((0, -1), (0, 1), (1, 0), (2, -1), (2, 0), (2, 1), (3, 0), (3, 1), (4, 0)):
            put(1 + a, 8 - height + b, WON)
        put(4, 7 - height, INK)

    return picture


def message(colour, rows, shown=True):
    def picture(put):
        for b, row in enumerate(rows if shown else ()):
            for a, k in enumerate(row):
                if k == "#":
                    put((SCREEN[0] - len(row)) // 2 + a, (SCREEN[1] - len(rows)) // 2 + b, colour)

    return picture


CROSS = ["##...##", ".##.##.", "..###..", "..###..", ".##.##.", "##...##"]
CUP = ["#.#####.#", "#.#####.#", ".#######.", "..#####..", "....#....", "....#....", "..#####.."]
HANDS = {"left": (3, 3), "right": (16, 3)}


def pad(s, x, y, light=LOST, behind=False):
    for a, b, w, h, c in ((0, 0, 12, 3, PAD), (1, 0, 10, 1, PAD_L), (0, 3, 3, 1, PAD_D), (9, 3, 3, 1, PAD_D), (3, 1, 1, 1, INK), (8, 1, 1, 1, light)):
        s.box(x + a, y + b, w, h, c, behind)


def struck(at, height, walls, age):
    """The fish bounces off a wall."""
    def picture(put):
        level(at - (1, 2, 2)[age], height, walls)(put)
        for a, b in ((0, -2), (1, -1), (2, 0), (1, 1), (0, 2), (-1, 0)):
            put(6 + a * (1 + age * 0.5), 8 - height + b * (1 + age * 0.5), GLINT)

    return picture


def gaming(q, bg, gr):
    story = Story()
    stand, aside = 35, -8
    sit = {"down": 3, "dx": aside}

    def plays(picture, up=0):
        """Holds the controller; up: how far it is torn up in the heat of it"""
        def draw(s, i, t):
            lift = up(i, t) if callable(up) else up
            television(s, stand, picture(i, t))
            pad(s, s.left + 5, s.body + 3 - lift, LOST if i % 3 else WON)
            s.show_paw(3, 3 - lift - i % 2)
            s.show_paw(16, 3 - lift - (i + 1) % 2)

        return draw

    story.add(2)
    story.add(10, lambda s, i, t: television(s, between(68, stand, ease(t)), None), dx=lambda i, t: round(aside * ease(t)), look=(1, 0), perk=0.2, hb=lambda i, t: i // 3 % 2)
    sits_down(story, dx=aside)
    tv = lambda s, i, t: television(s, stand, None)  # noqa: E731
    for n in range(len(story.parts) - 6, len(story.parts)):  # it stands there meanwhile
        pose, _, i, t = story.parts[n]
        story.parts[n] = (pose, tv, i, t)
    story.add(4, tv, right=REACH, look=[(1, 0), (1, 0), (1, 0), (0, 1)], lean=[0, 1, 1, 0], **sit)

    def fetches(way):  # from behind its back, and back there
        def draw(s, i, t):
            tv(s, i, t)
            pad(s, s.left + way[i], s.body + 3, INK, behind=way[i] > 11)
            s.show_paw(min(18, way[i] + 9), 3)

        story.add(3, draw, right=[(min(18, x + 9), 3) for x in way], look=(0, 1), **sit)

    fetches((14, 11, 8))
    story.add(3, plays(lambda i, t: message(GLINT, ["#" * (3 + 6 * i)])), look=(1, 0), perk=0.2, **sit, **HANDS)

    def run(walls, frames, start=0, crash=False, goal=None, wild=1):
        """Peeko goes along with every jump."""
        near = lambda at: min((abs(wall - at - 3) for wall, _ in walls), default=99)  # noqa: E731
        high = lambda at: 0 if near(at) > 6 else 5.6 * (1 - (near(at) / 7) ** 2)  # noqa: E731
        up = lambda i: 0 if crash and i > frames - 6 else high(start + i)  # noqa: E731
        story.add(frames, plays(lambda i, t: level(start + i, up(i), walls, goal), up=lambda i, t: round(up(i) / 5.6 * 2 * wild)),
                  look=(1, 0), mouth=lambda i, t: "open" if up(i) > 3 else "flat", lean=lambda i, t: -round(up(i) / 5.6 * 2) if up(i) else (i // 6 % 2),
                  hb=lambda i, t: 0 if up(i) > 2 else i // 3 % 2, perk=lambda i, t: 0.1 + 0.08 * up(i), eyes="open", **sit, left=lambda i, t: (3, 3 - round(up(i) / 5.6 * 2 * wild)), right=lambda i, t: (16, 3 - round(up(i) / 5.6 * 2 * wild)))

    run([(12, 3), (28, 4)], 23, crash=True)
    story.add(3, plays(lambda i, t: struck(22, 0, [(28, 4)], i)), look=(1, 0), eyes="wide", mouth="breath", perk=[0.3, 0.6, 0.7], lean=[1, 2, 2], jump=[1, 1, 0], **sit, **HANDS)
    lost = lambda i, t: message(LOST, CROSS, i % 4 < 3)  # noqa: E731
    story.add(4, plays(lost), look=(1, 0), eyes="wide", mouth="breath", perk=0.6, **sit, **HANDS)
    story.add(8, plays(lost), look=(0, 1), eyes=["squeezed"] * 5 + ["shut", "open", "open"], mouth=["wavy"] * 5 + ["flat"] * 3, lean=[1, -1, 1, -1, 0], perk=[-0.4] * 5 + [-0.1], hb=1, **sit, **HANDS)
    story.add(4, plays(lambda i, t: message(GLINT, ["#" * (3 + 4 * i)])), look=(1, 0), mouth="flat", perk=0.1, **sit, **HANDS)
    run([(12, 4), (26, 5)], 35, goal=43, wild=1.5)
    leap = (1.5, 3.5, 5, 5.5, 5, 4.5, 4.5)  # to the flag
    story.add(7, plays(lambda i, t: level(35 + min(i, 4), leap[i], [], 43), up=lambda i, t: min(3, i)), look=(1, 0), mouth="open", eyes=["open"] * 4 + ["wide"] * 3, perk=0.5, lean=-1, **sit,
              left=lambda i, t: (3, 3 - min(3, i)), right=lambda i, t: (16, 3 - min(3, i)))
    won = lambda i, t: message(WON, CUP, i % 6 < 5)  # noqa: E731
    story.add(14, lambda s, i, t: (plays(won, up=lambda i, t: (1, 2, 3, 2)[i % 4])(s, i, t), s.stars([(s.cx - 14, 14 - i // 3), (s.cx + 2, 5 - i // 5)]) if 2 < i < 13 else None), eyes="happy", mouth="open", perk=0.4, hb=0, jump=lambda i, t: (0, 1, 2, 1)[i % 4],
              feet=lambda i, t: ((i // 2) % 2, (i // 2 + 1) % 2), left=lambda i, t: (3, (2, 1, 0, 1)[i % 4]), right=lambda i, t: (16, (2, 1, 0, 1)[i % 4]), **sit)
    story.add(3, plays(lambda i, t: None, up=lambda i, t: (1, 0, 0)[i]), look=(0, 1), eyes=["happy", "open", "open"], **sit, **HANDS)
    fetches((8, 11, 14))
    story.add(4, tv, right=REACH[::-1], look=(1, 0), lean=[0, 1, 1, 0], **sit)
    gets_up(story, dx=aside)
    for n in range(len(story.parts) - 5, len(story.parts)):
        pose, _, i, t = story.parts[n]
        story.parts[n] = (pose, tv, i, t)
    story.add(12, lambda s, i, t: television(s, between(stand, 70, ease(t)), None), dx=lambda i, t: round(aside * (1 - ease(t))), look=(1, 0), right=[(18, 1), (20, 0), (22, 0), (22, 0), (22, 0), (21, 0), (19, 2), None], perk=0.15)
    story.add(3)
    return story.play(q, bg, gr)


# ---------------------------------------------------------------- book
COVER, COVER_L, COVER_D = (72, 124, 190), (116, 166, 224), (46, 84, 140)
PAGE, PAGE_D = (250, 247, 236), (206, 200, 186)


def book(s, y=0, x=0, open_=1.0, leaf=None):
    """Seen from outside, as Peeko reads it. leaf: how far a page has turned, 0 to 1"""
    half = 2 + round(7 * open_)
    mid, top = s.cx + x, s.body - 1 + y
    for side in (-1, 1):
        for i in range(half):
            rise = 1 if 0 < i < half - 1 else 0
            u = mid - 1 - i if side < 0 else mid + i
            s.box(u, top - rise, 1, 1, PAGE)
            for j in range(9):
                c = COVER_D if j == 8 or i == 0 else COVER_L if j == 0 or i == half - 1 and side < 0 else COVER
                s.dot(u, top + j + (0 if i else 0), c)
    if open_ > 0.7:  # a fish on the front of it
        for a, b in ((3, 3), (4, 3), (2, 4), (3, 4), (4, 4), (5, 4), (3, 5), (4, 5), (6, 3), (6, 5)):
            s.dot(mid + a, top + b, SPARK)
    if leaf is not None:  # a sheet, standing up as it turns
        a = math.pi * leaf
        u, v = 7 * math.cos(a), 3.4 * math.sin(a)
        for k in range(29):
            x, rise = mid + u * k / 28, v * k / 28
            s.box(x, top - 1 - round(rise), 1, 1 + round(rise), PAGE)
            s.dot(x, top - 1 - round(rise), PAGE_D)
        s.box(mid + u, top - 1 - round(v), 1, 1 + round(v), PAGE_D)


HOLDS = {"left": (1, 3), "right": (18, 3)}


def reading(q, bg, gr):
    story = Story()

    def read(s, i=0, t=0, **how):
        book(s, **how)
        s.show_paw(0, 3 + how.get("y", 0))
        s.show_paw(19, 3 + how.get("y", 0))

    story.add(2)
    sits_down(story)
    sit = {"down": 3}
    story.add(4, right=REACH, look=[(1, 0), (1, 0), (1, 0), (0, 1)], lean=[0, 1, 1, 0], **sit)
    story.add(3, lambda s, i, t: (book(s, 0, (8, 5, 2)[i], 0), s.show_paw((18, 15, 13)[i], 3)), right=[(18, 3), (15, 3), (13, 3)], look=(0, 1), **sit)
    story.add(3, lambda s, i, t: read(s, open_=(0.3, 0.7, 1)[i]), look=(0, 1), perk=0.2, **sit, **HOLDS)

    def lines(n, mouth="smile", eyes="open"):
        for _ in range(n):
            story.add(6, read, look=[(-1, 1), (-1, 1), (0, 1), (0, 1), (1, 1), (1, 1)], mouth=mouth, eyes=eyes, perk=0.05, **sit, **HOLDS)

    def turns():
        story.add(6, lambda s, i, t: read(s, leaf=t), look=[(1, 1), (1, 1), (0, 1), (0, 1), (-1, 1), (-1, 1)], perk=0.15, **sit, **HOLDS)

    lines(2, "flat")
    turns()
    lines(1)
    story.add(3, read, look=(1, 1), mouth="breath", perk=0.3, **sit, **HOLDS)
    story.add(12, read, eyes="happy", mouth="open", hb=lambda i, t: i % 2, perk=0.3, feet=lambda i, t: ((i // 2) % 2, (i // 2 + 1) % 2), **sit, **HOLDS)
    turns()
    lines(1, "flat")
    story.add(3, read, eyes="wide", mouth="breath", perk=0.7, **sit, **HOLDS)
    # now it gets exciting: behind the book, and one look over it
    story.add(3, lambda s, i, t: read(s, y=(-3, -7, -9)[i]), eyes="wide", perk=[0.5, 0.2, -0.2], **sit, left=[(1, 0), (1, -4), (1, -6)], right=[(18, 0), (18, -4), (18, -6)])
    story.add(7, lambda s, i, t: read(s, y=-9), eyes="squeezed", perk=-0.5, lean=lambda i, t: i % 2, **sit, left=(1, -6), right=(18, -6))
    story.add(1, lambda s, i, t: read(s, y=-6), eyes="open", look=(0, 1), perk=-0.2, **sit, left=(1, -3), right=(18, -3))
    story.add(6, lambda s, i, t: read(s, y=-3), eyes="open", look=(0, 1), perk=0, **sit, left=(1, 0), right=(18, 0))
    story.add(5, read, eyes=["shut", "open", "open", "happy", "happy"], look=(0, 1), perk=0.2, **sit, **HOLDS)
    story.add(3, lambda s, i, t: read(s, open_=(0.7, 0.3, 0)[i]), look=(0, 1), **sit, **HOLDS)
    story.add(3, lambda s, i, t: (book(s, 0, (2, 5, 8)[i], 0), s.show_paw((13, 15, 18)[i], 3)), right=[(13, 3), (15, 3), (18, 3)], look=(1, 1), **sit)
    story.add(4, right=REACH[::-1], look=(1, 0), lean=[0, 1, 1, 0], **sit)
    gets_up(story)
    story.add(2)
    return story.play(q, bg, gr)


# ---------------------------------------------------------------- somersault
def somersault(q, bg, gr):
    story = Story()
    low, middle = GY - 13, (CX, GY - 13)

    def leap(frames, turns, high):
        def flies(s, i, t):
            u = (i + 1) / (frames + 1)
            y = low - hop(u, high)
            turned(s, 360 * turns * (0.35 * u + 0.65 * ease(u)), CX, y, middle)
            s.shadow(CX, 22 - (low - y) / 1.5)

        story.add(frames, flies, eyes="wide", mouth="breath" if turns > 1 else "open", perk=-0.5, left=(4, 3), right=(15, 3))

    def crouch(**more):
        story.add(3, hb=[1, 2, 3], perk=[0, -0.3, -0.6], left=[(1, 4), (0, 3), (-1, 2)], right=[(18, 4), (19, 3), (20, 2)], **more)

    up = {"left": [(-2, -1), (-3, -3), (-3, -3), (-2, -1)], "right": [(21, -1), (22, -3), (22, -3), (21, -1)]}
    story.add(3)
    story.add(4, look=(0, 1), mouth="flat")
    crouch(eyes="open", look=(0, -1), mouth="flat")
    leap(11, 1, 9)
    story.add(2, hb=[3, 1], eyes="wide", mouth="breath", perk=[-0.6, 0.3])
    story.add(8, eyes="happy", mouth="open", hb=lambda i, t: i % 2, perk=0.35, left=lambda i, t: up["left"][i % 4], right=lambda i, t: up["right"][i % 4])
    crouch(eyes="squeezed", mouth="flat")  # once more, and too much of it
    leap(16, 2, 9)
    story.add(3, hb=[3, 1, 0], eyes=["squeezed", "wide", "wide"], mouth="breath", perk=[-0.7, 0.2, 0.4], left=[(0, 2), (-3, 0), (-3, -1)], right=[(19, 2), (22, 0), (22, -1)])
    frames = story.play(q, bg, gr)
    for f in range(0, 28):  # the world goes on turning
        im = Image.new("RGB", (EDGE, H), bg)
        im.paste(gr, (0, GY, EDGE, H))
        im.paste(cell(q, 21, f, bg, gr), (0, 0))
        frames.append((im, [(15, 38)]))
    after = Story()
    after.add(4, eyes=["open", "shut", "open", "open"], mouth="flat").add(5, eyes="happy", hb=[0, 1, 0, 1, 0]).add(2)
    return frames + after.play(q, bg, gr)


# ---------------------------------------------------------------- telescope
BRASS, BRASS_L, BRASS_D = (226, 170, 74), (255, 214, 128), (164, 112, 44)
TUBE, TUBE_L, TUBE_D = (84, 98, 150), (128, 144, 196), (56, 66, 110)
LEG, LEG_D = (150, 110, 84), (110, 78, 60)
NIGHT, NIGHT_L = (30, 32, 74), (54, 58, 116)
FAR = (246, 240, 214)


def telescope(s, x, sway=0):
    """x: where it stands. The eyepiece is on the left, it points up to the right."""
    pivot = (x, 21)
    for dx in (-6, 6, 0):
        s.line((x, 22), (x + dx, GY - 2), LEG if dx else LEG_D)
    s.shadow(x, 15)
    a, b = (x - 11, 28 + sway), (x + 11, 13 - sway)
    n = 24
    for i in range(n + 1):
        u = i / n
        px, py = between(a[0], b[0], u), between(a[1], b[1], u)
        wide = 2 if u < 0.22 else 4 if u < 0.6 else 5
        for k in range(wide + 1):
            d = k - wide / 2
            c = (BRASS_L, BRASS, BRASS_D) if u < 0.1 or 0.55 < u < 0.64 or u > 0.93 else (TUBE_L, TUBE, TUBE_D)
            s.box(px + d * 0.56, py + d * 0.83, 1, 1, c[0] if k == 0 else c[2] if k == wide else c[1])
            s.box(px + d * 0.56 + 1, py + d * 0.83, 1, 1, c[0] if k == 0 else c[2] if k == wide else c[1])
    s.box(pivot[0] - 1, pivot[1] - 1, 3, 3, BRASS)


MOON = [(-2, -1), (1, 1), (2, -2), (-1, 3)]


def view(s, size, what, i, aside=0):
    """What it sees, in a round picture above it. aside: how far it has moved out of the middle"""
    x, y = 10, 10
    r = 9.4 * size
    if r < 1:
        return
    for j in range(-10, 11):
        for u in range(-10, 11):
            d = math.hypot(u, j)
            if d <= r:
                s.dot(x + u, y + j, BRASS if d > r - 1.1 else NIGHT)

    def put(a, b, c):
        if math.hypot(a + aside, b) < r - 1.3:
            s.dot(x + a + aside, y + b, c)

    for n, (a, b) in enumerate(((-5, -4), (5, -5), (6, 3), (-3, 6), (-7, 1), (1, -7))):
        put((a + aside + 9) % 18 - 9 - aside, b, FAR if (i // 3 + n) % 4 else NIGHT_L)
    if what == "moon":
        for b in range(-5, 6):
            for a in range(-5, 6):
                if math.hypot(a, b) <= 4.6:
                    put(a, b, (214, 206, 190) if (a, b) in MOON or (a - 1, b) in MOON else (250, 244, 224) if math.hypot(a + 1.5, b + 1) < 4.4 else (206, 196, 184))
    elif what == "planet":
        for b in range(-4, 5):
            for a in range(-4, 5):
                if math.hypot(a, b) <= 3.4:
                    put(a, b, (238, 160, 98) if b % 3 else (252, 200, 140))
        for n in range(48):  # the ring passes behind it and in front of it
            t = math.pi * n / 24
            a, b = 6.8 * math.cos(t), 1.9 * math.sin(t)
            a, b = a * 0.94 + b * 0.34, b * 0.94 - a * 0.34
            if math.sin(t) > 0 or math.hypot(a, b) > 3.9:
                put(round(a), round(b), (250, 226, 160) if math.sin(t) > 0 else (190, 160, 120))
    elif what == "friend":  # somebody looks back and waves
        q, up = s.q, i // 2 % 2
        for b in range(3, 8):
            for a in range(-3, 4):
                put(a, b, (226, 232, 244) if a < 3 else (176, 186, 210))
        for a, b in ((4, 3), (5, 2), (6, 1), (6, 0), (6, -1)) if up else ((4, 4), (5, 4), (6, 4), (7, 3)):
            put(a, b, (226, 232, 244))
            put(a, b + 1, (176, 186, 210))
        for b in range(-7, 5):
            for a in range(-6, 7):
                d = math.hypot(a, b + 2)
                if d <= 5.4:
                    put(a, b, (206, 228, 248) if d > 4.6 else (70, 86, 146))
        for b, row in enumerate(("g.......g", ".glllllg.", "gcccccccg", ".cecccec.", "gcccmcccg", "..ccccc..")):
            for a, k in enumerate(row):
                if k != ".":
                    put(a - 4, b - 5, q["eye" if k == "e" else k])


def stargazing(q, bg, gr):
    story = Story()
    stand = 39
    aside = -7
    pull = [(19, 1), (21, 0), (22, 0), (22, 0), (22, 0), (22, 0), (22, 0), (21, 1), (19, 2), None]
    story.add(3)
    story.add(12, lambda s, i, t: telescope(s, between(66, stand, ease(t))), dx=lambda i, t: round(aside * ease(t)), look=(1, 0), right=pull, lean=[0, -1, -1, -1, 1, 1, 1, 1, 0], perk=0.15, hb=lambda i, t: i // 2 % 2)
    here = {"dx": aside}
    peer = {**here, "eyes": "one", "lean": -1, "right": (18, 0)}
    scope = lambda s, i, t: telescope(s, stand)  # noqa: E731
    story.add(4, scope, look=(1, -1), **here)

    # its other eye is at the eyepiece
    def sees(what, size=lambda i, t: 1, sway=0, at=lambda i, t: stand):
        return lambda s, i, t: (telescope(s, at(i, t), sway), view(s, size(i, t), what, i))

    def moves(old, new, sways):
        gone = [(old, -4), (old, -10), (old, -16), (new, 16), (new, 10), (new, 4)]
        story.add(6, lambda s, i, t: (telescope(s, stand, sways[i]), view(s, 1, gone[i][0], i, gone[i][1])), mouth="flat", **look)

    grow = lambda i, t: ease((i + 1) / 5)  # noqa: E731
    shrink = lambda i, t: 1 - ease((i + 1) / 4)  # noqa: E731
    look = {**peer, "look": (1, 0)}
    story.add(3, scope, mouth="flat", **look)
    story.add(5, sees("moon", grow), mouth="flat", **look)
    story.add(12, sees("moon"), mouth="smile", hb=lambda i, t: i // 5 % 2, **look)
    moves("moon", "planet", (0, 1, 1, 2, 2, 2))
    story.add(13, sees("planet", sway=2), mouth=["breath"] * 6 + ["smile"] * 7, hb=lambda i, t: i // 5 % 2, perk=0.25, **look)
    moves("planet", "friend", (2, 1, 1, 0, 0, 0))
    story.add(8, sees("friend"), mouth="flat", **look)
    story.add(5, sees("friend"), eyes="wide", mouth="breath", perk=0.7, jump=[2, 1, 0, 0, 0], **here)
    far = 52  # pushed aside, to have room for a wave
    story.add(3, sees("friend"), eyes=["shut", "open", "open"], mouth="flat", look=(-1, -1), **here)
    story.add(6, sees("friend", at=lambda i, t: between(stand, far, ease(t))), look=(1, 0), right=[(19, 0), (21, 0), (22, 0), (22, 0), (21, 0), (19, 1)], lean=-1, **here)
    greets(story, sees("friend", at=lambda i, t: far), eyes="happy", mouth="open", **here)
    story.add(4, sees("friend", shrink, at=lambda i, t: far), look=(-1, -1), **here)
    push = [(19, 1), (21, 0), (22, 0), (22, 0), (22, 0), (21, 0), (19, 2), None]
    story.add(12, lambda s, i, t: telescope(s, between(far, 68, ease(t))), dx=lambda i, t: round(aside * (1 - ease(t))), look=(1, 0), right=push, lean=[0, -1, -2, -2, -1, -1, 0], perk=0.15)
    story.add(3)
    return story.play(q, bg, gr)


ACTS = {
    "bubbles": bubbles, "plane": plane, "butterfly": butterfly, "sneeze": sneeze, "ball": ball_game,
    "game": gaming, "book": reading, "somersault": somersault, "telescope": stargazing,
}  # fmt: skip


DRAFTS = {}  # not in the app yet


def preview(act, q, bg, gr):
    def idle(f):
        im = Image.new("RGB", (EDGE, H), bg)
        im.paste(gr, (0, GY, EDGE, H))
        im.paste(cell(q, 0, f, bg, gr), (0, 0))
        return im

    return [idle(f) for f in range(16, 24)] + [im for im, _ in act(q, bg, gr)] + [idle(f) for f in range(10)]


def on_both_grounds(act, size=7):
    dark, light = (preview(act, MORPHS[0], *ground) for ground in ((BG, GR), ((246, 246, 248), (222, 222, 228))))
    out = []
    for pair in zip(dark, light):
        sheet = Image.new("RGB", (2 * EDGE * size + 8, H * size), (20, 20, 22))
        for i, im in enumerate(pair):
            sheet.paste(im.resize((EDGE * size, H * size), 0), (i * (EDGE * size + 8), 0))
        out.append(sheet)
    return out


if __name__ == "__main__":
    out = Path(__file__).parent / "gifs"
    every = {**ACTS, **DRAFTS}
    for name in sys.argv[1:] or every:
        frames = on_both_grounds(every[name])
        frames[0].save(out / f"{name}.gif", save_all=True, append_images=frames[1:], duration=100, loop=0)
        print(name, len(frames))
