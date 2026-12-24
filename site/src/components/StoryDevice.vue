<script setup lang="ts">
import { CORAL, INK, WHITE } from "@/utils/colors";

const {
  isMouse,
  outline,
  pressedKey = -1,
} = defineProps<{
  isMouse: boolean;
  /** Opacité du contour : la ligne le remplace quand elle dessine l'appareil */
  outline: number;
  pressedKey?: number;
}>();

const LETTER_KEYS = Array.from({ length: 16 }, (_, index) => ({
  x: -76 + (index % 8) * 19.5,
  y: -22 + Math.floor(index / 8) * 17,
}));
const SPACE_KEY = LETTER_KEYS.length;

function keyColor(index: number) {
  return index === pressedKey ? CORAL : INK;
}
</script>

<template>
  <g v-if="isMouse" :stroke="INK" :stroke-opacity="outline" stroke-width="5">
    <rect x="-24" y="-36" width="48" height="72" rx="24" :fill="WHITE" />
    <path d="M0 -36V-8" stroke-linecap="round" />
  </g>
  <g v-else>
    <rect
      x="-92"
      y="-36"
      width="184"
      height="72"
      rx="14"
      :fill="WHITE"
      :stroke="INK"
      :stroke-opacity="outline"
      stroke-width="5" />
    <rect
      v-for="(key, index) in LETTER_KEYS"
      :key="index"
      :x="key.x"
      :y="key.y"
      width="13"
      height="11"
      rx="3"
      :fill="keyColor(index)" />
    <rect x="-44" y="13" width="88" height="11" rx="4" :fill="keyColor(SPACE_KEY)" />
  </g>
</template>
