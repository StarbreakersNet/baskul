import { LINE_LENGTH } from "@/utils/line/drawing";
import type { LinePoint } from "@/utils/line/path";
import { clamp, mix } from "@/utils/math";
import { CHAPTER } from "@/utils/story/chapters";
import type { Place } from "@/utils/story/layout";

/** Le début, qui vient du bord de l'écran, et la fin, que tient le curseur. */
const HEAD_LENGTH = 36;
const LEASH_LENGTH = 84;

export const POSE_LENGTH = HEAD_LENGTH + LINE_LENGTH + LEASH_LENGTH;

const OFF_SCREEN = -40;

type Position = [x: number, y: number];

interface PoseContext {
  chapter: number;
  place: Place;
  tip: Position;
  time: number;
  /** Le va-et-vient de la souris du deuxième chapitre */
  nudge: number;
  isReduced: boolean;
}

function bodyOf(shape: LinePoint[], context: PoseContext): LinePoint[] {
  const { chapter, place, tip, time, nudge, isReduced } = context;
  const tipX = (tip[0] - place.x) / place.scale;
  const tipY = (tip[1] - place.y) / place.scale;
  return shape.map(([x, y, pressure], index) => {
    let shapeX = x;
    let shapeY = y;
    if (chapter === CHAPTER.tangle) {
      const reach = (index / (LINE_LENGTH - 1)) ** 5 * 0.55;
      shapeX += (tipX - x) * reach;
      shapeY += (tipY - y) * reach;
    } else if (chapter === CHAPTER.keep && x > 188 && x < 304) {
      shapeX += nudge;
    } else if (chapter === CHAPTER.coffee && y < -78 && !isReduced) {
      shapeX += Math.sin(y * 0.055 + time * 2.6) * 9 * clamp((-78 - y) / 30);
    }
    return [place.x + shapeX * place.scale, place.y + shapeY * place.scale, pressure];
  });
}

function headOf(chapter: number, [startX, startY]: LinePoint): LinePoint[] {
  return Array.from({ length: HEAD_LENGTH }, (_, index) => {
    const amount = index / HEAD_LENGTH;
    if (chapter === CHAPTER.mark) {
      return [startX, startY, 1];
    }
    const wave = chapter === CHAPTER.tangle ? Math.sin((1 - amount) * 7) * 26 * (1 - amount) : 0;
    return [mix(OFF_SCREEN, startX, amount), startY + wave, 1];
  });
}

const CHAPTERS_INSIDE_SCREENS: number[] = [CHAPTER.here, CHAPTER.there, CHAPTER.evening];

function leashOf({ chapter, place, tip }: PoseContext, [endX, endY]: LinePoint): LinePoint[] {
  const [tipX, tipY] = chapter === CHAPTER.mark ? [endX, endY] : tip;
  const isInside = CHAPTERS_INSIDE_SCREENS.includes(chapter);
  const sag =
    chapter === CHAPTER.mark ? 0 : Math.min(90, Math.hypot(tipX - endX, tipY - endY) * 0.35);
  const middleX = isInside ? endX : (endX + tipX) / 2;
  const middleY = isInside
    ? tipY + 30 * place.scale
    : Math.max(endY, tipY) * 0.5 + (endY + tipY) / 4 + sag;
  return Array.from({ length: LEASH_LENGTH }, (_, index) => {
    const amount = (index + 1) / LEASH_LENGTH;
    const rest = 1 - amount;
    return [
      rest * rest * endX + 2 * rest * amount * middleX + amount * amount * tipX,
      rest * rest * endY + 2 * rest * amount * middleY + amount * amount * tipY,
      1,
    ];
  });
}

/** La ligne entière d'un chapitre, en pixels de la scène. */
export function poseOf(shape: LinePoint[], context: PoseContext): LinePoint[] {
  const body = bodyOf(shape, context);
  return [...headOf(context.chapter, body[0]), ...body, ...leashOf(context, body[body.length - 1])];
}

/** Entre deux poses : chaque point part à son tour, en faisant un détour. */
export function mixPoses(
  from: LinePoint[],
  to: LinePoint[],
  amount: number,
  progress: number,
  detour: number
): LinePoint[] {
  return from.map(([fromX, fromY, fromPressure], index) => {
    const [toX, toY, toPressure] = to[index];
    const own = clamp(amount * 1.7 - (index / from.length) * 0.7);
    const eased = own * own * (3 - 2 * own);
    const bow = Math.sin(Math.PI * own) * detour;
    return [
      mix(fromX, toX, eased) + Math.sin(index * 0.045 + progress * 5) * bow,
      mix(fromY, toY, eased) + Math.cos(index * 0.037 + progress * 4) * bow,
      eased < 0.5 ? fromPressure : toPressure,
    ];
  });
}
