import { computed } from "vue";
import { useThemeVars } from "naive-ui";
import { isDarkColor, withAlpha } from "@/utils/color";
import { MARK_DEEP, MARK_LIGHT } from "@/utils/naiveTheme";

/** Couleurs des scènes (écrans, bords, curseur), déduites du thème et du dégradé du logo */
export function useSceneColors() {
  const themeVars = useThemeVars();

  return computed(() => {
    const { primaryColor, cardColor, textColor1, textColor2, textColor3, bodyColor } =
      themeVars.value;
    const isDark = isDarkColor(bodyColor);
    return {
      accent: primaryColor,
      frame: `linear-gradient(135deg, ${MARK_LIGHT}, ${MARK_DEEP})`,
      lit: `linear-gradient(150deg, ${isDark ? "#8c7dff" : "#8d7fff"}, ${MARK_DEEP})`,
      onLit: "#ffffff",
      onLitSoft: "rgba(255, 255, 255, 0.78)",
      glass: isDark ? withAlpha(bodyColor, 0.72) : withAlpha(cardColor, 0.86),
      backdrop: isDark
        ? `linear-gradient(180deg, ${withAlpha(primaryColor, 0.03)}, ${withAlpha(primaryColor, 0.13)})`
        : `linear-gradient(180deg, ${withAlpha(primaryColor, 0.03)}, ${withAlpha(primaryColor, 0.12)})`,
      halo: withAlpha(primaryColor, isDark ? 0.42 : 0.34),
      dots: withAlpha(primaryColor, isDark ? 0.26 : 0.28),
      line: withAlpha(primaryColor, isDark ? 0.32 : 0.36),
      tint: withAlpha(primaryColor, isDark ? 0.16 : 0.1),
      surface: cardColor,
      ink: textColor1,
      text: textColor2,
      muted: textColor3,
    };
  });
}
