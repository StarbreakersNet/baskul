import type { LayoutMachine } from "@/types/Config";

/** Une machine sur le bureau dessiné : même grille que `layout.machines`, principale en 0, 0 */
export interface DeskMachine extends Pick<LayoutMachine, "name" | "x" | "y"> {
  key: string;
  detail: string;
  os?: string;
  isOnline: boolean;
  /** Cible de `switchTo` ; `null` là où sont déjà le clavier et la souris, ou hors ligne */
  target: string | null;
}

/** Bord commun à deux machines voisines */
export interface DeskEdge {
  key: string;
  /** Milieu du bord, en cases depuis le coin en haut à gauche du bureau */
  x: number;
  y: number;
  isVertical: boolean;
  /** Les deux machines sont en ligne : le curseur peut passer */
  isOpen: boolean;
}
