"""What Peeko does about exchange rates: tosses a coin, or watches one rise on a wave or sink."""
import math
from poses import CX, GY
from agents import EDGE, TIN as GOLD, TIN_D as GOLD_D, TIN_L as GOLD_L, Scene, Sky, between, ease

WATER, WATER_L, WATER_D, FOAM = (84, 144, 214), (118, 178, 236), (62, 112, 182), (214, 234, 252)
SMALL = [".LLLLL.", "LMMMMMD", "LMLLLMD", "LMLMDMD", "LMLDDMD", "LMMMMMD", ".DDDDD."]
BIG = ["..LLLLL..", ".LMMMMMD.", "LMMLLLMMD", "LMLMMMDMD", "LMLMMMDMD", "LMLMMMDMD", "LMMDDDMMD", ".LMMMMMD.", "..DDDDD.."]
SUNK = (150, 110, 90)  # keeps the coin warm under water
INK = {"L": GOLD_L, "M": GOLD, "D": GOLD_D}
FACE = 15  # how far the face of the wave reaches
AT = 20  # how far behind the foot of the wave the coin floats


def mix(a, b, t):
    return tuple(round(u * (1 - t) + v * t) for u, v in zip(a, b))


def spin(t, turns):
    """How wide a coin looks in flight. It leaves and lands facing us."""
    return max(0.1, abs(math.cos(math.pi * turns * t)))


