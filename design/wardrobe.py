"""The things Peeko wears as layers above its own sheets: one layer for each thing, good for every theme and
together with everything in the other slots. Without a word after it, it checks all of them; `show` renders
the GIFs and `export` writes the layers for the app."""
import shutil
import subprocess
import sys
from multiprocessing import get_context
from pathlib import Path
from PIL import Image, ImageChops
import export_sprites
import items
import poses
import themes
import wear

# Acts that need the place themselves. What is there hops off and dissolves first, and comes back the same
# way when the act is over: the frame by which it is gone, and the one it comes back in
OFF = {
    "calm-music": {"head": (6, 97)},
    "calm-toss": {"head": (47, 68)},
    "calm-done": {"head": (10, 43)},
    "calm-magic": {"head": (124, 154)},
    "calm-sun": {"face": (9, 47)},
    "calm-cold": {"neck": (11, 51)},
}
# Frame by frame how far up it is, and how much of it is left. Not higher, or the edge of the picture cuts it.
# A scarf stays where it is: on its way up it would cover the eyes
HOPS = {"head": ((1, 1), (3, 1), (5, 0.75), (7, 0.5), (8, 0.25)), "face": ((1, 1), (3, 1), (5, 0.75), (6, 0.5), (7, 0.25)),
        "neck": ((0, 1), (0, 0.8), (0, 0.6), (0, 0.4), (0, 0.2))}
DISSOLVE = ((0, 8, 2, 10), (12, 4, 14, 6), (3, 11, 1, 9), (15, 7, 13, 5))  # in which order the pixels go


def dress(theme, *names):
    """Every sheet of Peeko in a theme, wearing these"""
    export_sprites.MORPHS[0] = themes.PETS[theme]
    poses.BLUSH[0] = export_sprites.MORPHS[0].get("blush")
    with wear.wearing(*names):
        sheets = {f"{mood}-{name}": frames for mood, all_ in export_sprites.moods().items() for name, frames in all_.items()}
        for mood in ("calm", "hot"):  # the app mirrors these when Peeko walks to the left
            with wear.mirrored():
                sheets[f"{mood}-walk_left"] = [export_sprites.walking(f, mood == "hot") for f in range(12)]
    return sheets


def aside(sheet, slot, f):
    """How far above its place it is, and how much of it is left"""
    gone, back = OFF.get(sheet, {}).get(slot, (None, None))
    hops = HOPS[slot]
    if gone is None or f < gone - len(hops) or f >= back + len(hops):
        return 0, 1
    return (0, 0) if gone <= f < back else hops[f - gone + len(hops)] if f < gone else hops[back + len(hops) - 1 - f]


def dissolved(picture, rise, left):
    out = Image.new("RGBA", picture.size)
    for y in range(rise, picture.height):
        for x in range(picture.width):
            if DISSOLVE[y % 4][x % 4] < 16 * left:
                out.putpixel((x, y - rise), picture.getpixel((x, y)))
    return out


def above(bare, dressed, own):
    """What the dressed picture has and the bare one does not, without the colours of Peeko itself,
    and how much the bare one has that is not in the dressed one"""
    out, lost = Image.new("RGBA", bare.size), 0
    if bare.tobytes() == dressed.tobytes():
        return out, lost
    a, b, to = bare.load(), dressed.load(), out.load()
    left, top, right, bottom = ImageChops.difference(bare, dressed).getbbox(alpha_only=False) or (0, 0, 0, 0)
    for y in range(top, bottom):
        for x in range(left, right):
            if a[x, y] != b[x, y]:
                if not b[x, y][3]:
                    lost += 1
                elif b[x, y][:3] not in own:
                    to[x, y] = b[x, y]
    return out, lost


def layer(theme, name, bare, dressed):
    """The layer of one thing for every sheet, and how many pixels do not fit in which"""
    own = {c for c in themes.PETS[theme].values() if isinstance(c, tuple)}
    layers, lost = {}, {}
    for sheet, frames in bare.items():
        layers[sheet] = []
        for f, (a, b) in enumerate(zip(frames, dressed[sheet], strict=True)):
            picture, missing = above(a, b, own)
            rise, left = aside(sheet, wear.ITEMS[name], f)
            if missing:
                lost[sheet] = lost.get(sheet, 0) + missing
            layers[sheet].append(dissolved(picture, rise, left) if rise or left < 1 else picture)
    return layers, lost


