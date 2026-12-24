<script setup lang="ts">
const { labels, current } = defineProps<{
  /** Tous les libellés possibles : la place est celle du plus long */
  labels: string[];
  current: number;
}>();
</script>

<template>
  <span class="swap-label">
    <span
      v-for="(label, index) in labels"
      :key="label"
      class="swap-label-text"
      :class="{
        'swap-label-text--above': index < current,
        'swap-label-text--below': index > current,
      }">
      {{ label }}
    </span>
  </span>
</template>

<style lang="scss" scoped>
.swap-label {
  display: inline-grid;
  overflow: hidden;
  text-align: center;
}

.swap-label-text {
  grid-area: 1 / 1;
  transition:
    transform 0.45s cubic-bezier(0.3, 0.9, 0.3, 1),
    opacity 0.3s,
    visibility 0.45s;
}

.swap-label-text--above,
.swap-label-text--below {
  visibility: hidden;
  opacity: 0;
}

.swap-label-text--above {
  transform: translateY(-100%);
}

.swap-label-text--below {
  transform: translateY(100%);
}
</style>
