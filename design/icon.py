"""Peekoro's icon: Peeko's face where there are few pixels, all of Peeko where there are more."""
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).parent.parent
ASSETS = ROOT / "crates" / "app" / "assets"
ICONS = ROOT / "packaging" / "linux" / "icons" / "hicolor"
COLOURS = {"a": "#f07896", "b": "#cc3e68", "c": "#ffdce0", "d": "#fabec8", "e": "#eca8b6", "f": "#faf9f4", "g": "#221c28", "h": "#de92a4"}
OUTLINE = "#7d2546"

# The left halves. The right ones mirror them, except for the light in the eyes.
FACE_22 = """
..a........
.ab........
.bb........
..bb..ccccc
a..bbcddddd
aa.bcdddddd
bbbbddddddd
..bbddfgddd
....ddggddd
a...ddggddd
aabbddddddd
bbbbdddddbd
..b.ddddddb
.ab.edddddd
.a...hhhhhh
""".split()
FACE_16 = """
a.......
bb......
.bb.cccc
a.bccddd
bbbddddd
..bdggdd
a..dggdd
bbbddddb
..bddddd
.ab.hhhh
""".split()


def colour(code):
    return (*(int(code[i:i + 2], 16) for i in (1, 3, 5)), 255)


def square(image, size):
    result = Image.new("RGBA", (size, size))
    result.alpha_composite(image, ((size - image.width) // 2, (size - image.height) // 2))
    return result


def larger(image, times):
    return image.resize((image.width * times, image.height * times), Image.Resampling.NEAREST)


def face(half):
    image = Image.new("RGBA", (2 * len(half[0]), len(half)))
    for y, row in enumerate(half):
        for x, code in enumerate(row + row[::-1].replace("gf", "fg")):
            if code != ".":
                image.putpixel((x, y), colour(COLOURS[code]))
    return image


def whole():
    """Peeko as it stands outside, without its shadow and with a line around it."""
    pet = Image.open(ASSETS / "calm-idle.png").convert("RGBA").crop((8, 15, 44, 41))
    image = Image.new("RGBA", (pet.width + 2, pet.height + 2))
    image.alpha_composite(pet, (1, 1))
    around = image.copy()
    for y in range(image.height):
        for x in range(image.width):
            near = [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
            near = [p for p in near if 0 <= p[0] < image.width and 0 <= p[1] < image.height]
            if not image.getpixel((x, y))[3] and any(image.getpixel(p)[3] for p in near):
                around.putpixel((x, y), colour(OUTLINE))
    return around


def main():
    small, tiny, pet = square(face(FACE_22), 22), square(face(FACE_16), 16), whole()
    icons = {16: tiny, 22: small, 32: larger(tiny, 2), 44: larger(small, 2), 48: square(pet, 48)}
    # No whole number of pixels fits here
    icons[64] = larger(square(pet, 40), 16).resize((64, 64), Image.Resampling.BOX)
    icons[128] = square(larger(pet, 3), 128)
    icons[256] = square(larger(pet, 6), 256)
    for size, icon in icons.items():
        icon.save(ASSETS / f"icon-{size}.png")
        if size != 44:
            folder = ICONS / f"{size}x{size}" / "apps"
            folder.mkdir(parents=True, exist_ok=True)
            icon.save(folder / "dev.peekoro.app.png")


if __name__ == "__main__":
    main()
