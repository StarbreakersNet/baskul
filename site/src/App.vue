<script setup lang="ts">
import AccentSection from "@/components/AccentSection.vue";
import CipherSection from "@/components/CipherSection.vue";
import ClipboardSection from "@/components/ClipboardSection.vue";
import DailyList from "@/components/DailyList.vue";
import DownloadSection from "@/components/DownloadSection.vue";
import MiroarNod from "@/components/MiroarNod.vue";
import PageThread from "@/components/PageThread.vue";
import PairingSection from "@/components/PairingSection.vue";
import PlacementSection from "@/components/PlacementSection.vue";
import ProjectStory from "@/components/ProjectStory.vue";
import SiteFooter from "@/components/SiteFooter.vue";
import StoryJourney from "@/components/StoryJourney.vue";
import { provideSite } from "@/composables/useSite";
import type { Locale } from "@/utils/locale";

const { locale } = defineProps<{ locale: Locale }>();

provideSite(locale);
</script>

<template>
  <main>
    <story-journey />
    <page-thread class="app-features">
      <pairing-section />
      <placement-section />
      <clipboard-section />
      <cipher-section />
      <accent-section />
      <daily-list />
      <miroar-nod />
      <project-story />
      <download-section />
    </page-thread>
  </main>
  <site-footer />
</template>

<style lang="scss" scoped>
@use "@/assets/variables";

.app-features {
  background: variables.$paper;
}
</style>
