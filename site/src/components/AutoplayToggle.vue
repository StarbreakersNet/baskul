<script setup lang="ts">
import { computed } from "vue";
import { useSite } from "@/composables/useSite";

const isPlaying = defineModel<boolean>({ required: true });
const { elapsed } = defineProps<{
  /** Part de la boucle déjà passée, de 0 à 1 */
  elapsed: number;
}>();

const { text } = useSite();

const label = computed(() => (isPlaying.value ? text.controls.pause : text.controls.play));

function toggle() {
  isPlaying.value = !isPlaying.value;
}
</script>

<template>
  <button
    type="button"
    class="autoplay-toggle"
    :aria-label="label"
    :title="label"
    @click="toggle()">
    <svg class="autoplay-toggle-drawing" viewBox="0 0 52 52" aria-hidden="true">
      <circle class="autoplay-toggle-track" cx="26" cy="26" r="24" />
      <circle
        class="autoplay-toggle-ring"
        :stroke-dashoffset="isPlaying ? 1 - elapsed : 1"
        cx="26"
        cy="26"
        r="24"
        pathLength="1" />
      <path
        class="autoplay-toggle-icon"
        :class="{ 'autoplay-toggle-icon--on': isPlaying }"
        d="M19 18h5v16h-5zM28 18h5v16h-5z" />
      <path
        class="autoplay-toggle-icon"
        :class="{ 'autoplay-toggle-icon--on': !isPlaying }"
        d="M21 17l14 9-14 9z" />
    </svg>
  </button>
</template>

<style lang="scss" scoped>
.autoplay-toggle {
  flex: none;
  width: 52px;
  height: 52px;
  padding: 0;
  border: 0;
  border-radius: 50%;
  background: none;
  transition: background 0.25s;

  &:hover {
    background: color-mix(in srgb, currentcolor 12%, transparent);
  }

  &:focus-visible {
    border-radius: 50%;
  }
}

.autoplay-toggle-drawing {
  display: block;
}

.autoplay-toggle-track,
.autoplay-toggle-ring {
  fill: none;
  stroke: currentcolor;
  stroke-width: 3;
}

.autoplay-toggle-track {
  opacity: 0.28;
}

.autoplay-toggle-ring {
  stroke-dasharray: 1;
  transform: rotate(-90deg);
  transform-origin: center;
}

.autoplay-toggle-icon {
  fill: currentcolor;
  opacity: 0;
  transform: scale(0.4);
  transform-origin: center;
  transition:
    opacity 0.2s,
    transform 0.3s;
}

.autoplay-toggle-icon--on {
  opacity: 1;
  transform: none;
}
</style>
