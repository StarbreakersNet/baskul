import { clamp } from "@/utils/math";

export type Cell = [column: number, row: number];

export const CELL_WIDTH = 224;
export const CELL_HEIGHT = 250;

export interface GridSize {
  columns: number;
  rows: number;
}

export const WIDE_GRID: GridSize = { columns: 5, rows: 2 };
export const NARROW_GRID: GridSize = { columns: 3, rows: 3 };

export const WIDE_CELLS: Cell[] = [
  [1, 0],
  [2, 0],
  [3, 1],
  [1, 1],
];
export const NARROW_CELLS: Cell[] = [
  [0, 0],
  [1, 0],
  [2, 1],
  [0, 1],
];

/** Un écran est posé au milieu de sa case, son nom en dessous. */
export function centerOf([column, row]: Cell): [x: number, y: number] {
  return [(column + 0.5) * CELL_WIDTH, row * CELL_HEIGHT + 110];
}

export function cellsOf({ columns, rows }: GridSize): Cell[] {
  return Array.from({ length: columns * rows }, (_, index) => [
    index % columns,
    Math.floor(index / columns),
  ]);
}

export function cellAt(x: number, y: number, { columns, rows }: GridSize): Cell {
  return [
    clamp(Math.floor(x / CELL_WIDTH), 0, columns - 1),
    clamp(Math.floor(y / CELL_HEIGHT), 0, rows - 1),
  ];
}

export function areNeighbors([columnA, rowA]: Cell, [columnB, rowB]: Cell) {
  return Math.abs(columnA - columnB) + Math.abs(rowA - rowB) === 1;
}

/** Les bords communs, là où le curseur passe. Un écran tenu à la main n'en a pas. */
export function bridgesOf(cells: Cell[], heldIndex: number) {
  const placed = cells.filter((_, index) => index !== heldIndex);
  return placed.flatMap((cell, index) =>
    placed
      .slice(index + 1)
      .filter(other => areNeighbors(cell, other))
      .map(other => ({
        x: ((cell[0] + other[0] + 1) * CELL_WIDTH) / 2,
        y: ((cell[1] + other[1] + 1) * CELL_HEIGHT) / 2,
        isVertical: cell[1] === other[1],
      }))
  );
}

/** Pose un écran sur une case ; celui qui s'y trouvait prend sa place. */
export function moveScreen(cells: Cell[], index: number, target: Cell): Cell[] {
  const [targetColumn, targetRow] = target;
  return cells.map((cell, rank) => {
    if (rank === index) {
      return target;
    }
    const isTaken = cell[0] === targetColumn && cell[1] === targetRow;
    return isTaken ? cells[index] : cell;
  });
}
