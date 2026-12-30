"""Collects the licenses of all crates that end up in the Linux program, for a package to bring along.

python3 tools/notices.py [file]    writes build/THIRD_PARTY_LICENSES.txt unless told otherwise
"""

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TARGET = "x86_64-unknown-linux-gnu"
NAMES = ("LICENSE", "LICENCE", "COPYING", "COPYRIGHT", "NOTICE", "UNLICENSE")


def linked(metadata):
    """The crates of others in the program, without what only builds or tests it."""
    packages = {package["id"]: package for package in metadata["packages"]}
    nodes = {node["id"]: node for node in metadata["resolve"]["nodes"]}
    waiting = [key for key, package in packages.items() if package["name"] == "peekoro"]
    seen = set()
    while waiting:
        key = waiting.pop()
        if key in seen:
            continue
        seen.add(key)
        for dependency in nodes[key]["deps"]:
            if any(kind["kind"] is None for kind in dependency["dep_kinds"]):
                waiting.append(dependency["pkg"])
    crates = [packages[key] for key in seen if packages[key]["source"]]
    return sorted(crates, key=lambda crate: (crate["name"], crate["version"]))


def texts(crate):
    folder = Path(crate["manifest_path"]).parent
    files = sorted(file for file in folder.iterdir() if file.is_file() and file.name.upper().startswith(NAMES))
    return [file.read_text(encoding="utf-8", errors="replace").strip() for file in files]


def main():
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "build/THIRD_PARTY_LICENSES.txt"
    command = ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", TARGET]
    crates = linked(json.loads(subprocess.check_output(command, cwd=ROOT)))
    if not crates:
        sys.exit("No crates found")

    # Many crates share a text to the letter, so each is written once
    users, bare, apache = {}, [], None
    for crate in crates:
        name = f"{crate['name']} {crate['version']}"
        found = texts(crate)
        for text in found:
            users.setdefault(text, []).append(name)
            if apache is None and "Apache License" in text and "END OF TERMS AND CONDITIONS" in text:
                apache = text
        if not found:
            bare.append((name, crate["license"] or ""))
    # A few leave the text out of what they publish. All of them so far can be had under Apache 2.0
    for name, license in bare:
        if "Apache-2.0" not in license or apache is None:
            sys.exit(f"{name} ({license}) brings no text of its license")
        users[apache].append(name)

    parts = ["Peekoro contains the crates below. Each is followed by its license.\n"]
    parts += [f"{c['name']} {c['version']}: {c['license']}, {c['repository'] or 'crates.io'}" for c in crates]
    for text, names in users.items():
        parts.append(f"\n{'=' * 80}\n{', '.join(names)}\n{'=' * 80}\n\n{text}")
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("\n".join(parts) + "\n", encoding="utf-8")
    print(f"{out}: {len(crates)} crates, {len(users)} texts")


if __name__ == "__main__":
    main()
