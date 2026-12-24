<script setup lang="ts">
import FeatureSection from "@/components/FeatureSection.vue";
import ScreenGrid from "@/components/ScreenGrid.vue";
import { useSite } from "@/composables/useSite";

const { text } = useSite();
</script>

<template>
  <feature-section id="placement">
    <div class="placement-section-heading">
      <h2>{{ text.placement.title }}</h2>
      <p>{{ text.placement.text }}</p>
    </div>
    <screen-grid class="placement-section-grid" />
  </feature-section>
</template>

<style lang="scss" scoped>
@use "@/assets/mixins";

.placement-section-heading {
  @include mixins.columns;

  align-items: end;
}

.placement-section-grid {
  margin-top: 34px;
}
</style>
