<script setup lang="ts">
import { useSceneColors } from "@/composables/useSceneColors";

const {
  isLit = false,
  isOffline = false,
  fill,
} = defineProps<{
  /** Le clavier et la souris y sont */
  isLit?: boolean;
  isOffline?: boolean;
  /** De 0 à 1 : l'écran se remplit de gauche à droite */
  fill?: number;
}>();

const colors = useSceneColors();
</script>

<template>
  <span
    :class="[
      'scene-screen',
      { 'scene-screen--lit': isLit, 'scene-screen--offline': isOffline && !isLit },
    ]">
    <span
      v-if="fill !== undefined"
      class="scene-screen-fill"
      :style="{ transform: `scaleX(${fill})` }" />
    <span class="scene-screen-content"><slot /></span>
  </span>
</template>

<style lang="scss" scoped>
// Écran quitté en contour, écran actif plein : les deux moitiés du logo
.scene-screen {
  position: relative;
  display: block;
  box-sizing: border-box;
  overflow: hidden;
  border-radius: 12px;
  background: v-bind("colors.glass");
  color: v-bind("colors.ink");
  transition: color 0.3s ease;

  &::before,
  &::after {
    content: "";
    position: absolute;
    inset: 0;
    border-radius: inherit;
    pointer-events: none;
    transition: opacity 0.4s ease;
  }

  &::before {
    background: v-bind("colors.lit");
    opacity: 0;
  }

  &::after {
    padding: 2px;
    background: v-bind("colors.frame");
    -webkit-mask:
      linear-gradient(#000 0 0) content-box,
      linear-gradient(#000 0 0);
    -webkit-mask-composite: xor;
    mask:
      linear-gradient(#000 0 0) content-box exclude,
      linear-gradient(#000 0 0);
    opacity: 0.6;
  }
}

.scene-screen--lit {
  color: v-bind("colors.onLit");

  &::before {
    opacity: 1;
  }

  &::after {
    opacity: 0;
  }
}

.scene-screen--offline {
  border: 1.5px dashed v-bind("colors.line");
  background: transparent;
  color: v-bind("colors.muted");

  &::after {
    opacity: 0;
  }
}

.scene-screen-fill {
  position: absolute;
  inset: 0;
  background: v-bind("colors.lit");
  transform-origin: left;
  transition: transform 0.5s ease;
}

.scene-screen-content {
  position: absolute;
  inset: 0;
  z-index: 1;
}

@media (prefers-reduced-motion: reduce) {
  .scene-screen,
  .scene-screen::before,
  .scene-screen::after,
  .scene-screen-fill {
    transition: none;
  }
}
</style>
