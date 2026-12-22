import { withAlpha } from "@/utils/color";

/** Matière des cartes, du menu et de la barre du haut */
export interface PanelStyle {
  /** De 0 à 1 */
  opacity: number;
  /** Valeur de `backdrop-filter` */
  backdrop: string;
  shadow: string;
}

export const SOLID_PANEL: PanelStyle = { opacity: 1, backdrop: "none", shadow: "none" };

/** Verre dépoli : le fond animé se devine à travers, flouté */
export function glassPanel(isDark: boolean, opacity: number, blur: number): PanelStyle {
  const edge = withAlpha("#ffffff", isDark ? 0.07 : 0.9);
  const shade = isDark ? withAlpha("#000000", 0.7) : withAlpha("#3c28a0", 0.35);
  return {
    opacity,
    backdrop: `blur(${blur}px) saturate(1.35)`,
    shadow: `inset 0 1px 0 ${edge}, 0 12px 32px -18px ${shade}`,
  };
}
