<script setup lang="ts">
import type { DrawnLine } from "@/utils/line/drawing";

const { line, color } = defineProps<{ line: DrawnLine; color: string }>();
</script>

<template>
  <g fill="none" :stroke="color" stroke-linejoin="round" stroke-linecap="round">
    <path :d="line.hair" stroke-width="2.25" opacity="0.3" />
    <path :d="line.ink" stroke-width="9" />
  </g>
</template>
