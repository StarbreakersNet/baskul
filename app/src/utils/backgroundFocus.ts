import type { Dot, DotInput } from "@/utils/backgroundPatterns";
import { smooth } from "@/utils/backgroundPatterns";

export interface Point {
  x: number;
  y: number;
}

/** Le centre de la lueur du fond : l'écran qui a le clavier et la souris */
export interface BackgroundFocus extends Point {
  /** De 0 à 1 : la lueur s'avive pendant une bascule, puis retombe */
  heat: number;
}

export interface LitDot extends Dot {
  /** Force de la nappe de couleur sous le point, de 0 à 1 */
  glow: number;
}

/** Rayon de la lueur (px) */
const REACH = 280;
/** Ce qui reste du motif loin de la lueur */
const FAR_STRENGTH = 0.12;
const GLIDE_SPEED = 3.2;
const HEAT_SPEED = 5;
/** Distance restante à partir de laquelle la lueur est la plus vive (px) */
const HOT_DISTANCE = 160;

export function moveFocus(focus: BackgroundFocus, target: Point, seconds: number): BackgroundFocus {
  const share = 1 - Math.exp(-seconds * GLIDE_SPEED);
  const distance = Math.hypot(target.x - focus.x, target.y - focus.y);
  const heat = Math.min(1, distance / HOT_DISTANCE);
  return {
    x: focus.x + (target.x - focus.x) * share,
    y: focus.y + (target.y - focus.y) * share,
    heat: focus.heat + (heat - focus.heat) * (1 - Math.exp(-seconds * HEAT_SPEED)),
  };
}

/** Le point du motif, avivé près de la lueur et estompé loin d'elle ; `focus` part du centre de la fenêtre */
export function lightDot(dot: Dot, { x, y }: DotInput, focus: BackgroundFocus): LitDot {
  const dx = x - focus.x;
  const dy = (y - focus.y) * 1.15;
  const near = Math.exp(-(dx * dx + dy * dy) / (2 * REACH * REACH));
  const strength = FAR_STRENGTH + (1 - FAR_STRENGTH) * near;
  const crest = smooth(0.16, 0.78, dot.alpha);
  return {
    size: 0.05 + (dot.size - 0.05) * strength + near * 0.045 * (1 + focus.heat),
    tone: dot.tone * 0.55 + (1 - near) * 0.45,
    alpha: Math.min(1, dot.alpha * strength + near * (0.22 + focus.heat * 0.25)) * 0.85,
    glow: Math.min(
      1,
      near * (0.72 + 0.28 * crest) * (1 + focus.heat * 0.35) + crest * FAR_STRENGTH
    ),
  };
}
