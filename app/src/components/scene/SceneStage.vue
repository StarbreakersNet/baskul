<script setup lang="ts">
import { useSceneColors } from "@/composables/useSceneColors";

const colors = useSceneColors();
</script>

<template>
  <div class="scene-stage">
    <slot />
  </div>
</template>

<style lang="scss" scoped>
.scene-stage {
  position: relative;
  isolation: isolate;
  overflow: hidden;
  border-radius: 12px;
  background: v-bind("colors.backdrop");

  // La grille de points du fond animé, immobile
  &::before {
    content: "";
    position: absolute;
    inset: 0;
    z-index: -1;
    background: radial-gradient(circle, v-bind("colors.dots") 1px, transparent 1.5px) center / 12px
      12px;
    -webkit-mask-image: radial-gradient(75% 95% at 50% 60%, #000 20%, transparent);
    mask-image: radial-gradient(75% 95% at 50% 60%, #000 20%, transparent);
  }
}
</style>
