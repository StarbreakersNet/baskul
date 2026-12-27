<script setup lang="ts">
import ActionButton from "@/components/ActionButton.vue";
import FeatureSection from "@/components/FeatureSection.vue";
import TextLink from "@/components/TextLink.vue";
import { useSite } from "@/composables/useSite";
import { GUIDE_URL, MACOS_DOWNLOAD_URL, WINDOWS_DOWNLOAD_URL } from "@/utils/links";

const { text } = useSite();
const { trust } = text.download;
</script>

<template>
  <feature-section id="download" class="download-section" thread-side="right">
    <h2>{{ text.download.title }}</h2>
    <p class="download-section-lead">{{ text.download.lead }}</p>
    <div class="download-section-buttons">
      <action-button :href="WINDOWS_DOWNLOAD_URL">{{ text.download.windows }}</action-button>
      <action-button :href="MACOS_DOWNLOAD_URL">{{ text.download.macos }}</action-button>
    </div>
    <p class="download-section-linux">{{ text.download.linux }}</p>
    <h3 class="download-section-trust">{{ trust.title }}</h3>
    <div class="download-section-columns">
      <p>{{ trust.reason }}</p>
      <p>
        {{ trust.proof }}
        <text-link :href="GUIDE_URL">{{ trust.guide }}</text-link>
      </p>
      <div v-for="system in trust.systems" :key="system.title">
        <h4>{{ system.title }}</h4>
        <ol class="download-section-steps">
          <li v-for="step in system.steps" :key="step">{{ step }}</li>
        </ol>
      </div>
    </div>
  </feature-section>
</template>

<style lang="scss" scoped>
@use "@/assets/mixins";
@use "@/assets/variables";

.download-section {
  padding-block: clamp(90px, 14vh, 140px);
  background: #fff;
}

.download-section-lead {
  margin-top: 16px;
  font-size: 20px;
}

.download-section-buttons {
  @include mixins.controls;
}

.download-section-linux {
  margin-top: 16px;
  font-size: 16px;
}

.download-section-trust {
  margin-top: 64px;
}

.download-section-columns {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 36px clamp(28px, 5vw, 80px);
  margin-top: 20px;
}

.download-section-steps {
  display: grid;
  gap: 8px;
  margin-top: 10px;
  padding-left: 1.3em;
  list-style: decimal;
}

@media (max-width: variables.$narrow) {
  .download-section-columns {
    grid-template-columns: minmax(0, 1fr);
  }
}
</style>
