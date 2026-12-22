<script setup lang="ts">
import wordmark from "@/assets/wordmark.svg";

const { height = 17 } = defineProps<{
  height?: number;
}>();

const RATIO = 4.05;
const MASK = `url("${wordmark}")`;
</script>

<template>
  <span
    :aria-label="$t('about.baskul')"
    class="brand-name"
    role="img"
    :style="{ width: `${height * RATIO}px`, height: `${height}px` }" />
</template>

<style lang="scss" scoped>
.brand-name {
  display: inline-block;
  flex: none;
  background: currentColor;
  -webkit-mask: v-bind(MASK) left center / contain no-repeat;
  mask: v-bind(MASK) left center / contain no-repeat;
}
</style>
