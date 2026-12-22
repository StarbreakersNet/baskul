<script setup lang="ts">
import {
  computed,
  onMounted,
  provide,
  ref,
  useTemplateRef,
  watch,
  type ComponentPublicInstance,
} from "vue";
import { RouterView, useRoute, useRouter } from "vue-router";
import { useDialog, useMessage, useThemeVars } from "naive-ui";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useI18n } from "vue-i18n";
import HButton from "@/components/c/hButton.vue";
import HCard from "@/components/c/hCard.vue";
import HLayout from "@/components/c/hLayout.vue";
import HLayoutContent from "@/components/c/hLayoutContent.vue";
import HLayoutSider from "@/components/c/hLayoutSider.vue";
import HText from "@/components/c/hText.vue";
import AppBackground from "@/components/AppBackground.vue";
import AppSplash from "@/components/AppSplash.vue";
import BrandMark from "@/components/BrandMark.vue";
import ProfileMenu from "@/components/ProfileMenu.vue";
import SaveBar from "@/components/SaveBar.vue";
import SideMenu from "@/components/SideMenu.vue";
import StatusBadge from "@/components/StatusBadge.vue";
import UpdateBanner from "@/components/UpdateBanner.vue";
import { useAppShortcuts } from "@/composables/useAppShortcuts";
import { registerMessageApi } from "@/composables/useAppMessage";
import { useMediaQuery } from "@/composables/useMediaQuery";
import { useSettingsStore } from "@/stores/settings";
import { useBackgroundTuningStore } from "@/stores/backgroundTuning";
import { useStatusStore } from "@/stores/status";
import { OS_KEY, ROLE_KEY } from "@/utils/injectionKeys";
import { readLocalFlag, writeLocalFlag } from "@/utils/localSetting";
import { withAlpha } from "@/utils/color";
import { PANEL_RADIUS } from "@/utils/naiveTheme";
import { osLabel } from "@/utils/os";
import type { BaskulConfig } from "@/types/Config";
import type { HLayoutContentInst } from "@/types/components/c/hLayoutContent";

const { background } = defineProps<{
  background: BaskulConfig["ui"]["background"];
}>();

const SIDER_FOLDED_KEY = "baskul.siderFolded";
const SIDER_WIDTH = 204;
const SIDER_COLLAPSED_WIDTH = 64;

registerMessageApi(useMessage());

const settings = useSettingsStore();
const statusStore = useStatusStore();
const route = useRoute();
const router = useRouter();
const dialog = useDialog();
const themeVars = useThemeVars();
const backgroundTuning = useBackgroundTuningStore();
const { t } = useI18n();
useAppShortcuts();

provide(
  ROLE_KEY,
  computed(() => settings.config?.role ?? "primary")
);
provide(
  OS_KEY,
  computed(() => settings.info?.os ?? "")
);

const isNarrow = useMediaQuery("(max-width: 820px)");
const isFolded = ref(readLocalFlag(SIDER_FOLDED_KEY, false));
const isCollapsed = computed(() => isNarrow.value || isFolded.value);
const contentRef = useTemplateRef<HLayoutContentInst>("contentRef");
const statusBadgeRef = useTemplateRef<ComponentPublicInstance>("statusBadgeRef");

const isLoading = computed(() => statusStore.phase === "loading");
const isRestarting = computed(() => statusStore.phase === "restarting");
const subtitle = computed(() =>
  settings.info ? `${settings.info.hostname} · ${osLabel(settings.info.os)}` : ""
);
// Barre latérale : translucide et flou quand le fond animé est actif,
// les cartes de la page restent opaques
const frameColor = computed(() =>
  withAlpha(
    themeVars.value.cardColor,
    background === "none" ? 1 : backgroundTuning.tuning.frameOpacity
  )
);
const frameBackdrop = computed(() =>
  background !== "none" && backgroundTuning.tuning.frameBlur > 0
    ? `blur(${backgroundTuning.tuning.frameBlur}px)`
    : "none"
);
const pulseOrigin = computed(() => statusBadgeRef.value?.$el as HTMLElement | undefined);
const pulseColor = computed(() => {
  const state = isRestarting.value ? null : statusStore.status?.state;
  if (state === "connected") {
    return themeVars.value.successColor;
  }
  if (state === "waiting") {
    return themeVars.value.warningColor;
  }
  return state === "error" ? themeVars.value.errorColor : themeVars.value.infoColor;
});
const isWaitingForDaemon = computed(
  () => route.meta.needsDaemon && statusStore.phase !== "ready" && !isRestarting.value
);

