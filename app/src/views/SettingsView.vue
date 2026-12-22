<script setup lang="ts">
import { computed, watch } from "vue";
import { RouterView, useRoute, useRouter } from "vue-router";
import HAlert from "@/components/c/hAlert.vue";
import HButton from "@/components/c/hButton.vue";
import HFlex from "@/components/c/hFlex.vue";
import HSkeleton from "@/components/c/hSkeleton.vue";
import HSpin from "@/components/c/hSpin.vue";
import ExpandTransition from "@/components/ExpandTransition.vue";
import WelcomeSteps from "@/components/settings/WelcomeSteps.vue";
import { useSettingsStore } from "@/stores/settings";
import { useStatusStore } from "@/stores/status";

const settings = useSettingsStore();
const statusStore = useStatusStore();
const route = useRoute();
const router = useRouter();

const isRestarting = computed(() => statusStore.phase === "restarting");
const hasConnectionError = computed(() => statusStore.status?.state === "error");
// "Écrans" n'existe que sur la principale, "Souris" que sur une pilotée
const isOtherRole = computed(
  () => !!route.meta.role && !!settings.config && settings.config.role !== route.meta.role
);

watch(
  isOtherRole,
  isWrong => {
    if (isWrong) {
      void router.replace({ name: "settings-machine" });
    }
  },
  { immediate: true }
);
</script>

<template>
  <transition mode="out-in" name="fade">
    <h-spin v-if="settings.info" :description="$t('settings.restarting')" :show="isRestarting">
      <expand-transition>
        <div v-if="settings.welcome" class="settings-notice">
          <welcome-steps />
        </div>
      </expand-transition>
      <expand-transition>
        <div v-if="!settings.config" class="settings-notice">
          <h-alert :title="$t('settings.configUnreadable')" type="error">
            <p class="mono">{{ settings.info.error }}</p>
            <h-flex :size="8">
              <h-button size="small" @click="settings.openConfigFile()">
                {{ $t("common.openFile") }}
              </h-button>
              <h-button size="small" @click="statusStore.restart()">
                {{ $t("common.restart") }}
              </h-button>
            </h-flex>
          </h-alert>
        </div>
      </expand-transition>
      <expand-transition>
        <div v-if="settings.config && hasConnectionError" class="settings-notice">
          <h-alert type="error">{{ statusStore.status?.detail }}</h-alert>
        </div>
      </expand-transition>
      <router-view v-if="settings.config" v-slot="{ Component }">
        <transition :duration="{ enter: 320, leave: 0 }" mode="out-in" name="page">
          <component :is="Component" v-model:config="settings.config" />
        </transition>
      </router-view>
    </h-spin>
    <h-flex v-else :size="16" vertical>
      <h-skeleton :height="176" :sharp="false" />
      <h-skeleton :height="420" :sharp="false" />
    </h-flex>
  </transition>
</template>

<style lang="scss" scoped>
// Écart en padding : il grandit avec l'alerte
.settings-notice {
  padding-bottom: 16px;
}
</style>
