"""Peeko sits down and plays with blocks."""
import math
from pathlib import Path
from PIL import Image
from poses import BG, GR, GY, H, MORPHS, W, cell

SIZE = 6
LEFT = -5  # Peeko moves over to make room
TOWER = 42  # middle of the tower
COLORS = [(92, 184, 178), (250, 204, 96), (150, 140, 220)]


def mix(a, b, t):
    return tuple(round(x + (y - x) * t) for x, y in zip(a, b))


def block(im, x, y, angle, color):
    """Middle of the block, angle in degrees. Only straight or on its corner: anything between
    looks frayed at this size."""
    dark, light = mix(color, (30, 24, 60), 0.28), mix(color, (255, 255, 255), 0.45)
    tilted = 23 <= angle % 90 <= 67
    left, top = round(x - SIZE / 2), round(y - SIZE / 2)
    for v in range(-1, SIZE + 1):
        for u in range(-1, SIZE + 1):
            du, dv = u - (SIZE - 1) / 2, v - (SIZE - 1) / 2
            if tilted:
                away = abs(du) + abs(dv)
                if away > 4:
                    continue
                edge = away > 3
                c = (light if dv < 0 else dark) if edge else color
            else:
                if not (0 <= u < SIZE and 0 <= v < SIZE):
                    continue
                c = dark if SIZE - 1 in (u, v) else light if 0 in (u, v) else color
            if abs(du) < 1 and abs(dv) < 1:
                c = (255, 255, 255)
            if 0 <= left + u < W and 0 <= top + v < H:
                im.putpixel((left + u, top + v), c)


def level(n):
    """Height of the middle of the block on level n."""
    return GY - SIZE / 2 - SIZE * n


