"""Peeko chases its tail: turns on the spot while the tail stays just out of reach."""
import math
from PIL import Image
import wear
from poses import BG, BODY, CX, GR, GY, H, HEAD, WH, W

WRAP = 118  # how far the tail reaches around the body, in degrees
GLANCE = -55  # how far the head turns ahead of the body, towards the tail


def spin(q, turn, f=0, bg=BG, gr=GR, bend=1):
    """turn: where the body faces, in degrees. 0 is us, -90 is left, 180 is away.
    bend: 0 looks straight ahead, 1 looks left at the tip of the tail."""
    im = Image.new("RGB", (W, H), bg)

    def p(x, y, c):
        x, y = math.floor(x + 0.5), math.floor(y + 0.5)
        if 0 <= x < W and 0 <= y < H:
            im.putpixel((x, y), c)

    def r(x, y, w, h, c):
        for j in range(h):
            for i in range(w):
                p(x + i, y + j, c)

    def around(angle, radius):
        """Sideways and towards us, for a point on a circle around the body."""
        a = math.radians(turn + angle)
        return radius * math.sin(a), radius * math.cos(a)

    def head(angle, radius):
        return around(angle + GLANCE * bend, radius)

    r(0, GY, W, H - GY, gr)
    bob = (f // 2) % 2
    lean = around(-90, 1.5)[0] * bend  # towards the tail
    top = GY - 20 + bob
    hx, by = CX - 11 + round(lean), top + 11 - bob
    middle = CX - 0.5

    # The tail wraps around from behind; its near half is drawn over the body
    tail = []
    for i in range(80):  # close enough to leave no gaps
        u = i / 79
        x, z = around(180 + WRAP * u, 7 + 11 * min(1, u * 1.6))
        tail.append((middle + x, GY - 6 + z * 0.16 - 2 * u, z, 2.3 - 1.3 * u * u, u))

    def draw_tail(near):
        part = [t for t in tail if (t[2] > 0) == near]
        for x, y, z, half, u in part:
            for d in (-1, 1):
                p(x, y + d * (half + 1), q["g2"] if d < 0 else q["g"])
        for x, y, z, half, u in part:
            c = q["g"] if u > 0.88 else q["c"] if near else q["d"]
            for d in range(-round(half), round(half) + 1):
                p(x, y + d, c)

    def gills(near):
        for side in (-1, 1):
            x, z = head(90 * side, 10)
            if (z > 0) != near:
                continue
            reach = x / 10  # seen from the end when it points at us
            for (up, tilt, length) in ((2, 0.62, 8), (5, 0.12, 8), (8, -0.35, 7)):
                bx, y0 = hx + 10.5 + x, top + up
                for i in range(length):
                    gx = bx + reach * i * math.cos(tilt)
                    gy = y0 - i * math.sin(tilt) - (i / length) ** 2 * 1.5
                    gy -= i * 0.3 * (1 - abs(reach))  # fans up when seen from the end
                    gx += (up - 5) * 0.12 * i * (1 - abs(reach))
                    if i in (3, 5, 7):
                        p(gx, gy - 2, q["g2"])
                        p(gx, gy + 2, q["g2"])
                    p(gx, gy, q["g"])
                    p(gx, gy + 1, q["g"])

    def arms(near):
        """Short and in one piece, stretched out to where the head looks, one after the other."""
        for n, side in enumerate((-1, 1)):
            x, z = around(55 * side, 5)
            out = (f // 3 + n) % 2
            dx, dz = head(0, (8 + 3 * out) * bend)
            if (z + dz / 2 > 0) != near:
                continue
            x0, y0 = CX - 1 + x, by + 2
            x1, y1 = x0 + dx, y0 + 3 - 2 * out * bend + dz * 0.1
            steps = max(1, math.ceil(max(abs(x1 - x0), abs(y1 - y0))))
            points = [(x0 + (x1 - x0) * i / steps, y0 + (y1 - y0) * i / steps) for i in range(steps + 1)]
            for ax, ay in points:
                r(ax, ay + 1, 2, 2, q["d"])
            for ax, ay in points:
                r(ax, ay, 2, 2, q["c"])
            if bend > 0.5:  # a blunt paw at the end, set off from what is behind it
                r(x1 - 1, y1, 4, 2, q["d"])
                r(x1, y1 - 1, 2, 4, q["d"])
                r(x1 - 0.5, y1 - 1, 3, 3, q["c"])
                r(x1 - 0.5, y1 - 1, 3, 1, q["l"])

    draw_tail(False)
    gills(False)
    arms(False)
    for n, side in enumerate((-1, 1)):  # feet shuffle
        x, z = around(60 * side, 6)
        r(CX - 2 + x, GY - 2 - ((f // 2 + n) % 2), 3, 2, q["d"])
    for y, row in enumerate(BODY):
        for x, k in enumerate(row + row[::-1]):
            if k != ".":
                p(CX - 11 + x, by + y, q["d"] if k == "d" else q["c"])
    x, z = around(0, 5)
    if z > -1:  # belly
        width = round(2 + 5 * max(0, z / 5))
        r(CX - width / 2 + x, by + 1, width, 5, q["w"])
    if z < 1:  # fin along the back
        bx, bz = around(180, 5)
        r(CX - 1 + bx, by, 2, 5, q["g2"])
    side, near = head(-48, 10)
    wear.hat_turning(p, hx, top, side, near > 0, False)
    for y, row in enumerate(HEAD):
        for x, k in enumerate(row + row[::-1]):
            if k != ".":
                p(hx + x, top + y, q[k])
    ahead, near = around(0, 6)
    wear.collar(p, hx + 3, top + 11, 16, round(CX - 1 + ahead), near / 6)
    side, near = head(-48, 10)
    wear.hat_turning(p, hx, top, side, near > 0, True)
    for side in (-1, 1):  # eyes and cheeks slide around the head
        x, z = head(37 * side, 11)
        if z > 1:
            w = 3 if z > 5 else 2
            ex = hx + 11 + x - w / 2
            ex = max(hx, min(hx + 22 - w, ex))
            r(ex, top + 4, w, 3, q["eye"])
            p(ex, top + 4, WH)
        x, z = head(58 * side, 11)
        if z > 1:
            r(hx + 10 + x, top + 8, 2, 1, q["cheek"])
    wear.spectacles_turning(p, hx + 11, top + 5, [head(37 * side, 11) for side in (-1, 1)])
    x, z = head(0, 11)
    if z > 2:
        w = 6 if z > 7 else 4
        mx = hx + 11 + x - w / 2
        r(mx, top + 7, w, 1, q["m"])
        r(mx + 1, top + 8, w - 2, 1, q["m"])
    if z < -2:  # fin on the back of the head
        bx, _ = head(180, 9)
        r(hx + 10 + bx, top + 1, 2, 9, q["g2"])
    gills(True)
    draw_tail(True)
    arms(True)
    return im


# Stands until the head is bent, speeds up gently, goes round twice, slows down
TURNS = [0, 0, 0, 0, 0, -4, -12, -24]
while TURNS[-1] > -690:
    TURNS.append(TURNS[-1] - 15)
TURNS += [-705, -713, -718, -720, -720, -720, -720, -720]


def chase(q, bg=BG, gr=GR):
    """The head bends towards the tail first and straightens up last."""
    last = len(TURNS) - 1
    bends = [min(1, (f + 1) / 6, (last - f + 1) / 6) for f in range(last + 1)]
    return [spin(q, turn, f, bg, gr, bend) for f, (turn, bend) in enumerate(zip(TURNS, bends))]
