<script setup lang="ts">
import HText from "@/components/c/hText.vue";
import type { Fact } from "@/types/Fact";

const { facts } = defineProps<{
  facts: Fact[];
}>();
</script>

<template>
  <transition-group class="fact-strip" name="fade" tag="div">
    <span v-for="fact in facts" :key="fact.key" class="fact-strip-item">
      <h-text class="fact-strip-value" strong>{{ fact.value }}</h-text>
      <h-text class="small-text" depth="3">{{ fact.label }}</h-text>
    </span>
  </transition-group>
</template>

<style lang="scss" scoped>
.fact-strip {
  display: flex;
  flex-wrap: wrap;
  gap: 6px 26px;
}

.fact-strip-item {
  display: inline-flex;
  gap: 6px;
  align-items: baseline;
  white-space: nowrap;
}

.fact-strip-value {
  font-size: 16px;
  font-variant-numeric: tabular-nums;
}
</style>
