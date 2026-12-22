import type { LayoutMachine } from "@/types/Config";
import type { DeskEdge, DeskMachine } from "@/types/Scene";

type Cell = Pick<LayoutMachine, "x" | "y">;

export interface DeskBounds {
  x0: number;
  y0: number;
  columns: number;
  rows: number;
}

export function deskBounds(cells: Cell[]): DeskBounds {
  const xs = cells.map(cell => cell.x);
  const ys = cells.map(cell => cell.y);
  const x0 = Math.min(...xs);
  const y0 = Math.min(...ys);
  return { x0, y0, columns: Math.max(...xs) - x0 + 1, rows: Math.max(...ys) - y0 + 1 };
}

export function deskEdges(machines: DeskMachine[]): DeskEdge[] {
  const { x0, y0 } = deskBounds(machines);
  return machines.flatMap(machine =>
    machines
      .filter(
        other =>
          (other.x === machine.x + 1 && other.y === machine.y) ||
          (other.x === machine.x && other.y === machine.y + 1)
      )
      .map(other => {
        const isVertical = other.y === machine.y;
        return {
          key: `${machine.key}|${other.key}`,
          x: machine.x - x0 + (isVertical ? 1 : 0.5),
          y: machine.y - y0 + (isVertical ? 0.5 : 1),
          isVertical,
          isOpen: machine.isOnline && other.isOnline,
        };
      })
  );
}

/** La grille, complétée par les machines connectées qui n'y ont pas encore de place : à droite de la principale */
export function placeAll(machines: LayoutMachine[], connected: string[]): LayoutMachine[] {
  return connected
    .filter(name => !machines.some(machine => machine.name === name))
    .reduce((placed, name) => {
      const right = Math.max(0, ...placed.filter(cell => cell.y === 0).map(cell => cell.x));
      return [...placed, { name, x: right + 1, y: 0 }];
    }, machines);
}
