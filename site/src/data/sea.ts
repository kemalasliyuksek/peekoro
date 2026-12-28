// The sea the site plays in. Peeko and what it holds come from the app, this is only drawn for the site.
// Letters: a is the colour of the thing, c its light side, b its shadow, d its darkest part.
// g glows, w is white. SeaKit.astro gives each a colour that fades into the water with the depth.

function dice(seed: number) {
  return () => {
    seed = (seed + 0x6d2b79f5) | 0;
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

class Paper {
  readonly cells: string[][];
  constructor(
    readonly wide: number,
    readonly high: number,
  ) {
    this.cells = Array.from({ length: high }, () => Array<string>(wide).fill("."));
  }
  at(x: number, y: number) {
    return this.cells[y]?.[x] ?? ".";
  }
  put(x: number, y: number, letter = "a") {
    x = Math.round(x);
    y = Math.round(y);
    if (x >= 0 && x < this.wide && y >= 0 && y < this.high) this.cells[y]![x] = letter;
  }
  dot(x: number, y: number, size: number, letter = "a") {
    for (let i = 0; i < size; i++) for (let j = 0; j < size; j++) this.put(x - (size - 1) / 2 + i, y - (size - 1) / 2 + j, letter);
  }
  line(x: number, y: number, toX: number, toY: number, size: number, letter = "a") {
    const steps = Math.ceil(Math.max(Math.abs(toX - x), Math.abs(toY - y))) || 1;
    for (let i = 0; i <= steps; i++) this.dot(x + ((toX - x) * i) / steps, y + ((toY - y) * i) / steps, size, letter);
  }
  /** Light from the upper left. */
  shade() {
    const before = this.cells.map((row) => [...row]);
    const full = (x: number, y: number) => (before[y]?.[x] ?? ".") !== ".";
    before.forEach((row, y) =>
      row.forEach((letter, x) => {
        if (letter !== "a") return;
        if (!full(x + 1, y) || (!full(x, y + 1) && y < this.high - 1)) this.put(x, y, "b");
        else if (!full(x - 1, y) || !full(x, y - 1)) this.put(x, y, "c");
      }),
    );
    return this;
  }
  get rows() {
    return this.cells.map((row) => row.join(""));
  }
}

function branches(seed: number, wide: number, high: number) {
  const roll = dice(seed);
  const paper = new Paper(wide, high);
  const grow = (x: number, y: number, angle: number, length: number, size: number) => {
    const toX = x + Math.cos(angle) * length;
    const toY = y - Math.sin(angle) * length;
    paper.line(x, y, toX, toY, size);
    if (length < 4) return paper.dot(toX, toY, 2);
    const next = Math.max(2, size - 1);
    grow(toX, toY, angle + 0.3 + roll() * 0.4, length * (0.66 + roll() * 0.14), next);
    grow(toX, toY, angle - 0.3 - roll() * 0.4, length * (0.66 + roll() * 0.14), next);
  };
  grow(wide / 2, high, Math.PI / 2, high * 0.32, 4);
  return paper.shade().rows;
}

function fan(high: number) {
  const wide = high * 2;
  const paper = new Paper(wide, high + 4);
  paper.line(wide / 2, high + 4, wide / 2, high - 4, 3);
  for (let ray = 0; ray <= 12; ray++) {
    const angle = Math.PI * (0.06 + (0.88 * ray) / 12);
    const long = high * (0.82 + 0.16 * Math.sin(ray * 1.9));
    paper.line(wide / 2, high, wide / 2 + Math.cos(angle) * long, high - Math.sin(angle) * long, 1);
  }
  for (const ring of [0.32, 0.52, 0.72])
    for (let step = 0; step <= 90; step++) {
      const angle = Math.PI * (0.06 + (0.88 * step) / 90);
      if (Math.sin(step * 0.9 + ring * 20) > -0.55) paper.put(wide / 2 + Math.cos(angle) * high * ring, high - Math.sin(angle) * high * ring, "b");
    }
  return paper.rows;
}

function brain(wide: number, high: number) {
  const paper = new Paper(wide, high);
  for (let y = 0; y < high; y++)
    for (let x = 0; x < wide; x++) {
      const dx = (x + 0.5 - wide / 2) / (wide / 2);
      const dy = (high - y - 0.5) / high;
      if (dx * dx + dy * dy * 0.98 < 1) paper.put(x, y);
    }
  paper.shade();
  for (let y = 2; y < high; y++)
    for (let x = 2; x < wide - 2; x++) if (paper.at(x, y) === "a" && Math.sin(x * 0.95 + Math.sin(y * 0.8) * 2.2) > 0.72) paper.put(x, y, "b");
  return paper.rows;
}

function tubes(heights: number[]) {
  const high = Math.max(...heights) + 2;
  const paper = new Paper(heights.length * 7 + 2, high);
  heights.forEach((tall, i) => {
    const left = i * 7 + 1;
    for (let y = high - tall; y < high; y++)
      for (let x = 0; x < 7; x++) paper.put(left + x, y, x === 0 ? "c" : x > 4 ? "b" : "a");
    for (let x = 1; x < 6; x++) paper.put(left + x, high - tall - 1, "c");
    for (let x = 1; x < 6; x++) paper.put(left + x, high - tall, "d");
    for (let x = 2; x < 5; x++) paper.put(left + x, high - tall + 1, "d");
  });
  return paper.rows;
}

/** So many that nothing moves by more than a pixel or two from one to the next. */
export const ROUND = 8;

/** The pictures of one swaying round. */
function swaying(draw: (phase: number) => string[]) {
  return Array.from({ length: ROUND }, (_, step) => draw((step / ROUND) * 2 * Math.PI));
}

function kelp(high: number, seed: number) {
  return swaying((phase) => {
    const paper = new Paper(17, high);
    for (let y = high - 1; y >= 0; y--) {
      const loose = (high - y) / high;
      const x = 8 + Math.sin(y * 0.16 + seed + phase) * 2.6 * loose;
      paper.dot(x, y, 2);
      const leaf = (high - y + seed) % 14;
      const side = Math.floor((high - y + seed) / 14) % 2 ? 1 : -1;
      if (leaf < 5 && y > 3) for (let i = 1; i <= 6 - leaf; i++) paper.put(x + side * (i + 0.5), y - i * 0.4);
    }
    return paper.shade().rows;
  });
}

function grass(seed: number) {
  return swaying((phase) => {
    const roll = dice(seed);
    const paper = new Paper(34, 20);
    for (let blade = 0; blade < 8; blade++) {
      const foot = 4 + blade * 3.4;
      const tall = 8 + roll() * 11;
      const lean = (roll() - 0.5) * 6;
      for (let i = 0; i < tall; i++) {
        const loose = i / tall;
        const x = Math.round(foot + lean * loose * loose + Math.sin(phase + blade) * 1.6 * loose);
        const letter = i > tall * 0.65 ? "c" : blade % 3 ? "a" : "b";
        paper.put(x, 19 - i, letter);
        if (i < tall * 0.7) paper.put(x + 1, 19 - i, "b");
      }
    }
    return paper.rows;
  });
}

function anemone() {
  return swaying((phase) => {
    const paper = new Paper(28, 20);
    for (let arm = 0; arm < 9; arm++) {
      const angle = Math.PI * (0.1 + (0.8 * arm) / 8);
      for (let i = 0; i < 12; i++) {
        const swing = Math.sin(phase + arm * 1.3 + i * 0.35) * (i / 12) * 1.7;
        paper.dot(14 + Math.cos(angle) * (3 + i) + swing, 14 - Math.sin(angle) * i, 2, i > 9 ? "g" : arm % 2 ? "a" : "c");
      }
    }
    for (let y = 13; y < 20; y++) for (let x = 7; x < 21; x++) if (x > 7 || y > 14) paper.put(x, y, x < 9 ? "c" : x > 17 ? "b" : "a");
    return paper.rows;
  });
}

function rock(seed: number, wide: number, high: number) {
  const roll = dice(seed);
  const bumps = [roll() * 6, roll() * 6, roll() * 6];
  const paper = new Paper(wide, high);
  const top = (x: number) => {
    const at = x / (wide - 1);
    const round = Math.pow(Math.sin(Math.PI * Math.min(1, Math.max(0, at))), 0.45);
    return round * high * (0.8 + 0.12 * Math.sin(at * 7 + bumps[0]!) + 0.08 * Math.sin(at * 15 + bumps[1]!));
  };
  for (let x = 0; x < wide; x++) for (let y = 0; y < top(x); y++) paper.put(x, high - 1 - y);
  paper.shade();
  for (let y = 0; y < high; y++)
    for (let x = 0; x < wide; x++) {
      if (paper.at(x, y) !== "a") continue;
      const light = x * 0.6 - (high - y) * 1.1 + Math.sin(y * 0.7 + bumps[2]!) * 2;
      if (light > wide * 0.28) paper.put(x, y, "b");
      if (roll() > 0.985) paper.put(x, y, "c");
    }
  return paper.rows;
}

/** A chimney of stone from which hot water comes. */
function vent(wide: number, high: number, seed: number) {
  const roll = dice(seed);
  const paper = new Paper(wide, high);
  for (let y = 0; y < high; y++) {
    const half = 5 + ((wide / 2 - 6) * Math.pow(y / high, 1.7)) + Math.sin(y * 0.55 + seed) * 1.2;
    for (let x = Math.ceil(wide / 2 - half); x < wide / 2 + half; x++) paper.put(x, y);
  }
  paper.shade();
  for (let y = 3; y < high; y++) for (let x = Math.floor(wide / 2 + 2); x < wide; x++) if (paper.at(x, y) === "a") paper.put(x, y, "b");
  let x = wide / 2 - 1;
  for (let y = 2; y < high * 0.72; y++) {
    if (roll() > 0.6) x += roll() > 0.5 ? 1 : -1;
    paper.put(x, y, "g");
    if (roll() > 0.75) paper.put(x + 1, y, "g");
  }
  for (let i = -3; i < 3; i++) paper.put(wide / 2 + i, 0, "g");
  return paper.rows;
}

/** Sticks out of the side of the screen, with sand on it. */
function ledge() {
  const paper = new Paper(116, 26);
  for (let x = 0; x < 116; x++) {
    const thick = 25 * Math.pow(1 - x / 116, 0.55) + Math.sin(x * 0.33) * 1.4 + Math.sin(x * 0.12) * 1.6;
    for (let y = 0; y < Math.max(4, thick); y++) if (x < 114 || y) paper.put(x, y);
  }
  paper.shade();
  for (let x = 0; x < 116; x++) for (let y = 0; y < 3 + Math.round(Math.sin(x * 0.21) + 0.4); y++) if (paper.at(x, y) !== ".") paper.put(x, y, "g");
  return paper.rows;
}

function pillar(high: number, seed: number) {
  const paper = new Paper(26, high);
  for (let x = 4; x < 22; x++) {
    // Broken off at a slant, in steps
    const broken = [6, 5, 5, 2, 0, 1, 4, 5, 8][Math.floor((seed % 2 ? 25 - x : x) / 2) - 2]!;
    for (let y = broken; y < high; y++) paper.put(x, y, x === 4 ? "c" : x % 4 === 1 || x > 19 ? "b" : "a");
  }
  for (let y = high - 7; y < high; y++) for (let x = y > high - 5 ? 0 : 2; x < (y > high - 5 ? 26 : 24); x++) paper.put(x, y, y === high - 7 || y === high - 4 ? "c" : x > 19 ? "b" : "a");
  return paper.rows;
}

function jelly() {
  return swaying((phase) => {
    const paper = new Paper(24, 34);
    const squeeze = Math.sin(phase) * 1.2;
    for (let y = 0; y < 12; y++)
      for (let x = 0; x < 24; x++) {
        const dx = (x + 0.5 - 12) / (10.5 - squeeze);
        const dy = (11.5 - y) / (11 + squeeze * 0.4);
        if (dx * dx + dy * dy < 1) paper.put(x, y);
      }
    paper.shade();
    for (const x of [7, 8, 11, 15]) paper.put(x, 4 + (x % 3), "g");
    for (let arm = 0; arm < 5; arm++)
      for (let i = 0; i < 17 - (arm % 2) * 5; i++) paper.put(4 + arm * 4 + Math.sin(phase + i * 0.45 + arm) * 1.4, 12 + i, i % 5 > 3 ? "c" : arm % 2 ? "b" : "a");
    return paper.rows;
  });
}

const STARFISH = [
  ".....cc.....",
  ".....ca.....",
  "....caab....",
  "....caab....",
  "ccccaaaabbbb",
  ".caaagaaaab.",
  "..caaaagab..",
  "...caaaab...",
  "...cagaab...",
  "..caabbaab..",
  "..cab..bab..",
  ".cb......bb.",
];
const CHEST = [
  "......cccccccccccccccccccc......",
  "....ccaaaaaaaaaaaaaaaaaaaabb....",
  "...caaaaaaaaaaaaaaaaaaaaaaaab...",
  "..caggaaaaaaaaaaaaaaaaaaaaggab..",
  "..caggaaaaaaaaaaaaaaaaaaaaggab..",
  "..caggaaaaaaaaaaaaaaaaaaaaggab..",
  "..dddddddddddddddddddddddddddd..",
  "..dddggddgggddgggwdddggddggddd..",
  "..ddggggggwgggggggggggggwggggd..",
  "..gggggggggggggggggggggggggggg..",
  "..cbbbbbbbbbbbbbbbbbbbbbbbbbbb..",
  "..caggaaaaaaagggggaaaaaaaaggab..",
  "..caggaaaaaaagdddgaaaaaaaaggab..",
  "..cbbbbbbbbbbggdggbbbbbbbbbbbb..",
  "..caggaaaaaaaagggaaaaaaaaaggab..",
  "..caggaaaaaaaaaaaaaaaaaaaaggab..",
  "..cbbbbbbbbbbbbbbbbbbbbbbbbbbb..",
  "..caggaaaaaaaaaaaaaaaaaaaaggab..",
  "..bbbbbbbbbbbbbbbbbbbbbbbbbbbb..",
];
const BOTTLE = [
  "...............bb",
  "..............bbb",
  "............cabb.",
  "...........caab..",
  "......ccccaaab...",
  "....ccwwwaaab....",
  "...cwwwwwwab.....",
  "..caawwbwwwab....",
  ".caawwbwwwaab....",
  ".cawwbwwwaaab....",
  ".cawwwwwaaab.....",
  ".caawwwaaab......",
  "..caaaaabb.......",
  "...bbbbb.........",
];
const FISH = [
  [".....ccc......", "...ccaaaaa...b", ".caaaaaaaaa.bb", "cawdaabaaaaabb", "aaaaabaaaaabbb", ".aaaaabaaab.bb", "...bbbbbb....b", ".....bb......."],
  ["....cc...", "..caaaab.", "cadaggaab", "caaaggabb", ".baaaab.b", "...bb...."],
];

export const KIT = {
  branch: [branches(5, 46, 40)],
  branchy: [branches(11, 40, 34)],
  twig: [branches(23, 30, 24)],
  fan: [fan(26)],
  brain: [brain(30, 15)],
  dome: [brain(18, 9)],
  tubes: [tubes([17, 25, 12])],
  pipes: [tubes([10, 15])],
  kelp: kelp(76, 2),
  weed: kelp(50, 7),
  grass: grass(4),
  anemone: anemone(),
  rock: [rock(3, 58, 26)],
  boulder: [rock(9, 34, 17)],
  pebble: [rock(14, 15, 7)],
  vent: [vent(38, 46, 3)],
  chimney: [vent(28, 30, 8)],
  pillar: [pillar(52, 2)],
  stump: [pillar(24, 5)],
  ledge: [ledge()],
  jelly: jelly(),
  starfish: [STARFISH],
  chest: [CHEST],
  bottle: [BOTTLE],
  fish: [FISH[0]!],
  small: [FISH[1]!],
} satisfies Record<string, string[][]>;
export type Thing = keyof typeof KIT;

/** Where the colours of a thing come from, by default. */
export const HUE: Record<Thing, string> = {
  branch: "#f0837c", branchy: "#c77ad6", twig: "#f3b45c", fan: "#e46a9b", brain: "#e9a25e", dome: "#b98be0", tubes: "#8f86e6", pipes: "#f08f6c",
  kelp: "#4f9e6b", weed: "#69ad5c", grass: "#5cab86", anemone: "#ee7fa5", rock: "#8c84a6", boulder: "#968cab", pebble: "#a398b3",
  vent: "#6e6078", chimney: "#7a6a80", pillar: "#cfc3c4", stump: "#c8bbbe", ledge: "#8c84a6", jelly: "#d9a0ec", starfish: "#f29a55",
  chest: "#a8683f", bottle: "#7cc5b4", fish: "#f4a24f", small: "#6fb8e0",
}; // prettier-ignore

// The ground: the same strip again and again, so whole waves have to fit into it

export const STRIP = 400;
const wave = (x: number, times: number, shift: number) => Math.sin((x / STRIP) * 2 * Math.PI * times + shift);

function strip(high: number, top: (x: number) => number) {
  let path = "";
  let from = 0;
  let level = Math.round(top(0));
  for (let x = 1; x <= STRIP; x++) {
    const now = x === STRIP ? NaN : Math.round(top(x));
    if (now === level) continue;
    path += `M${from} ${high - level}h${x - from}V${high}h${from - x}z`;
    from = x;
    level = now;
  }
  return mask(STRIP, high, path);
}

function mask(wide: number, high: number, path: string) {
  return `url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 ${wide} ${high}' preserveAspectRatio='none' shape-rendering='crispEdges'%3E%3Cpath d='${path}'/%3E%3C/svg%3E")`;
}

const sand = (x: number) => 26 + wave(x, 2, 1) * 3 + wave(x, 5, 0.4) * 1.6 + wave(x, 11, 2) * 0.7;

/** Fades from one colour into another in the way of pixels. */
function dither() {
  const order = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
  let path = "";
  for (let y = 0; y < 14; y++) for (let x = 0; x < 4; x++) if (order[(y % 4) * 4 + x]! < (y / 13) * 17 - 0.5) path += `M${x} ${y}h1v1h-1z`;
  return mask(4, 14, path);
}

function ripples() {
  const roll = dice(77);
  let path = "";
  for (let i = 0; i < 46; i++) {
    const x = Math.floor(roll() * (STRIP - 14));
    const y = Math.floor(roll() * 17) + 2;
    const long = 3 + Math.floor(roll() * 9);
    path += `M${x} ${y}h${long}v1h-${long}z`;
    if (long > 7) path += `M${x + 2} ${y + 1}h${long - 4}v1h${4 - long}z`;
  }
  return mask(STRIP, 20, path);
}

export const GROUND = {
  far: strip(60, (x) => 36 + wave(x, 1, 0) * 9 + wave(x, 3, 1.7) * 7 + wave(x, 7, 0.3) * 3 + wave(x, 23, 1) * 1.2),
  near: strip(50, (x) => 36 + wave(x, 2, 3) * 5 + wave(x, 3, 0.7) * 4 + wave(x, 9, 2) * 1.6),
  sand: strip(32, sand),
  rim: strip(32, (x) => sand(x) + 1.6),
  dither: dither(),
  ripples: ripples(),
};
