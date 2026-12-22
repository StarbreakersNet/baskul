<script setup lang="ts">
import HCard from "@/components/c/hCard.vue";
import HText from "@/components/c/hText.vue";
import BrandMark from "@/components/BrandMark.vue";
import { useSceneColors } from "@/composables/useSceneColors";

const STEPS = ["Role", "Secret", "Save"];

const colors = useSceneColors();
</script>

<template>
  <h-card>
    <div class="welcome-head">
      <brand-mark is-moving :size="64" />
      <div>
        <h-text class="welcome-title" strong tag="div">{{ $t("settings.welcomeTitle") }}</h-text>
        <h-text depth="3" tag="div">{{ $t("settings.welcomeIntro") }}</h-text>
      </div>
    </div>
    <ol class="welcome-steps">
      <li v-for="(step, index) in STEPS" :key="step" class="welcome-step">
        <span class="welcome-number">{{ index + 1 }}</span>
        <h-text strong tag="div">{{ $t(`settings.welcome${step}Title`) }}</h-text>
        <h-text class="help-text" depth="3" tag="div">{{ $t(`settings.welcome${step}`) }}</h-text>
      </li>
    </ol>
  </h-card>
</template>

<style lang="scss" scoped>
.welcome-head {
  display: flex;
  gap: 16px;
  align-items: center;
}

.welcome-title {
  font-size: 20px;
}

.welcome-steps {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
  gap: 12px;
  margin: 18px 0 0;
  padding: 0;
  list-style: none;
}

.welcome-step {
  padding: 14px;
  border-radius: 12px;
  background: v-bind("colors.backdrop");
}

.welcome-number {
  display: grid;
  width: 26px;
  height: 26px;
  margin-bottom: 10px;
  place-items: center;
  border-radius: 8px;
  background: v-bind("colors.lit");
  color: v-bind("colors.onLit");
  font-size: 13px;
  font-weight: 700;
}
</style>