def tried(job):
    theme, name, bare = job
    return layer(theme, name, bare, dress(theme, name))


def bare(theme):
    return dress(theme)


def everything(theme_names=("rose",)):
    """{theme: (bare sheets, {thing: (layers, lost)})}"""
    with get_context("spawn").Pool(12) as pool:
        plain = dict(zip(theme_names, pool.map(bare, theme_names, chunksize=1)))
        jobs = [(theme, name, plain[theme]) for theme in theme_names for name in wear.ITEMS]
        done = pool.map(tried, jobs, chunksize=1)
    out = {theme: (plain[theme], {}) for theme in theme_names}
    for (theme, name, _), result in zip(jobs, done):
        out[theme][1][name] = result
    return out


def check(found):
    """Stops when a layer does not fit"""
    wrong = []
    first, *others = found
    for name, (layers, lost) in found[first][1].items():
        wrong += [f"{name} in {sheet}: {n} pixels of Peeko's own picture would have to go" for sheet, n in lost.items()]
        for theme in others:
            other = found[theme][1][name][0]
            for sheet, frames in layers.items():
                n = sum(a != b for x, y in zip(frames, other[sheet]) if x.tobytes() != y.tobytes() for a, b in zip(pixels(x), pixels(y)))
                if n:
                    wrong.append(f"{name} in {sheet}: {n} pixels are different in {theme}")
    return wrong


def pixels(im):
    raw = im.tobytes()
    return [raw[i : i + 4] for i in range(0, len(raw), 4)]


# ---------------------------------------------------------------- pictures
DARK, LIGHT = (40, 42, 50), (246, 246, 248)
CELL = 62
SIZE = 4
STORY = ["calm-idle", "calm-wave", "calm-turn", "calm-walk", "calm-walk", "calm-peek", "calm-jump", "calm-sleep"]
MOVES = [
    ("calm-stretch", "beanie", "scarf"), ("calm-somersault", "crown", "glasses"), ("calm-held", "straw_hat", "bow_tie"), ("calm-chase", "flower", "monocle"),
    ("calm-cocoa", "beanie", "glasses", "scarf"), ("calm-work", "flower", "bow_tie"), ("calm-snow", "beanie", "scarf"), ("calm-peek_talk", "straw_hat", "glasses"),
    ("calm-dizzy", "crown", "monocle", "bow_tie"), ("calm-butterfly", "flower", "glasses"), ("calm-kite", "straw_hat", "scarf"), ("hot-idle", "crown", "bow_tie"),
]  # fmt: skip
ASIDE = [("calm-music", "crown"), ("calm-toss", "straw_hat"), ("calm-done", "beanie"), ("calm-magic", "flower"), ("calm-sun", "glasses"), ("calm-cold", "scarf")]


def together(found, theme, sheet, names, f):
    plain, layers = found[theme]
    out = plain[sheet][f].copy()
    for name in sorted(names, key=lambda n: wear.SLOTS.index(wear.ITEMS[n])):
        out.alpha_composite(layers[name][0][sheet][f])
    return out


