<script setup lang="ts">
import { inject, ref } from "vue";
import { NCard, type CardProps, type CardSlots } from "naive-ui";
import { PANEL_KEY } from "@/utils/injectionKeys";
import { SOLID_PANEL } from "@/utils/panelStyle";

defineOptions({ inheritAttrs: false });

const { isFilled = false } = defineProps<Props>();

defineSlots<CardSlots>();

const panel = inject(PANEL_KEY, ref(SOLID_PANEL));

interface Props extends /* @vue-ignore */ CardProps {
  /** La carte prend la hauteur de son parent, son contenu se partage la place entre titre et pied */
  isFilled?: boolean;
}
</script>

<template>
  <n-card v-bind="$attrs" :class="['h-card', { 'h-card--filled': isFilled }]">
    <template v-for="(_, name) in $slots" #[name]="slotProps">
      <slot :name="name as keyof CardSlots" v-bind="slotProps ?? {}" />
    </template>
  </n-card>
</template>

<style lang="scss" scoped>
.h-card {
  box-shadow: v-bind("panel.shadow");
  -webkit-backdrop-filter: v-bind("panel.backdrop");
  backdrop-filter: v-bind("panel.backdrop");
}

.h-card--filled {
  height: 100%;

  :deep(> .n-card-content) {
    display: flex;
    flex-direction: column;
    min-height: 0;
  }
}
</style>
