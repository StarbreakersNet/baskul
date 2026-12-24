<script setup lang="ts">
import { INK, WHITE } from "@/utils/colors";
import { POINTER_PATH } from "@/utils/line/pointer";

const {
  x,
  y,
  size = 2.3,
} = defineProps<{
  x: number;
  y: number;
  size?: number;
}>();
</script>

<template>
  <path
    :d="POINTER_PATH"
    :fill="WHITE"
    :stroke="INK"
    stroke-width="1.8"
    stroke-linejoin="round"
    paint-order="stroke"
    :transform="`translate(${x.toFixed(1)} ${y.toFixed(1)}) scale(${size})`" />
</template>
