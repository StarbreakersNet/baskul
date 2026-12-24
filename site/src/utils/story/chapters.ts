import { CORAL, INK, LAVENDER, LILAC, NIGHT, SUN, VIOLET, WHITE } from "@/utils/colors";
import { fitLine, LINE_LENGTH, moveLine } from "@/utils/line/drawing";
import { samplePath, type LinePoint } from "@/utils/line/path";

export const CHAPTER = {
  tangle: 0,
  keep: 1,
  here: 2,
  there: 3,
  coffee: 4,
  evening: 5,
  mark: 6,
} as const;

type Size = [width: number, height: number];

interface ChapterLook {
  background: string;
  ink: string;
  /** Durée de l'animation du chapitre, en secondes */
  duration: number;
  /** Instant montré quand rien ne bouge */
  still: number;
  /** Place demandée par le dessin, sur un écran large puis sur un petit */
  size: Size;
  smallSize: Size;
}

export const CHAPTERS: ChapterLook[] = [
  {
    background: "#efebff",
    ink: VIOLET,
    duration: 7,
    still: 0,
    size: [500, 340],
    smallSize: [500, 340],
  },
  {
    background: "#ffe0d6",
    ink: VIOLET,
    duration: 6,
    still: 0,
    size: [900, 230],
    smallSize: [690, 250],
  },
  {
    background: "#cbc3ff",
    ink: INK,
    duration: 7,
    still: 5,
    size: [480, 460],
    smallSize: [400, 460],
  },
  {
    background: SUN,
    ink: INK,
    duration: 6.4,
    still: 3,
    size: [760, 460],
    smallSize: [740, 460],
  },
  {
    background: "#ff9f86",
    ink: INK,
    duration: 8,
    still: 0,
    size: [560, 350],
    smallSize: [430, 350],
  },
  {
    background: NIGHT,
    ink: SUN,
    duration: 9,
    still: 2.6,
    size: [960, 330],
    smallSize: [720, 330],
  },
  {
    background: VIOLET,
    ink: WHITE,
    duration: 9,
    still: 0,
    size: [64, 46],
    smallSize: [64, 46],
  },
];

export const LAST_CHAPTER = CHAPTERS.length - 1;

/** Un écran du soir : ses bords, et son haut. Le bas est commun. */
export interface Room {
  left: number;
  right: number;
  top: number;
  color: string;
  lineColor: string;
}

export const ROOM_BOTTOM = 90;

const ROOMS: Room[] = [
  { left: -440, right: -210, top: -70, color: VIOLET, lineColor: WHITE },
  { left: -196, right: 40, top: -150, color: SUN, lineColor: INK },
  { left: 54, right: 204, top: -110, color: CORAL, lineColor: WHITE },
  { left: 218, right: 440, top: -60, color: LILAC, lineColor: INK },
];

const SMALL_ROOMS_SHIFT = 118;

export function roomsOf(isSmall: boolean) {
  return isSmall
    ? ROOMS.slice(0, 3).map(room => ({
        ...room,
        left: room.left + SMALL_ROOMS_SHIFT,
        right: room.right + SMALL_ROOMS_SHIFT,
      }))
    : ROOMS;
}

const DESK =
  "M-460 90H-302H82Q110 90 110 62V-52Q110 -80 82 -80H-302Q-330 -80 -330 -52V62Q-330 90 -302 90H245C205 90 190 62 190 32V-24C190 -60 214 -80 245 -80C276 -80 300 -60 300 -24V32C300 62 285 90 245 90C205 90 190 62 190 32V-24C190 -60 214 -80 245 -80V-28V-80C276 -80 300 -60 300 -24V32C300 62 285 90 245 90H400";
const ONE_SCREEN =
  "M-420 150H-30V100H-135Q-155 100 -155 80V-110Q-155 -130 -135 -130H135Q155 -130 155 -110V80Q155 100 135 100H30V150H0";
const TWO_SCREENS =
  "M-420 150H-225V100H-330Q-350 100 -350 80V-110Q-350 -130 -330 -130H-60Q-40 -130 -40 -110V80Q-40 100 -60 100H-165V150H165V100H60Q40 100 40 80V-110Q40 -130 60 -130H330Q350 -130 350 -110V80Q350 100 330 100H225V150H0";
const COFFEE_CUP =
  "M-420 130H-60C-122 130 -150 60 -150 -50H-84M-84 -84C-112 -114 -56 -138 -84 -172M-20 -172C8 -138 -48 -114 -20 -84M44 -84C16 -114 72 -138 44 -172C72 -138 16 -114 44 -84M44 -50H-84H110M111 -22C196 -40 190 78 92 62M110 -50C110 60 82 130 20 130H-60H230";
const MARK_OUTLINE =
  "M29.6 14.1H11.5C7.4 14.1 4.1 17.4 4.1 21.5V42.5C4.1 46.6 7.4 49.9 11.5 49.9H29.6M33.6 49.9H52.5C56.6 49.9 59.9 46.6 59.9 42.5V21.5C59.9 17.4 56.6 14.1 52.5 14.1H33.6V49.9";

const CORNER = 20;

function roomPath({ left, right, top }: Room) {
  const middle = (left + right) / 2;
  const bottom = ROOM_BOTTOM;
  return (
    `H${middle - CORNER}V${bottom}H${left + CORNER}Q${left} ${bottom} ${left} ${bottom - CORNER}` +
    `V${top + CORNER}Q${left} ${top} ${left + CORNER} ${top}H${right - CORNER}` +
    `Q${right} ${top} ${right} ${top + CORNER}V${bottom - CORNER}` +
    `Q${right} ${bottom} ${right - CORNER} ${bottom}H${middle + CORNER}V140`
  );
}

function roomsPath(rooms: Room[]) {
  const lastRight = rooms[rooms.length - 1].right;
  return `M-480 140${rooms.map(roomPath).join("")}H${lastRight + 30}H${rooms[1].right + 7}`;
}

/** Ce que la ligne dessine à chaque chapitre. La pelote du premier bouge sans cesse : voir tangleAt. */
export function shapesOf(rooms: Room[]): Record<number, LinePoint[]> {
  return {
    [CHAPTER.keep]: fitLine(samplePath(DESK)),
    [CHAPTER.here]: fitLine(samplePath(ONE_SCREEN)),
    [CHAPTER.there]: fitLine(samplePath(TWO_SCREENS)),
    [CHAPTER.coffee]: fitLine(samplePath(COFFEE_CUP)),
    [CHAPTER.evening]: fitLine(samplePath(roomsPath(rooms))),
    [CHAPTER.mark]: fitLine(moveLine(samplePath(MARK_OUTLINE, 0.5), -32, -32)),
  };
}

export function tangleAt(time: number): LinePoint[] {
  return Array.from({ length: LINE_LENGTH }, (_, index) => {
    const angle = (index / (LINE_LENGTH - 1)) * Math.PI * 2;
    return [
      -122 * Math.cos(angle * 2.5 + Math.sin(time * 0.2) * 0.3) -
        (78 + 26 * Math.sin(angle * 3 + time * 0.3)) * Math.cos(angle * 15 + time * 0.12),
      74 * Math.sin(angle * 3.5 + time * 0.13) +
        (66 + 22 * Math.cos(angle * 2 + time * 0.24)) * Math.sin(angle * 15.5 + time * 0.1),
      1,
    ];
  });
}

export const FILL_COLORS = { tangle: LAVENDER, coffee: "#7a3b2e", darkScreen: "#2a1a78" };
