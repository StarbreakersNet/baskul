<script setup lang="ts">
import HCard from "@/components/c/hCard.vue";

const { title } = defineProps<{
  title?: string;
}>();
</script>

<template>
  <h-card class="setting-group" size="small" :title="title">
    <slot />
  </h-card>
</template>

<style lang="scss" scoped>
.setting-group + .setting-group {
  margin-top: 16px;
}
</style>
