<script setup lang="ts">
import { computed } from "vue";
import { useRouter } from "vue-router";
import { useI18n } from "vue-i18n";
import HButton from "@/components/c/hButton.vue";
import HCard from "@/components/c/hCard.vue";
import InfoRow from "@/components/InfoRow.vue";
import type { BaskulConfig } from "@/types/Config";

const { config } = defineProps<{
  config: BaskulConfig;
}>();

const router = useRouter();
const { t } = useI18n();

const scrollText = computed(() => {
  const { mode, pixels_per_notch: pixels, lines_per_notch: lines } = config.scroll;
  if (mode === "smooth") {
    return t("home.scrollSmooth");
  }
  return mode === "pixels"
    ? t("home.scrollPixels", { n: pixels })
    : t("home.scrollLines", { n: lines });
});

const clipboardText = computed(() => {
  const { enabled, images, files } = config.clipboard;
  if (!enabled) {
    return t("home.clipboardOff");
  }
  if (images && files) {
    return t("home.clipboardAll");
  }
  return images ? t("home.clipboardImages") : t("home.clipboardText");
});

function editSettings() {
  router.push({ name: "settings-mouse" });
}
</script>

<template>
  <h-card size="small" :title="$t('home.control')">
    <template #header-extra>
      <h-button text type="primary" @click="editSettings()">{{ $t("common.edit") }}</h-button>
    </template>
    <info-row :label="$t('home.mouseSpeed')">× {{ config.mouse.speed }}</info-row>
    <info-row :label="$t('home.scrolling')">{{ scrollText }}</info-row>
    <info-row :label="$t('home.clipboard')">{{ clipboardText }}</info-row>
  </h-card>
</template>
