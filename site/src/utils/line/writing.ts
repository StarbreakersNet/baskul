import { moveLine } from "@/utils/line/drawing";
import { samplePath, type LinePoint } from "@/utils/line/path";

/** Un point, en deux petites boucles : un rond unique disparaît quand la ligne est redécoupée. */
function dot(x: number, y: number) {
  return `M${x} ${y}c5 0 5 7 0 7c-5 0-5-7 0-7c5 0 5 7 0 7c-5 0-5-7 0-7`;
}

/** Chaque signe tient dans une hauteur de 100, sur sa ligne de base. */
const GLYPHS: Record<string, string> = {
  "0": "M30 0C5 0 5 100 30 100C55 100 55 0 30 0",
  "1": "M12 22L34 0V100",
  "2": "M8 26C8 -8 54 -8 52 28C50 52 18 72 6 100H56",
  "3": "M8 14C18 -6 52 -4 50 24C49 42 34 47 24 47C40 47 56 54 54 74C52 106 14 106 5 84",
  "4": "M40 100V0L4 70H58",
  "5": "M50 0H16L12 44C24 32 56 36 54 68C52 104 14 106 5 84",
  "6": "M46 4C18 14 6 44 6 68C6 110 54 110 54 70C54 36 12 36 7 66",
  "7": "M6 0H54L22 100",
  "8": "M30 47C4 40 6 0 30 0C54 0 56 40 30 47C0 54 0 100 30 100C60 100 60 54 30 47",
  "9": "M53 32C50 64 6 62 6 30C6 -8 54 -10 54 30C54 60 46 88 24 100",
  "a": "M48 60C42 38 6 38 6 72C6 106 42 106 48 82V46V100",
  "b": "M8 0V100V72C10 38 50 38 50 72C50 106 10 106 8 72",
  "c": "M46 56C34 38 6 44 6 72C6 102 34 106 46 90",
  "d": "M48 72C46 38 6 38 6 72C6 106 46 106 48 72V0V100",
  "e": "M7 72H50C50 36 6 36 6 72C6 104 34 108 48 90",
  "f": "M38 4C26 -4 16 4 16 22V100M2 46H34",
  "g": "M48 72C46 38 6 38 6 72C6 106 46 106 48 72V46V108C48 134 16 134 8 118",
  "h": "M8 0V100V70C12 40 46 36 46 66V100",
  "i": `M8 46V100${dot(8, 20)}`,
  "j": `M18 46V112C18 126 8 130 1 123${dot(18, 20)}`,
  "k": "M8 0V100V74L42 46L20 65L46 100",
  "l": "M8 0V86C8 98 16 101 22 98",
  "m": "M8 46V100V68C12 40 38 38 38 66V100V68C42 40 68 38 68 66V100",
  "n": "M8 46V100V68C12 40 46 38 46 66V100",
  "o": "M28 44C-2 44 -2 100 28 100C58 100 58 44 28 44",
  "p": "M8 46V130V72C10 38 50 38 50 72C50 106 10 106 8 72",
  "q": "M48 72C46 38 6 38 6 72C6 106 46 106 48 72V46V130",
  "r": "M8 46V100V70C10 50 22 44 34 46",
  "s": "M40 54C28 38 6 44 8 58C10 74 42 68 42 86C42 104 14 106 4 90",
  "t": "M16 16V84C16 100 26 102 36 97M2 46H34",
  "u": "M8 46V80C8 106 42 106 46 80V46V100",
  "v": "M4 46L26 100L48 46",
  "w": "M4 46L20 100L36 54L52 100L68 46",
  "x": "M6 46L46 100M46 46L6 100",
  "y": "M6 46L27 98M48 46L16 128",
  "z": "M6 46H46L6 100H48",
  "'": "M8 4V22",
  ".": `${dot(8, 95)}`,
  ",": "M10 96L4 114",
  "!": `M8 4V74${dot(8, 95)}`,
  "?": `M6 22C8 -8 50 -6 48 26C46 46 27 48 27 72${dot(27, 95)}`,
  "-": "M6 72H34",
  ":": `${dot(8, 51)}${dot(8, 95)}`,
};

const BARE_I = "M8 46V100";

/** Accents, par caractère Unicode combinant. */
const ACCENTS: Record<string, string> = {
  "\u0301": "M20 30L36 12",
  "\u0300": "M36 30L20 12",
  "\u0302": "M10 30L28 12L46 30",
  "\u0308": `${dot(16, 17)}${dot(40, 17)}`,
  "\u0327": "M28 102C38 106 34 122 20 118",
};

const DEFAULT_WIDTH = 56;

const WIDTHS: Record<string, number> = {
  " ": 30,
  "i": 16,
  "l": 24,
  "f": 38,
  "t": 38,
  "j": 24,
  "r": 36,
  "m": 76,
  "w": 72,
  "'": 16,
  ".": 16,
  ",": 14,
  "!": 16,
  ":": 16,
  "-": 40,
};

const SPACING = 14;

function isCombining(sign: string) {
  return /\p{M}/u.test(sign);
}

const samples = new Map<string, LinePoint[]>();

function sampleOnce(path: string) {
  const sample = samples.get(path) ?? samplePath(path);
  samples.set(path, sample);
  return sample;
}

export function widthOf(sign: string) {
  return WIDTHS[sign] ?? DEFAULT_WIDTH;
}

export function glyphOf(sign: string) {
  return sampleOnce(ACCENTS[sign] ?? GLYPHS[sign]);
}

/** Écrit un texte. Un signe sans dessin laisse un blanc. */
export function spell(text: string) {
  const signs = [...text.toLowerCase().normalize("NFD")];
  const points: LinePoint[] = [];
  let x = 0;
  let letterX = 0;
  let letterWidth = 0;
  for (const [index, sign] of signs.entries()) {
    if (ACCENTS[sign]) {
      points.push(...moveLine(glyphOf(sign), letterX + (letterWidth - DEFAULT_WIDTH) / 2, 0));
    } else if (!isCombining(sign)) {
      letterX = x;
      letterWidth = widthOf(sign);
      x += letterWidth + SPACING;
      const isBare = sign === "i" && Boolean(ACCENTS[signs[index + 1]]);
      if (GLYPHS[sign]) {
        points.push(...moveLine(isBare ? sampleOnce(BARE_I) : glyphOf(sign), letterX, 0));
      }
    }
  }
  return { points, width: Math.max(0, x - SPACING) };
}
