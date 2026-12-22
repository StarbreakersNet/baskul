<script setup lang="ts">
import { computed, inject, ref } from "vue";
import { useSceneColors } from "@/composables/useSceneColors";
import { PANEL_KEY } from "@/utils/injectionKeys";
import { SOLID_PANEL } from "@/utils/panelStyle";

const colors = useSceneColors();
const panel = inject(PANEL_KEY, ref(SOLID_PANEL));

const isDotted = computed(() => panel.value.opacity === 1);
</script>

<template>
  <div :class="['scene-stage', { 'scene-stage--dotted': isDotted }]">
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
}

// Une grille immobile, quand le fond animé ne se voit pas à travers la carte
.scene-stage--dotted::before {
  content: "";
  position: absolute;
  inset: 0;
  z-index: -1;
  background: radial-gradient(circle, v-bind("colors.dots") 1px, transparent 1.5px) center / 12px
    12px;
  -webkit-mask-image: radial-gradient(75% 95% at 50% 60%, #000 20%, transparent);
  mask-image: radial-gradient(75% 95% at 50% 60%, #000 20%, transparent);
}
</style>
