import { clamp, ease, mix } from "@/utils/math";
import { CHAPTER, CHAPTERS, ROOM_BOTTOM, type Room } from "@/utils/story/chapters";

type Position = [x: number, y: number];

function figureEight(amount: number, center: Position, size: Position): Position {
  const angle = amount * Math.PI * 2;
  return [center[0] + size[0] * Math.sin(angle), center[1] + size[1] * Math.sin(angle * 2)];
}

/** Il passe sur l'écran d'à côté, y travaille, puis revient. */
function crossingAt(phase: number): Position {
  let amount = 0;
  if (phase >= 0.7 && phase < 2.1) {
    amount = ease((phase - 0.7) / 1.4);
  } else if (phase >= 2.1) {
    amount = 1 - ease(clamp((phase - 3.9) / 1.4));
  }
  const work = Math.sin(clamp((phase - 2) / 1.9) * Math.PI);
  return [mix(-215, 215, amount) + work * 44, mix(-10, -34, amount) + work * 46];
}

function middleOf({ left, right, top }: Room): Position {
  return [(left + right) / 2, (top + ROOM_BOTTOM) / 2 + 18];
}

/** Il va jusqu'au dernier écran, puis revient au premier. */
function roundAt(amount: number, rooms: Room[]): Position {
  const last = rooms.length - 1;
  const travelled = (amount < 0.5 ? amount * 2 : 2 - amount * 2) * last;
  const index = Math.min(last - 1, Math.floor(travelled));
  const step = ease(clamp((travelled - index - 0.25) / 0.5));
  const [fromX, fromY] = middleOf(rooms[index]);
  const [toX, toY] = middleOf(rooms[index + 1]);
  return [mix(fromX, toX, step), mix(fromY, toY, step) - Math.sin(step * Math.PI) * 8];
}

/** Où va le curseur, dans le repère du dessin. */
export function cursorAt(chapter: number, phase: number, nudge: number, rooms: Room[]): Position {
  const amount = phase / CHAPTERS[chapter].duration;
  switch (chapter) {
    case CHAPTER.tangle:
      return figureEight(amount, [300, -20], [70, 95]);
    case CHAPTER.keep:
      return [410 + nudge * 1.4, 40 + Math.abs(nudge) * 0.8];
    case CHAPTER.here:
      return figureEight(amount, [66, -10], [42, 44]);
    case CHAPTER.there:
      return crossingAt(phase);
    case CHAPTER.coffee:
      return [250 + Math.sin(amount * Math.PI * 2) * 5, 96];
    case CHAPTER.evening:
      return roundAt(amount, rooms);
    default:
      return [-10.1, -9.3];
  }
}