def coin(s, x, y, art=SMALL, wide=1.0, deep=0.0, under=None):
    """x, y: middle; wide: 1 facing us, near 0 seen from the edge; deep: how far under water;
    under: height of the water at some x, which then covers the lower part."""
    n = len(art)
    half = max(0.5, n / 2 * wide)
    for j in range(n):
        for i in range(-math.floor(half), math.floor(half) + 1):
            k = art[j][min(n - 1, max(0, round(n // 2 + i / half * (n / 2 - 0.5))))]
            if k != ".":
                at, row = round(x) + i, round(y) + j - n // 2
                if under and row == under(at):
                    continue  # the foam runs across
                wet = 0.35 if under and row > under(at) else deep
                s.dot(at, row, mix(INK[k], SUNK, wet))


HELD = 24  # how far out the paw holds the coin, clear of the face


def toss(q, bg, gr):
    """Throws a coin twice. The third time it comes down on the head and has to hop back."""
    throws = ((12, 21, 12), (24, 35, 20))
    up, lands, hops, caught = 38, 48, 59, 67
    frames = []
    for f in range(78):
        aside = round(-6 * min(ease((f - 1) / 7), ease((76 - f) / 7)))
        lift = min(ease((f - 3) / 6), ease((75 - f) / 6))
        flying = next(((a, b, h) for a, b, h in throws if a <= f < b), None)
        pose = {"dx": aside, "look": (1, 1), "mouth": "smile", "perk": 0.1}
        dip = 1 if f in (11, 23, 37) or f in (21, 35, caught) else -1 if f in (12, 24, up) else 0
        if f < 3 or f >= 75:
            pose.update(look=(0, 0))
        if flying or up <= f < lands:
            pose.update(look=(1, -1), perk=0.25)
        if up + 5 <= f < lands:
            pose.update(look=(0, -1), mouth="breath")
        if lands <= f < lands + 2:
            pose.update(eyes="squeezed", mouth="flat", hb=1, perk=-0.3, look=(0, 0))
        if lands + 2 <= f < hops - 2:
            pose.update(look=(0, -1), mouth="flat", lean=(0, 1, 1, 0, -1, -1, 0)[(f - lands - 2) % 7])
        if hops - 2 <= f < hops:
            pose.update(look=(0, -1), hb=1, perk=-0.1)
        if hops <= f < hops + 4:
            pose.update(jump=(2, 3, 2, 0)[f - hops], mouth="open", perk=0.45)
        if hops <= f < hops + 2:
            pose.update(look=(0, -1))
        if hops + 2 <= f < caught:
            pose.update(look=(1, -1))
        if caught <= f < caught + 6:
            pose.update(eyes="happy", mouth="open", perk=0.3, hb=(f - caught) // 2 % 2)
        if lift > 0:
            pose["right"] = (round(between(16, HELD, lift)), round(between(3, -1, lift)) + dip)
        s = Scene(q, bg, gr, **pose)
        paw = (CX + s.pose["dx"] - 11 + HELD, s.body - 1)
        rest = (paw[0] + 1, paw[1] - 4)
        crown = (s.cx, s.head - 1)
        if lift > 0:
            hand = (CX + s.pose["dx"] - 11 + pose["right"][0], s.body + s.pose["hb"] + pose["right"][1])
            if flying:
                a, b, h = flying
                t = (f - a + 0.5) / (b - a)
                coin(s, rest[0], rest[1] - h * 4 * t * (1 - t), wide=spin(t, 2 if h < 15 else 3))
            elif up <= f < lands:
                t = (f - up + 0.5) / (lands - up)
                coin(s, between(rest[0], crown[0], t), between(rest[1], crown[1], t) - 14 * 4 * t * (1 - t), wide=spin(t, 3))
            elif lands <= f < hops:  # lies flat on the head
                s.box(crown[0] - 3, crown[1] - 1, 7, 1, GOLD_L)
                s.box(crown[0] - 3, crown[1], 7, 1, GOLD_D)
            elif hops <= f < caught:
                t = (f - hops + 0.5) / (caught - hops)
                coin(s, between(crown[0], rest[0], t), between(crown[1], rest[1], t) - 12 * 4 * t * (1 - t), wide=spin(t, 2))
            elif lift > 0.45:  # comes out from behind the back
                coin(s, hand[0] + 1, hand[1] - 4, wide=min(1, lift))
            s.box(hand[0], hand[1], 2, 2, q["c"])
            s.box(hand[0], hand[1], 2, 1, q["l"])
        frames.append((s.im, s.ground))
    return frames


def surface(f, x, level, front):
    """Height of the water at x: a hollow face towards Peeko, then the crest and the open sea."""
    t = max(0, min(1, (x - front) / FACE))
    swell = math.sin(x / 3.2 - f / 2.2) * 0.9 if t == 1 else 0
    return level * (0.25 * t + 0.75 * t**2.6) + swell - (1.5 * min(1, (x - front - FACE) / 6) if t == 1 else 0)


def water(s, f, level, front):
    for x in range(EDGE):
        high = round(surface(f, x, level, front))
        for j in range(high):
            y = GY - high + j
            # stripes run along the face, up to the crest
            stripe = j in (5, 10, 16) and (x * 2 + f * 2 + j * 5) % 17 < 9
            c = FOAM if j == 0 else WATER_L if j < 2 or stripe else WATER_D if j > 13 else WATER
            s.dot(x, y, c, True)
    # the crest leans over and drips
    crest = round(front + FACE)
    top = GY - round(surface(f, crest, level, front))
    if level > 12:
        curl = 3 + (f // 3) % 2
        for i in range(curl + 1):
            s.box(crest - i, top + (i * i) // 5, 1, 3 if i < curl else 2, FOAM if i > 1 else WATER_L, True)
            s.dot(crest - i, top + (i * i) // 5, FOAM, True)
        for i in range(2):
            fall = (f * 2 + i * 7) % 13
            if top + 3 + fall < GY - 2:
                s.dot(crest - curl - i, top + 3 + fall, FOAM, True)
    # foam where it meets the floor
    for i in range(6):
        s.dot(front + 1 + i * 2 + (f // 2 + i) % 2, GY - 1 - (i + f // 3) % 2, FOAM, True)


def rise(q, bg, gr):
    """A low wave brings a coin in and swells until the coin is high above the floor."""
    frames = []
    for f in range(68):
        aside = round(-8 * min(ease((f - 1) / 9), ease((66 - f) / 9)))
        out = ease((f - 50) / 13)
        front = between(between(58, 26, ease(f / 12)), 60, out)
        level = between(7, 25, ease((f - 17) / 17))
        pose = {"dx": aside, "look": (1, 1), "mouth": "smile", "perk": 0.1 + 0.1 * min(ease(f / 6), ease((66 - f) / 6))}
        if f < 2 or f >= 59:
            pose.update(look=(0, 0))
        if 22 <= f < 59:
            pose.update(look=(1, 0) if f < 27 else (1, -1), mouth="breath" if f < 40 else "smile")
        if 34 <= f < 50:
            pose.update(hb=(f // 4) % 2)
        s = Scene(q, bg, gr, **pose)
        water(s, f, level, front)
        x = front + AT
        coin(s, x, GY - level - 3 + round(math.sin(f / 2.6) * 0.8), BIG)
        frames.append((s.im, s.ground))
    return frames


def sink(q, bg, gr):
    """A high wave brings a coin in. The coin goes down through the water to the floor."""
    level, floor = 25, GY - 5
    frames, trail = [], []
    for f in range(68):
        aside = round(-8 * min(ease((f - 1) / 9), ease((66 - f) / 9)))
        out = ease((f - 50) / 13)
        front = between(between(58, 26, ease(f / 12)), 60, out)
        t = ease((f - 14) / 21)
        top = GY - level - 3
        y = between(top + round(math.sin(f / 2.6) * 0.8), floor, t)
        x = front + AT + (round(math.sin((f - 14) / 3) * 1.6) if 0 < t < 1 else 0)
        pose = {"dx": aside, "look": (1, -1), "mouth": "smile", "perk": 0.1 + 0.1 * min(ease(f / 6), ease((66 - f) / 6))}
        if f < 2 or f >= 59:
            pose.update(look=(0, 0))
        if 22 <= f < 59:
            pose.update(look=(1, 0) if f < 26 else (1, 1), mouth="breath" if f < 40 else "smile")
        if 34 <= f < 50:
            pose.update(hb=(f // 4) % 2)
        s = Scene(q, bg, gr, **pose)
        water(s, f, level, front)
        coin(s, x, y, BIG, deep=0.35 * min(1, t * 3))
        if 20 <= f < 42 and f % 4 == 0:
            trail.append((f, x + (f % 3 - 1) * 2, y - 5))
        for born, a, b in trail:
            at = b - (f - born) * 1.5
            if f > born and at > GY - level + 2:
                s.box(a + math.sin(f + born) * 0.7, at, 2, 2, FOAM)
        frames.append((s.im, s.ground))
    return frames


ACTS = {"toss": toss, "rise": rise, "sink": sink}


# With the mouth Peeko makes about it
HERALDS = {"rise": "o", "sink": "o"}
SEA, REACH = 23, 12  # where the little wave above Peeko ends, below and to the left


def heralded(frames, kind):
    """A little wave comes in above Peeko while it looks out, with a coin that goes up or down."""
    out = []
    for f, frame in enumerate(frames):
        s = Sky(frame)
        away = 1 - min(ease(f / 8), ease((35 - f) / 8))
        t = ease((f - (9 if kind == "rise" else 7)) / 10)
        level = between(5, 13, t) if kind == "rise" else 13
        front = REACH + 42 * away

        def top(x):
            face = min(1, max(0, (x - front) / 9))
            bob = math.sin(x / 2.6 - f / 2.2) * 0.8 if face == 1 else 0
            return SEA - round(level * (0.3 * face + 0.7 * face**2.4) + bob)

        x = round(front + 15)
        middle = between(top(x) - 2, SEA - 5, t if kind == "sink" else 0)
        sway = round(math.sin(f / 2.5)) if kind == "sink" and 0 < t < 1 else 0
        for column in range(math.ceil(front), s.im.width):
            # hangs in the air, so its lower side is round and never still
            low = SEA - round(4 * max(0, 1 - (column - front) / 14) ** 1.5) + (math.sin(column / 2.9 + f / 3) > 0.2)
            high = top(column)
            for y in range(high, low):
                j = y - high
                stripe = j in (4, 8) and (column * 2 + f * 2 + j * 5) % 13 < 6
                s.dot(column, y, FOAM if j == 0 else WATER_L if j < 2 or stripe else WATER_D if j > 9 or y == low - 1 else WATER)
        coin(s, x + sway, middle, under=top if kind == "sink" else None)
        # the crest leans over
        crest = round(front + 9)
        if level > 8:
            for i in range(4):
                s.box(crest - i, top(crest) + i * i // 4, 1, 1 if i == 3 else 2, FOAM)
        if kind == "sink":
            for i in range(3):  # bubbles
                age = f - 12 - 4 * i
                if 0 <= age < 5:
                    s.dot(x - 1 + i, SEA - 8 - age, FOAM)
        for i in range(2):  # drips
            fall = (f + 6 * i) % 12
            if fall < 5 and away == 0:
                s.box(REACH + 7 + 11 * i, SEA - 1 + i + fall, 1, 2, WATER_L)
        out.append(s.im)
    return out