def play(ending="fall"):
    """Yields (pose, blocks, marks) for every frame; blocks are (x, y, angle, color)."""
    frames = []
    placed = []

    def add(pose=None, blocks=None, behind=(), mark=None, **more):
        frames.append(({"dx": LEFT, **(pose or {}), **more}, list(placed if blocks is None else blocks), list(behind), mark))

    # sits down with a small bounce
    for down, dx, hb, eyes, perk, jump in (
        (0, 0, 1, "open", 0, 0), (0, -1, 1, "shut", 0.1, 1), (1, -3, 0, "shut", 0.4, 1), (3, -5, 2, "shut", -0.4, 0),
        (3, -5, 1, "open", 0.2, 0), (3, -5, 0, "open", 0, 0),
    ):
        add(down=down, dx=dx, hb=hb, eyes=eyes, perk=perk, jump=jump, look=(0, 1))
    for f in range(10):  # wiggles its feet
        add(feet=((f // 2) % 2, (f // 2 + 1) % 2) if f < 8 else (0, 0), hb=f // 4 % 2, eyes="happy" if f < 8 else "open")

    for n, color in enumerate(COLORS):
        for f in range(4):  # reaches behind its back
            add(right=((14, 3), (13, 2), (13, 2), (15, 3))[f], look=(1, 0) if f < 3 else (0, 1), lean=(0, 1, 1, 0)[f], perk=0.1)
        hand = [(18, 3), (20, 2), (21, 0)]
        for f, (hx, hy) in enumerate(hand + [hand[-1]]):  # shows it, aims
            x, y = 26 - 11 + LEFT + hx + 3, GY - 6 + hy
            add(right=(hx, hy), blocks=placed + [(x, y, 0, color)], look=(1, 0 if n < 2 else -1), mouth="flat" if f > 1 else "smile", perk=0.15)
        x0, y0 = x, y
        x1, y1 = TOWER + (0, 1, -1.5)[n], level(n)
        steps = 5
        for f in range(1, steps + 1):  # tosses it on top
            t = f / steps
            y = y0 + (y1 - y0) * t - (9 + 2 * n) * 4 * t * (1 - t) * 0.6
            add(right=((22, -3), (21, -1))[f > 2], blocks=placed + [(x0 + (x1 - x0) * t, y, 0 if t == 1 else 90 * t, color)],
                look=(1, -1 if t < 0.8 else 0), mouth="breath", perk=0.3)
        placed.append((x1, y1, 0, color))
        for f in range(4):
            add(eyes="happy" if f < 3 else "open", hb=f % 2, mouth="open" if n else "smile", perk=0.25)

    def swaying(a):
        return [(x + a * n * 0.75, y, a * n * 2.5, c) for n, (x, y, _, c) in enumerate(placed)]

    sway = (0, 0.6, 1, 0.3, -0.7, -1.3, -0.6, 0.8, 1.8, 1.2, -0.6)
    for f, a in enumerate(sway):  # it wobbles; Peeko holds its breath
        add(blocks=swaying(a), eyes="open" if f < 3 else "wide", look=(1, 0), mouth="flat" if f < 5 else "wavy", perk=0.1 + 0.04 * f, lean=-1 if f > 5 else 0)

    if ending == "stand":
        for a in (-0.9, 0.5, -0.3, 0.2, 0, 0):
            add(blocks=swaying(a), eyes="wide", look=(1, 0), mouth="flat", perk=0.4)
        for f in range(16):
            up = (0, 1, 3, 4, 3, 1, 0, 0)[f % 8]
            add(jump=up, eyes="happy", mouth="open", perk=0.5 if up else 0.2, left=(-1, 0 - (up > 1) * 2), right=(20, 0 - (up > 1) * 2), mark="stars" if 1 < f < 15 else None)
        for f in range(4):
            add(eyes="happy", hb=f // 2)
    else:
        # where every block ends up: beside, in front and far right
        start = swaying(2.4)
        goal = [(TOWER - 1, level(0), 0), (47.5, level(0), 90), (33, level(0), -270)]
        fall = 9
        path = []
        for f in range(1, fall + 1):
            now = []
            for n, ((x, y, a, c), (gx, gy, ga)) in enumerate(zip(start, goal)):
                t = min(1, f / (4 + n))
                drop = t * t
                u = f - (4 + n)
                hop = (0, 2.2, 1.6, 0)[u] if 0 <= u < 4 and n else 0
                now.append((x + (gx - x) * min(1, f / (6 + n)), y + (gy - y) * drop - hop, a + (ga - a) * min(1, f / (6 + n)), c))
            path.append(now)
        jumps = (0, 0, 2, 5, 6, 5, 2, 0, 0)
        for f, now in enumerate(path):  # startled
            add(blocks=now, jump=jumps[f], eyes="wide", mouth="breath", perk=0.75 if f > 1 else 0.4, look=(1, 0), dx=LEFT - min(f, 2), hb=1 if f == 7 else 0,
                left=(0, 1), right=(18, 1), mark="!" if f > 1 else None)
        placed = [(x, y, a, c) for (x, y, a), (_, _, _, c) in zip(goal, start)]
        back = LEFT - 2
        for f in range(7):  # hides behind shut eyes, trembling
            add(dx=back, eyes="squeezed", mouth="wavy", perk=-0.6, hb=1, lean=(1, 0)[f % 2], left=(6, 2), right=(13, 2))
        for f in range(7):  # one eye
            add(dx=back, eyes="one", mouth="flat", perk=-0.4 + 0.05 * f, hb=1 if f < 4 else 0, look=(1, 0), left=(6, 2) if f < 4 else None, right=(13, 2) if f < 4 else None)
        for f in range(12):  # puzzled
            add(dx=back + min(f // 3, 2), look=(1, 1) if f < 8 else (0, 0), lean=-1 if f < 8 else 0, mouth="flat", perk=0, eyes="shut" if f in (4, 9) else "open")

    # sweeps the blocks behind its back, the nearest first
    order = sorted(placed, key=lambda b: (b[0], b[1])) if ending == "fall" else placed[::-1]
    for i, (x, y, a, c) in enumerate(order):
        rest = order[i + 1:]
        for f in range(5):
            t = (f + 1) / 5
            bx, by = x + (20 - x) * t, y + (level(0) - y) * min(1, t * 1.6)
            reach = max(15, min(22, round(bx - 10 - 3)))
            add(blocks=rest, behind=[(bx, by, a - 90 * t, c)], right=(reach, 3), look=(1, 1) if t < 0.7 else (0, 1), lean=-1 if t < 0.5 else 0, eyes="open", mouth="smile", perk=0.1)
        placed = rest
    for down, dx, hb, eyes, perk, jump in (
        (3, -5, 0, "open", 0, 0), (3, -5, 2, "shut", -0.2, 0), (1, -3, 0, "shut", 0.3, 1), (0, -1, 0, "open", 0.3, 1), (0, 0, 1, "open", 0, 0),
    ):
        add(blocks=[], down=down, dx=dx, hb=hb, eyes=eyes, perk=perk, jump=jump)
    return frames


def sitting():
    """Sits for a while: looks around, wiggles its feet."""
    frames = play()
    down, up = frames[:6], frames[-5:]
    rest = []
    for f in range(40):
        look = (-1, 0) if 8 <= f < 16 else (1, 0) if 18 <= f < 26 else (0, 0)
        wiggle = ((f // 2) % 2, (f // 2 + 1) % 2) if f < 6 or f >= 30 else (0, 0)
        eyes = "happy" if f >= 30 else "shut" if f in (16, 17, 27) else "open"
        rest.append(({"dx": LEFT, "look": look, "lean": -look[0], "feet": wiggle, "hb": f // 5 % 2, "eyes": eyes, "perk": 0.12 * math.sin(f / 4)}, [], [], None))
    return down + rest + up


def draw(q, frame, bg=BG, gr=GR):
    pose, blocks, behind, mark = frame
    im = cell(q, 31, 0, bg, gr, sit=pose)
    if behind:  # passes behind Peeko: only shows where there is background
        layer = im.copy()
        for b in behind:
            block(layer, *b)
        for y in range(H):
            for x in range(W):
                if im.getpixel((x, y)) == bg:
                    im.putpixel((x, y), layer.getpixel((x, y)))
    for b in blocks:
        block(im, *b)
    cx = 26 + pose["dx"]
    top = GY - 21 + pose.get("down", 3) - pose.get("jump", 0)
    if mark == "!":
        for y in (*range(top - 11, top - 6), top - 5, top - 4):
            for x in (cx, cx + 1):
                if y >= 0:
                    im.putpixel((x, y), (255, 214, 110))
    if mark == "stars":
        for sx, sy in ((cx - 15, 12), (cx + 1, 5), (cx + 14, 9)):
            for a, b in ((0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)):
                im.putpixel((sx + a, sy + b), (255, 222, 110))
    return im


if __name__ == "__main__":
    out = Path(__file__).parent / "gifs"
    for name, frames in (("sitting", sitting()), ("blocks-fall", play()), ("blocks-stand", play("stand"))):
        images = [draw(MORPHS[0], f).resize((W * 8, H * 8), 0) for f in frames]
        images[0].save(out / f"{name}.gif", save_all=True, append_images=images[1:], duration=100, loop=0)
        print(name, len(images))
