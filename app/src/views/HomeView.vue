<script setup lang="ts">
import { computed } from "vue";
import HAlert from "@/components/c/hAlert.vue";
import HFlex from "@/components/c/hFlex.vue";
import HGrid from "@/components/c/hGrid.vue";
import HGridItem from "@/components/c/hGridItem.vue";
import HSkeleton from "@/components/c/hSkeleton.vue";
import ActivityCard from "@/components/ActivityCard.vue";
import ControlCard from "@/components/ControlCard.vue";
import ExpandTransition from "@/components/ExpandTransition.vue";
import MachineCard from "@/components/MachineCard.vue";
import MachineHero from "@/components/MachineHero.vue";
import NetworkCard from "@/components/NetworkCard.vue";
import PairingCard from "@/components/PairingCard.vue";
import ShortcutsCard from "@/components/ShortcutsCard.vue";
import { useSettingsStore } from "@/stores/settings";
import { useStatusStore } from "@/stores/status";

const settings = useSettingsStore();
const statusStore = useStatusStore();

const status = computed(() => statusStore.status);
const isPrimary = computed(() => settings.config?.role !== "secondary");
</script>

<template>
  <div>
    <expand-transition>
      <div v-if="status?.warning" class="home-notice">
        <h-alert type="warning">{{ status.warning }}</h-alert>
      </div>
    </expand-transition>
    <expand-transition>
      <div v-if="status?.edges_paused_by" class="home-notice">
        <h-alert :title="$t('home.edgesPausedTitle')" type="info">
          {{ $t("home.edgesPausedText", { program: status.edges_paused_by }) }}
        </h-alert>
      </div>
    </expand-transition>
    <h-flex :size="16" vertical>
      <machine-hero />
      <transition mode="out-in" name="fade">
        <div v-if="settings.info && settings.config">
          <h-grid cols="1 640:2" responsive="self" :x-gap="16" :y-gap="16">
            <h-grid-item>
              <network-card />
              <activity-card />
            </h-grid-item>
            <h-grid-item>
              <h-flex :size="16" vertical>
                <pairing-card :is-primary="isPrimary" />
                <transition mode="out-in" name="fade">
                  <shortcuts-card v-if="isPrimary" :config="settings.config" />
                  <control-card v-else :config="settings.config" />
                </transition>
                <machine-card :config="settings.config" :info="settings.info" />
              </h-flex>
            </h-grid-item>
          </h-grid>
        </div>
        <div v-else>
          <h-grid cols="1 640:2" responsive="self" :x-gap="16" :y-gap="16">
            <h-grid-item v-for="index in 4" :key="index">
              <h-skeleton :height="200" :sharp="false" />
            </h-grid-item>
          </h-grid>
        </div>
      </transition>
    </h-flex>
  </div>
</template>

<style lang="scss" scoped>
// Marge en padding : elle grandit avec l'alerte
.home-notice {
  padding-bottom: 16px;
}
</style>
