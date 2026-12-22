<script setup lang="ts">
import { computed, provide } from "vue";
import {
  darkTheme,
  dateEnUS,
  dateFrFR,
  enUS,
  frFR,
  NConfigProvider,
  NDialogProvider,
  NGlobalStyle,
  NMessageProvider,
} from "naive-ui";
import AppLayout from "@/AppLayout.vue";
import { usePreferences } from "@/composables/usePreferences";
import { useBackgroundTuningStore } from "@/stores/backgroundTuning";
import { PANEL_KEY } from "@/utils/injectionKeys";
import { themeOverrides } from "@/utils/naiveTheme";
import { glassPanel, SOLID_PANEL } from "@/utils/panelStyle";

const { isDark, locale, background } = usePreferences();
const backgroundTuning = useBackgroundTuningStore();

const naiveLocale = computed(() => (locale.value === "fr" ? frFR : enUS));
const naiveDateLocale = computed(() => (locale.value === "fr" ? dateFrFR : dateEnUS));

const panel = computed(() =>
  background.value === "none"
    ? SOLID_PANEL
    : glassPanel(
        isDark.value,
        backgroundTuning.tuning.panelOpacity,
        backgroundTuning.tuning.panelBlur
      )
);
const overrides = computed(() => themeOverrides(isDark.value, panel.value.opacity));

provide(PANEL_KEY, panel);
</script>

<template>
  <n-config-provider
    :date-locale="naiveDateLocale"
    :locale="naiveLocale"
    :theme="isDark ? darkTheme : null"
    :theme-overrides="overrides">
    <n-global-style />
    <n-message-provider placement="top">
      <n-dialog-provider>
        <app-layout :background="background" />
      </n-dialog-provider>
    </n-message-provider>
  </n-config-provider>
</template>
