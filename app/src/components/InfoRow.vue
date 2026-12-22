<script setup lang="ts">
import { useThemeVars } from "naive-ui";
import HText from "@/components/c/hText.vue";

const { label } = defineProps<{
  label: string;
}>();

const themeVars = useThemeVars();
</script>

<template>
  <div class="info-row">
    <h-text depth="3">{{ label }}</h-text>
    <span class="info-row-value"><slot /></span>
  </div>
</template>

<style lang="scss" scoped>
.info-row {
  display: flex;
  gap: 12px;
  align-items: center;
  justify-content: space-between;
  min-height: 38px;

  & + & {
    border-top: 1px solid v-bind("themeVars.dividerColor");
  }
}

.info-row-value {
  display: flex;
  gap: 8px;
  align-items: center;
  min-width: 0;
  text-align: right;
}
</style>
