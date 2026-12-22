<script setup lang="ts">
import { NLog, type LogInst, type LogProps } from "naive-ui";
import { useTemplateRef } from "vue";

defineOptions({ inheritAttrs: false });

const { isFilled = false } = defineProps<Props>();

interface Props extends /* @vue-ignore */ LogProps {
  /** Le journal prend la place restante de son parent en colonne, au lieu de `rows` lignes */
  isFilled?: boolean;
}

const logRef = useTemplateRef<LogInst>("logRef");

function scrollToBottom() {
  logRef.value?.scrollTo({ position: "bottom", silent: true });
}

defineExpose({ scrollToBottom });
</script>

<template>
  <n-log ref="logRef" v-bind="$attrs" :class="{ 'h-log--filled': isFilled }" />
</template>

<style lang="scss" scoped>
.h-log--filled {
  flex: 1;
  min-height: 0;
  // NLog écrit sa hauteur (`rows`) dans l'attribut style
  height: auto !important;
}
</style>
