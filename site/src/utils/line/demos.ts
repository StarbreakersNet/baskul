import { fitLine, moveLine, type Warp } from "@/utils/line/drawing";
import { samplePath, type LinePoint } from "@/utils/line/path";
import { glyphOf, spell, widthOf } from "@/utils/line/writing";
import { clamp, ease, mix } from "@/utils/math";

const CODE_LENGTH = 6;

export function randomCode() {
  return Array.from({ length: CODE_LENGTH }, () => Math.floor(Math.random() * 10)).join("");
}

export function codeLine(code: string) {
  const digits = [...code].flatMap((digit, index) => {
    const gap = index < CODE_LENGTH / 2 ? 0 : 26;
    return moveLine(glyphOf(digit), index * 84 + gap - 262, -66);
  });
  return fitLine([[-300, 60, 1], ...digits, [300, 60, 0], [312, 60, 1], [330, 60, 1]]);
}

const GOODS_PATHS = [
  "M-110 110H-78V-94Q-78 -110 -62 -110H36L78 -68V110H-78M-42 -54H20M-42 -8H42M-42 38H42M78 110H110",
  "M-150 110H-130V-74Q-130 -94 -110 -94H110Q130 -94 130 -74V110H-130M-130 72L-52 -14L6 52L46 14L130 84M34 -40C34 -66 74 -66 74 -40C74 -14 34 -14 34 -40M130 110H150",
  "M-150 110H-124V-74Q-124 -90 -108 -90H-46L-20 -60H108Q124 -60 124 -44V110H-124M-124 -16H124M124 110H150",
  "M-120 110H-96V6Q-96 -14 -76 -14H76Q96 -14 96 6V110H-96M-54 -14V-52C-54 -124 54 -124 54 -52V-14M-52 43c7 0 7 10 0 10c-7 0-7-10 0-10c7 0 7 10 0 10M-18 43c7 0 7 10 0 10c-7 0-7-10 0-10c7 0 7 10 0 10M18 43c7 0 7 10 0 10c-7 0-7-10 0-10c7 0 7 10 0 10M52 43c7 0 7 10 0 10c-7 0-7-10 0-10c7 0 7 10 0 10M96 110H120",
];

/** Un texte, une image, un dossier, puis un mot de passe : celui-là ne part pas. */
export const GOODS = GOODS_PATHS.map(path => fitLine([...samplePath(path), [180, 110, 1]]));

export const PASSWORD_INDEX = GOODS.length - 1;

export const MAX_MESSAGE_LENGTH = 20;

export function messageLine(message: string) {
  const { points, width } = spell(message);
  const half = Math.max(200, width) / 2;
  const line = fitLine([
    [-half - 40, 100, 1],
    ...moveLine(points, -half, 0),
    [half + 30, 100, 0],
    [half + 34, 100, 1],
  ]);
  return { line, half };
}

/** Emmêle le message, de son début à sa fin, puis le remet en ordre. */
export function cipherWarp(phase: number, time: number, half: number): Warp {
  return ([x, y, pressure], amount) => {
    const mixing = ease(clamp((phase - 1.5 - amount * 0.9) / 0.7));
    const sorting = ease(clamp((phase - 4.7 - amount * 0.9) / 0.7));
    const tangled = mixing * (1 - sorting);
    const angle = amount * Math.PI * 2;
    const radius = 50 + 14 * Math.sin(angle * 5 + time * 1.4);
    const tangledX =
      (2 * amount - 1) * (half + 10) * 0.94 + radius * 1.25 * Math.cos(angle * 31 + time * 1.9);
    const tangledY =
      60 + radius * Math.sin(angle * 37 - time * 1.5) * (0.8 + 0.2 * Math.sin(angle * 3));
    return [mix(x, tangledX, tangled), mix(y, tangledY, tangled), tangled > 0.4 ? 1 : pressure];
  };
}

interface Combo {
  accent: string;
  /** L'accent, tel qu'on le lit sur sa touche */
  accentKey: string;
  letter: string;
}

export const COMBOS: Combo[] = [
  { accent: "\u0302", accentKey: "^", letter: "e" },
  { accent: "\u0308", accentKey: "¨", letter: "i" },
  { accent: "\u0301", accentKey: "´", letter: "e" },
  { accent: "\u0300", accentKey: "`", letter: "a" },
];

const KEY_CENTER = 120;

function keyPath(center: number) {
  const [left, right] = [center - 95, center + 95];
  return (
    `M${left} 95V-75Q${left} -95 ${left + 20} -95H${right - 20}Q${right} -95 ${right} -75` +
    `V75Q${right} 95 ${right - 20} 95H${left + 20}Q${left} 95 ${left} 75`
  );
}

function withoutLift([[x, y], ...rest]: LinePoint[]): LinePoint[] {
  return [[x, y, 1], ...rest];
}

export function keysLine({ accent, letter }: Combo) {
  const letterX = KEY_CENTER - (widthOf(letter) * 1.3) / 2;
  return fitLine([
    [-300, 95, 1],
    ...withoutLift(samplePath(keyPath(-KEY_CENTER))),
    ...moveLine(glyphOf(accent), -KEY_CENTER - 28 * 1.9, -20 * 1.9, 1.9),
    ...samplePath(keyPath(KEY_CENTER)),
    ...moveLine(glyphOf(letter), letterX, -94, 1.3),
    [215, 95, 0],
    [250, 95, 1],
  ]);
}

const ANSWER_SCREEN =
  "M-300 130H-40V96H-170Q-190 96 -190 76V-124Q-190 -144 -170 -144H170Q190 -144 190 -124V76Q190 96 170 96H-40";

export function answerLine({ accent, letter }: Combo) {
  const { points, width } = spell(letter + accent);
  return fitLine([
    ...withoutLift(samplePath(ANSWER_SCREEN)),
    ...moveLine(points, -width * 0.9, -112, 1.8),
    [40, 96, 0],
    [40, 130, 1],
    [250, 130, 1],
  ]);
}
