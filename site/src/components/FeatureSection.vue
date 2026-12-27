<script setup lang="ts">
import { useTemplateRef } from "vue";
import { useThreadStop, type ThreadSide } from "@/composables/useThread";

const { threadSide = "left" } = defineProps<{
  /** De quel côté passe la ligne qui descend la page */
  threadSide?: ThreadSide;
}>();

const sectionRef = useTemplateRef("sectionRef");
useThreadStop(sectionRef, threadSide);
</script>

<template>
  <section ref="sectionRef" class="feature-section">
    <div class="feature-section-content"><slot /></div>
  </section>
</template>

<style lang="scss" scoped>
@use "@/assets/mixins";
@use "@/assets/variables";

.feature-section {
  position: relative;
  padding-block: variables.$section-gap;
}

.feature-section-content {
  @include mixins.page;
}
</style>