function setFolded(value: boolean) {
  isFolded.value = value;
  writeLocalFlag(SIDER_FOLDED_KEY, value);
}

function confirmClose(close: () => void) {
  dialog.warning({
    title: t("layout.closeTitle"),
    content: t("layout.closeText"),
    positiveText: t("common.close"),
    negativeText: t("common.cancel"),
    onPositiveClick: close,
  });
}

async function guardWindowClose() {
  const appWindow = getCurrentWindow();
  await appWindow.onCloseRequested(event => {
    if (settings.isDirty) {
      event.preventDefault();
      confirmClose(() => void appWindow.destroy());
    }
  });
}

watch(
  () => route.name,
  () => contentRef.value?.scrollToTop()
);

onMounted(async () => {
  await statusStore.init();
  if (settings.welcome) {
    await router.replace({ name: "settings-machine" });
  }
  await guardWindowClose();
});
</script>

<template>
  <app-background
    v-if="background !== 'none'"
    :origin="pulseOrigin"
    :pattern="background"
    :pulse-color="pulseColor" />
  <transition name="app-fade">
    <app-splash v-if="isLoading" />
  </transition>
  <h-layout has-sider position="absolute">
    <h-layout-sider
      class="app-frame app-sider"
      :collapsed="isCollapsed"
      :collapsed-width="SIDER_COLLAPSED_WIDTH"
      collapse-mode="width"
      :native-scrollbar="false"
      :show-trigger="isNarrow ? false : 'arrow-circle'"
      :theme-overrides="{ siderColor: frameColor }"
      :width="SIDER_WIDTH"
      @collapse="setFolded(true)"
      @expand="setFolded(false)">
      <side-menu :collapsed="isCollapsed" :collapsed-width="SIDER_COLLAPSED_WIDTH" />
    </h-layout-sider>

    <div class="app-main">
      <header class="app-header">
        <div class="app-heading">
          <transition mode="out-in" name="fade">
            <h1 :key="route.meta.title" class="app-title">
              {{ route.meta.title ? $t(route.meta.title) : "" }}
            </h1>
          </transition>
          <h-text class="app-subtitle" depth="3">{{ subtitle }}</h-text>
        </div>
        <transition name="fade">
          <div v-if="!isLoading" class="app-status">
            <span v-if="settings.config" class="app-pill"><profile-menu /></span>
            <span class="app-pill">
              <status-badge
                ref="statusBadgeRef"
                :is-restarting="isRestarting"
                :status="statusStore.status" />
            </span>
          </div>
        </transition>
      </header>

      <h-layout-content ref="contentRef" class="app-content" :native-scrollbar="false">
        <div
          :class="[
            'app-page',
            {
              'app-page--filled': route.meta.isFilled,
              'app-page--save-bar': settings.isDirty,
            },
          ]">
          <update-banner v-if="!isWaitingForDaemon" />
          <transition mode="out-in" name="fade">
            <h-card v-if="isWaitingForDaemon && !isLoading" class="app-offline">
              <brand-mark class="app-offline-mark" :size="112" />
              <h-text class="app-offline-title" strong>{{ $t("layout.offlineTitle") }}</h-text>
              <h-text depth="2">{{ $t("layout.offlineText") }}</h-text>
              <h-button
                class="app-offline-start"
                :loading="statusStore.phase === 'starting'"
                size="large"
                type="primary"
                @click="statusStore.start()">
                {{ $t("layout.start") }}
              </h-button>
            </h-card>
            <div v-else-if="!isWaitingForDaemon" class="app-view">
              <!-- Sortie de durée nulle : sinon Vue attendrait la fin des transitions propres aux composants -->
              <router-view v-slot="{ Component }">
                <transition :duration="{ enter: 320, leave: 0 }" mode="out-in" name="page">
                  <keep-alive>
                    <component :is="Component" :key="route.matched[0]?.path" />
                  </keep-alive>
                </transition>
              </router-view>
            </div>
          </transition>
        </div>
      </h-layout-content>
      <save-bar />
    </div>
  </h-layout>
