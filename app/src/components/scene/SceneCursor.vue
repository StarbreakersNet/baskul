<script setup lang="ts">
import { useSceneColors } from "@/composables/useSceneColors";

const { size = 26 } = defineProps<{
  size?: number;
}>();

const colors = useSceneColors();
</script>

<template>
  <svg aria-hidden="true" class="scene-cursor" :height="size" viewBox="-2 -2 24 24" :width="size">
    <path
      d="M1.5.4 19.2 7.3C20.4 7.8 20.35 9.5 19.1 9.9L12.3 12.3 9.9 19.1C9.5 20.35 7.8 20.4 7.3 19.2L.4 1.5C.12.75.75.12 1.5.4Z" />
  </svg>
</template>

<style lang="scss" scoped>
.scene-cursor {
  display: block;
  fill: #fff;
  stroke: v-bind("colors.accent");
  stroke-width: 1.4;
  paint-order: stroke;
  filter: drop-shadow(0 2px 5px rgba(20, 12, 70, 0.4));
}
</style>
