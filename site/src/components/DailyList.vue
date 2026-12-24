<script setup lang="ts">
import DailyItem from "@/components/DailyItem.vue";
import FeatureSection from "@/components/FeatureSection.vue";
import { useSite } from "@/composables/useSite";

/** Bulle d'arrivée, œil ouvert, souris, flèche de mise à jour */
const PATHS = [
  "M20 14H72Q84 14 84 26V48Q84 60 72 60H44L28 78V60H20Q8 60 8 48V26Q8 14 20 14Z",
  "M6 48C24 16 68 16 86 48C68 80 24 80 6 48C24 16 46 24 46 34C28 34 28 62 46 62C64 62 64 34 46 34",
  "M46 40V22M46 8C64 8 72 20 72 36V56C72 74 62 84 46 84C30 84 20 74 20 56V36C20 20 28 8 46 8",
  "M78 34A34 34 0 1 0 80 52M80 14V34H60",
];

const { text } = useSite();
</script>

<template>
  <feature-section class="daily-list">
    <h2>{{ text.daily.title }}</h2>
    <ul class="daily-list-items">
      <daily-item
        v-for="(item, index) in text.daily.items"
        :key="item.title"
        :path="PATHS[index]"
        :title="item.title"
        :text="item.text" />
    </ul>
  </feature-section>
</template>

<style lang="scss" scoped>
@use "@/assets/variables";

.daily-list {
  padding-bottom: clamp(100px, 16vh, 160px);
}

.daily-list-items {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 34px clamp(24px, 3.4vw, 52px);
  margin-top: 44px;
}

@media (max-width: variables.$medium) {
  .daily-list-items {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

@media (max-width: 560px) {
  .daily-list-items {
    grid-template-columns: minmax(0, 1fr);
  }
}
</style>
