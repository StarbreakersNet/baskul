<script setup lang="ts">
import { useTemplateRef } from "vue";
import { useFirstView } from "@/composables/useFirstView";

const { path } = defineProps<{
  /** Tracé du dessin, dans un carré de 92 */
  path: string;
  title: string;
  text: string;
}>();

const itemRef = useTemplateRef("itemRef");
const isSeen = useFirstView(itemRef, 0.6);
</script>

<template>
  <li ref="itemRef">
    <svg class="daily-item-drawing" viewBox="0 0 92 92" aria-hidden="true">
      <path
        class="daily-item-line"
        :class="{ 'daily-item-line--drawn': isSeen }"
        pathLength="1"
        :d="path" />
    </svg>
    <h3 class="daily-item-title">{{ title }}</h3>
    <p class="daily-item-text">{{ text }}</p>
  </li>
</template>

<style lang="scss" scoped>
@use "@/assets/mixins";
@use "@/assets/variables";

.daily-item-drawing {
  display: block;
  width: 92px;
  height: 92px;
  overflow: visible;
}

.daily-item-line {
  @include mixins.self-drawing(1.6s);

  stroke: variables.$violet;
}

.daily-item-line--drawn {
  stroke-dashoffset: 0;
}

.daily-item-title {
  margin-top: 16px;
}

.daily-item-text {
  margin-top: 8px;
  font-size: 17px;
}
</style>
