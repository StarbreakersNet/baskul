<script setup lang="ts">
import { PROJECT_SCENES } from "@/utils/projectScenes";

const { scene } = defineProps<{
  /** Le dessin affiché, aucun s'il est absent */
  scene?: number;
}>();
</script>

<template>
  <svg class="project-story-drawing" viewBox="0 0 520 250" aria-hidden="true">
    <g
      v-for="({ line, fills }, index) in PROJECT_SCENES"
      :key="line"
      class="project-story-drawing-scene"
      :class="{ 'project-story-drawing-scene--on': index === scene }">
      <rect v-for="fill in fills" :key="fill.x" class="project-story-drawing-fill" v-bind="fill" />
      <path class="project-story-drawing-line" pathLength="1" :d="line" />
    </g>
  </svg>
</template>

<style lang="scss" scoped>
@use "@/assets/mixins";
@use "@/assets/variables";

.project-story-drawing {
  @include mixins.drawing;
}

.project-story-drawing-scene {
  opacity: 0;
  transition: opacity 0.25s;
}

.project-story-drawing-fill {
  opacity: 0;
  transition: opacity 0.3s;
}

.project-story-drawing-line {
  @include mixins.self-drawing(1.7s);

  stroke: variables.$ink;
}

// La ligne ne s'efface qu'une fois le dessin devenu invisible
.project-story-drawing-scene:not(.project-story-drawing-scene--on) .project-story-drawing-line {
  transition: stroke-dashoffset 0s 0.25s;
}

.project-story-drawing-scene--on {
  opacity: 1;

  .project-story-drawing-line {
    stroke-dashoffset: 0;
  }

  .project-story-drawing-fill {
    opacity: 1;
    transition: opacity 0.7s 0.8s;
  }
}
</style>
