import type { WindowButton, WindowButtons } from "@/types/WindowButton";

export const DEFAULT_LAYOUT = ":minimize,maximize,close";

const KNOWN: readonly string[] = ["minimize", "maximize", "close"] satisfies WindowButton[];

function parseSide(side = "") {
  return side
    .split(",")
    .map(name => name.trim())
    .filter((name): name is WindowButton => KNOWN.includes(name));
}

/** Réglage de GTK : les boutons de gauche, ":", ceux de droite, comme "close:minimize,maximize" */
export function parseButtonLayout(layout: string): WindowButtons {
  const [left, right] = layout.split(":");
  return { left: parseSide(left), right: parseSide(right) };
}
