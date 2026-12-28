// Takes the drawings, colours and words from the app, so that the site never has its own version of them.
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { SHEETS, THEMES, WEAR } from "../src/data/cast.ts";

const site = join(import.meta.dirname, "..");
const crates = join(site, "..", "crates");
const assets = join(crates, "app", "assets");
const drawings = join(site, "public", "peeko");
const generated = join(site, "src", "generated");

const wanted = new Set<string>();

/** Leaves alone what is there already, or a running dev server would lose sight of it for a moment. */
function copy(from: string, to: string) {
  wanted.add(to);
  if (existsSync(to) && readFileSync(from).equals(readFileSync(to))) return;
  mkdirSync(dirname(to), { recursive: true });
  copyFileSync(from, to);
}

function write(name: string, data: unknown) {
  mkdirSync(generated, { recursive: true });
  writeFileSync(join(generated, `${name}.json`), JSON.stringify(data, null, 1));
}

function pngSize(path: string): [number, number] {
  const head = readFileSync(path);
  return [head.readUInt32BE(16), head.readUInt32BE(20)];
}

/** A sheet does not say how many frames it has. The click shapes do: there is one for each. */
function sheets() {
  const shapes = readFileSync(join(crates, "core", "src", "shapes.rs"), "utf8");
  const counts = new Map([...shapes.matchAll(/^const ([A-Z_]+): \[&\[Rect\]; (\d+)\]/gm)].map((m) => [m[1], Number(m[2])]));
  return Object.fromEntries(
    SHEETS.map((name) => {
      const frames = counts.get(name.toUpperCase().replace("-", "_"));
      if (!frames) throw new Error(`shapes.rs has no ${name}`);
      const [width, height] = pngSize(join(assets, "rose", `${name}.png`));
      if (width % frames) throw new Error(`${name}: ${width} px are not ${frames} frames`);
      return [name, { frames, width: width / frames, height }];
    }),
  );
}

function colours() {
  const qml = readFileSync(join(crates, "app", "qml", "Colours.qml"), "utf8");
  const body = qml.slice(qml.indexOf("({") + 1, qml.lastIndexOf("})") + 1);
  const all = JSON.parse(body) as Record<string, Record<string, [string, string]>>;
  for (const theme of THEMES) if (!all[theme]) throw new Error(`Colours.qml has no ${theme}`);
  return all;
}

/** Only messages without choices. Whoever asks for another one finds out while the site is built. */
function words(language: string) {
  const found: Record<string, string> = {};
  let message = "";
  let key = "";
  for (const line of readFileSync(join(crates, "core", "words", `${language}.ftl`), "utf8").split("\n")) {
    const start = /^([a-z][\w-]*) =\s*(.*)$/.exec(line);
    const attribute = /^\s+\.(\w+) =\s*(.*)$/.exec(line);
    if (start) {
      message = key = start[1]!;
      found[key] = start[2]!;
    } else if (attribute) {
      key = `${message}.${attribute[1]}`;
      found[key] = attribute[2]!;
    } else if (/^\s+\S/.test(line) && key) found[key] = `${found[key]}\n${line.trim()}`.trim();
    else key = "";
  }
  return Object.fromEntries(Object.entries(found).filter(([, text]) => text && !text.includes("->")));
}

for (const theme of THEMES) for (const name of SHEETS) copy(join(assets, theme, `${name}.png`), join(drawings, theme, `${name}.png`));
for (const thing of Object.values(WEAR).flat())
  for (const name of [...SHEETS, "calm-walk_left", "item"]) copy(join(assets, "worn", thing, `${name}.png`), join(drawings, "worn", thing, `${name}.png`));
copy(join(assets, "shell.png"), join(drawings, "shell.png"));
for (const size of [32, 256]) copy(join(assets, `icon-${size}.png`), join(drawings, `icon-${size}.png`));

for (const entry of readdirSync(drawings, { recursive: true, withFileTypes: true })) {
  const path = join(entry.parentPath, entry.name);
  if (entry.isFile() && !wanted.has(path)) rmSync(path);
}

/** What costs shells, and how many. */
function shop() {
  const code = readFileSync(join(crates, "core", "src", "shells.rs"), "utf8");
  const prices = [...code.slice(code.indexOf("SHOP")).matchAll(/^ {4}\(Wear::\w+, "(\w+)", (\d+)\),$/gm)].map((m) => [m[1]!, Number(m[2])] as const);
  if (!prices.length) throw new Error("shells.rs has no prices");
  return Object.fromEntries(prices);
}
write("shop", shop());
write("sheets", sheets());
write("items", Object.fromEntries(Object.values(WEAR).flat().map((thing) => [thing, pngSize(join(assets, "worn", thing, "item.png"))])));
write("colours", colours());
write("words", { en: words("en"), tr: words("tr") });
console.log(`${SHEETS.length} sheets in ${THEMES.length} themes`);