def placed(picture, ground):
    """At the right for what looks around the edge, on the floor for everything else"""
    out = Image.new("RGB", (CELL, 56), ground)
    at = (CELL - picture.width, 56 - picture.height) if picture.height > 46 else ((CELL - picture.width) // 2, 10)
    out.paste(picture, at, picture)
    return out.resize((CELL * SIZE, 56 * SIZE), 0)


def grid(pictures, across):
    w, h = pictures[0].size
    out = Image.new("RGB", (across * (w + 4) - 4, -(-len(pictures) // across) * (h + 4) - 4), (20, 20, 22))
    for i, picture in enumerate(pictures):
        out.paste(picture, (i % across * (w + 4), i // across * (h + 4)))
    return out


def show(found, folder):
    in_every_theme(found).save(folder / "wardrobe-themes.png")
    save = lambda frames, name: frames[0].save(folder / name, save_all=True, append_images=frames[1:], duration=100, loop=0)  # noqa: E731
    rose = found["rose"][0]
    steps = [(sheet, f) for sheet in STORY for f in range(len(rose[sheet]))]
    save([grid([placed(together(found, "rose", sheet, (name,), f), DARK) for name in wear.ITEMS], 4) for sheet, f in steps], "wardrobe.gif")
    for scenes, across, name in ((MOVES, 4, "wardrobe-moves.gif"), (ASIDE, 3, "wardrobe-aside.gif")):
        long = max(len(rose[sheet]) for sheet, *_ in scenes)
        at = lambda sheet, f: f % len(rose[sheet]) if "idle" in sheet or "talk" in sheet else min(f, len(rose[sheet]) - 1)  # noqa: E731
        save([grid([placed(together(found, "rose", sheet, names, at(sheet, f)), DARK) for sheet, *names in scenes], across) for f in range(long)], name)


def in_every_theme(found):
    """The layers are the same in all of them, so one of each is enough"""
    pictures = []
    for theme, ground in zip(themes.PETS, (DARK, LIGHT) * 3):
        export_sprites.MORPHS[0] = themes.PETS[theme]
        for name in wear.ITEMS:
            peeko = export_sprites.standing(0, 0)
            peeko.alpha_composite(found["rose"][1][name][0]["calm-idle"][0])
            pictures.append(placed(peeko, ground))
    return grid(pictures, len(wear.ITEMS))


# ---------------------------------------------------------------- the app
def box(picture):
    """x, y, width and height of what is on it"""
    left, top, right, bottom = picture.getbbox() or (0, 0, 0, 0)
    return [left, top, right - left, bottom - top]


def export(found):
    folder = export_sprites.ASSETS / "worn"
    shutil.rmtree(folder, ignore_errors=True)
    rust = [
        "// Generated by design/wardrobe.py. Do not edit.", "",
        "use crate::acts::Act;", "use crate::pet::{Mood, Sheet};", "use crate::settings::Wear;", "",
        "/// Where a hat is in every frame, as x, y, width and height: a click on it is one on Peeko.",
        "/// What is worn elsewhere hardly reaches beyond Peeko.",
        "pub fn boxes(hat: Wear, mood: Mood, sheet: Sheet, mirrored: bool) -> &'static [[u8; 4]] {",
        "match (hat, mood, sheet, mirrored) {",
    ]  # fmt: skip
    for name, (layers, _) in found["rose"][1].items():
        (folder / name).mkdir(parents=True)
        for sheet, frames in layers.items():
            w, h = frames[0].size
            row = Image.new("RGBA", (w * len(frames), h))
            for i, frame in enumerate(frames):
                row.paste(frame, (i * w, 0))
            row.save(folder / name / f"{sheet}.png", optimize=True)
            mood, _, kind = sheet.partition("-")
            boxes = [box(frame) for frame in frames]
            # What Peeko does at the edge while it hides never takes a click
            if wear.ITEMS[name] != "head" or kind.startswith(("corner_", "read_")) or not any(map(any, boxes)):
                continue
            left = kind.endswith("walk_left")
            kind = kind.removesuffix("_left") if left else kind
            title = kind.title().replace("_", "")
            title = f"Sheet::{title}" if kind in export_sprites.SHEET_NAMES else f"Sheet::Act(Act::{title})"
            thing = name.title().replace("_", "")
            rust.append(f"(Wear::{thing}, Mood::{mood.title()}, {title}, {str(left).lower()}) => &{boxes},")
    items.export()
    rust += ["_ => &[],", "}", "}"]
    out = export_sprites.CRATES / "core" / "src" / "hats.rs"
    out.write_text("\n".join(rust) + "\n")
    subprocess.run(["rustfmt", "--edition", "2024", out], check=True)


if __name__ == "__main__":
    if sys.argv[1:] == ["export"]:
        export(everything())
        sys.exit()
    if sys.argv[1:] == ["show"]:
        show(everything(), Path(__file__).parent / "gifs")
        sys.exit()
    problems = check(everything(("rose", "coal")))
    print("\n".join(problems) or "everything fits")
    sys.exit(bool(problems))