</template>

<style lang="scss" scoped>
@use "@/assets/variables";

$gap: variables.$panel-gap;

.app-frame {
  -webkit-backdrop-filter: v-bind(frameBackdrop);
  backdrop-filter: v-bind(frameBackdrop);
}

// Naive ne trace qu'un côté du bord de la barre latérale ; sa couleur vient du thème (Layout)
.app-sider {
  height: calc(100% - #{2 * $gap});
  margin: $gap 0 $gap $gap;
  border: 1px solid var(--n-border-color);
  border-radius: v-bind(PANEL_RADIUS);

  // Le menu occupe toute la hauteur : son pied reste en bas
  :deep(.n-scrollbar-content) {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    min-height: 100%;
  }
}

// L'en-tête est fixe ; dessous, la seule zone qui défile, jusqu'au bord de la fenêtre : la barre de
// défilement passe à côté des cartes
.app-main {
  position: relative;
  display: flex;
  flex: 1;
  flex-direction: column;
  box-sizing: border-box;
  min-width: 0;
  padding: $gap 0 0 20px;
}

.app-header {
  display: flex;
  flex: none;
  gap: 16px;
  align-items: center;
  justify-content: space-between;
  box-sizing: border-box;
  width: 100%;
  max-width: 1080px;
  height: variables.$bar-height;
  margin: 0 auto;
  padding-right: $gap;
}

.app-heading {
  position: relative;
  isolation: isolate;
  min-width: 0;

  // Les points animés s'effacent autour du titre au lieu de passer sous le texte
  &::before {
    position: absolute;
    inset: -12px -24px -12px -10px;
    z-index: -1;
    border-radius: 24px;
    background: v-bind("themeVars.bodyColor");
    filter: blur(6px);
    content: "";
  }
}

.app-title {
  margin: 0;
  color: v-bind("themeVars.textColor1");
  font-size: 22px;
  font-weight: 650;
  line-height: 1.25;
}

.app-subtitle {
  font-size: variables.$font-size-help;
}

.app-status {
  display: flex;
  flex: 0 1 auto;
  gap: 10px;
  align-items: center;
  min-width: 0;
}

// Boutons et étiquettes sont translucides : sans ce fond, les points animés passent sous leur texte
.app-pill {
  display: inline-flex;
  min-width: 0;
  border-radius: 999px;
  background: v-bind("themeVars.bodyColor");
}

.app-content {
  flex: 1;
  min-height: 0;
  -webkit-mask-image: linear-gradient(transparent, #000 $gap);
  mask-image: linear-gradient(transparent, #000 $gap);
}

.app-page {
  box-sizing: border-box;
  max-width: 1080px;
  margin: 0 auto;
  padding: $gap $gap 84px 0;
}

// Hauteur de la zone sous l'en-tête : `height: 100%` ne marche pas dans le contenu de NScrollbar
.app-page--filled {
  display: flex;
  flex-direction: column;
  height: calc(100vh - #{$gap + variables.$bar-height});
  padding-bottom: $gap;
  transition: padding-bottom 0.25s ease;

  .app-view {
    flex: 1;
    min-height: 0;
  }

  &.app-page--save-bar {
    padding-bottom: 84px;
  }
}

.app-offline {
  max-width: 480px;
  margin: 9vh auto 0;
  padding: 24px 12px;
  text-align: center;
}

.app-offline-mark {
  display: block;
  margin: 0 auto 12px;
  filter: grayscale(0.7);
  opacity: 0.55;
}

.app-offline-title {
  display: block;
  margin-bottom: 6px;
  font-size: 22px;
}

.app-offline-start {
  display: flex;
  margin: 24px auto 0;
}

.app-fade-leave-active {
  transition: opacity 0.3s ease;
}

.app-fade-leave-to {
  opacity: 0;
}
</style>
