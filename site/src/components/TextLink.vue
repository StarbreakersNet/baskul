<script setup lang="ts">
const { href } = defineProps<{ href: string }>();
</script>

<template>
  <a class="text-link" :href="href"><slot /></a>
</template>

<style lang="scss" scoped>
@use "@/assets/variables";

.text-link {
  padding: 1px 2px;
  background: linear-gradient(variables.$coral, variables.$coral) 0 100% / 100% 3px no-repeat;
  box-decoration-break: clone;
  font-weight: 650;
  text-decoration: none;
  transition: background-size 0.3s;

  &:hover {
    background-size: 100% 100%;
  }
}
</style>
