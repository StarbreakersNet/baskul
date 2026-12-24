import { CHAPTER, CHAPTERS } from "@/utils/story/chapters";

/** La hauteur libre au-dessus du texte d'un chapitre. */
interface Gap {
  top: number;
  bottom: number;
}

export interface StageLayout {
  width: number;
  height: number;
  isSmall: boolean;
  gaps: Gap[];
}

export interface Place {
  x: number;
  y: number;
  scale: number;
}

const MIN_HEIGHT = 60;
const MAX_SCALE = 1.5;
const MAX_MARK_SCALE = 9.5;

/** La scène des pages prérendues, avant de connaître la taille de l'écran. */
export const DEFAULT_LAYOUT: StageLayout = {
  width: 1280,
  height: 760,
  isSmall: false,
  gaps: CHAPTERS.map((_, index) => ({ top: index ? 46 : 92, bottom: index ? 480 : 430 })),
};

export function placeOf(chapter: number, { width, isSmall, gaps }: StageLayout): Place {
  const { size, smallSize } = CHAPTERS[chapter];
  const { top, bottom } = gaps[chapter];
  const [drawingWidth, drawingHeight] = isSmall ? smallSize : size;
  // Sur un petit écran, le clavier est coupé à gauche : le dessin se recentre sur ce qui reste
  const shift = chapter === CHAPTER.keep && isSmall ? (20 * width) / drawingWidth : 0;
  return {
    x: width / 2 + shift,
    y: (top + bottom) / 2,
    scale: Math.min(
      (width * (isSmall ? 0.9 : 0.84)) / drawingWidth,
      Math.max(MIN_HEIGHT, bottom - top) / drawingHeight,
      chapter === CHAPTER.mark ? MAX_MARK_SCALE : MAX_SCALE
    ),
  };
}

export function transformOf(x: number, y: number, scale = 1, rotation = 0) {
  return `translate(${x.toFixed(1)} ${y.toFixed(1)}) rotate(${rotation.toFixed(2)}) scale(${scale.toFixed(4)})`;
}
