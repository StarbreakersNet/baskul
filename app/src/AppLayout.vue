<script setup lang="ts">
import {
  computed,
  inject,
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
import WindowControls from "@/components/WindowControls.vue";
import { useAppShortcuts } from "@/composables/useAppShortcuts";
import { registerMessageApi } from "@/composables/useAppMessage";
import { useMediaQuery } from "@/composables/useMediaQuery";
import { useSettingsStore } from "@/stores/settings";
import { useStatusStore } from "@/stores/status";
import { useWindowButtonsStore } from "@/stores/windowButtons";
import { OS_KEY, PANEL_KEY, ROLE_KEY } from "@/utils/injectionKeys";
import { withAlpha } from "@/utils/color";
import { osLabel } from "@/utils/os";
import { SOLID_PANEL } from "@/utils/panelStyle";
import type { BaskulConfig } from "@/types/Config";
import type { HLayoutContentInst } from "@/types/components/c/hLayoutContent";

const { background } = defineProps<{
  background: BaskulConfig["ui"]["background"];
}>();

const SIDER_WIDTH = 204;
const SIDER_COLLAPSED_WIDTH = 64;
const SIDER_BUTTONS_WIDTH = 84;
// Sortie de durée nulle : sinon Vue attendrait la fin des transitions propres aux composants
const PAGE_DURATION = { enter: 320, leave: 0 };

registerMessageApi(useMessage());

const settings = useSettingsStore();
const statusStore = useStatusStore();
const windowButtons = useWindowButtonsStore();
const route = useRoute();
const router = useRouter();
const dialog = useDialog();
const themeVars = useThemeVars();
const panel = inject(PANEL_KEY, ref(SOLID_PANEL));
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

const isNarrow = useMediaQuery("(max-width: 859px)");
const collapsedWidth = computed(() =>
  windowButtons.isOnMenu ? SIDER_BUTTONS_WIDTH : SIDER_COLLAPSED_WIDTH
);
const contentRef = useTemplateRef<HLayoutContentInst>("contentRef");
const statusBadgeRef = useTemplateRef<ComponentPublicInstance>("statusBadgeRef");

const isLoading = computed(() => statusStore.phase === "loading");
const isRestarting = computed(() => statusStore.phase === "restarting");
const subtitle = computed(() =>
  settings.info ? `${settings.info.hostname} · ${osLabel(settings.info.os)}` : ""
);
// Le menu a la couleur des cartes, la barre du haut celle de la page ; les deux laissent
// deviner le fond animé
const siderColor = computed(() => withAlpha(themeVars.value.cardColor, panel.value.opacity));
const barColor = computed(() => withAlpha(themeVars.value.bodyColor, panel.value.opacity));
const pulseOrigin = computed(() => statusBadgeRef.value?.$el as HTMLElement | undefined);
const connectionState = computed(() => (isRestarting.value ? null : statusStore.status?.state));
const hasTrouble = computed(
  () => connectionState.value === "waiting" || connectionState.value === "error"
);
const pulseColor = computed(() => {
  if (connectionState.value === "connected") {
    return themeVars.value.successColor;
  }
  if (connectionState.value === "waiting") {
    return themeVars.value.warningColor;
  }
  return connectionState.value === "error" ? themeVars.value.errorColor : themeVars.value.infoColor;
});
const isWaitingForDaemon = computed(
  () => route.meta.needsDaemon && statusStore.phase !== "ready" && !isRestarting.value
);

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

// Le réglage du bureau se change hors de la fenêtre : relu quand on y revient
async function followWindowButtons() {
  await windowButtons.refresh();
  await getCurrentWindow().onFocusChanged(({ payload: isFocused }) => {
    if (isFocused) {
      void windowButtons.refresh();
    }
  });
}

watch(
  () => route.name,
  () => contentRef.value?.scrollToTop()
);

onMounted(async () => {
  void followWindowButtons();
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
    :has-trouble="hasTrouble"
    :origin="pulseOrigin"
    :pattern="background"
    :pulse-color="pulseColor" />
  <transition name="app-fade">
    <app-splash v-if="isLoading" />
  </transition>
  <h-layout has-sider position="absolute">
    <h-layout-sider
      bordered
      class="app-frame"
      :collapsed="isNarrow"
      :collapsed-width="collapsedWidth"
      collapse-mode="width"
      :theme-overrides="{ siderColor }"
      :width="SIDER_WIDTH">
      <side-menu :collapsed="isNarrow" :collapsed-width="collapsedWidth" />
    </h-layout-sider>

    <div class="app-main">
      <header class="app-frame app-bar" data-tauri-drag-region="deep">
        <transition mode="out-in" name="fade">
          <h1 :key="route.meta.title" class="app-title">
            {{ route.meta.title ? $t(route.meta.title) : "" }}
          </h1>
        </transition>
        <h-text class="app-subtitle" depth="3">{{ subtitle }}</h-text>
        <transition name="fade">
          <div v-if="!isLoading" class="app-status">
            <profile-menu v-if="settings.config" />
            <status-badge
              ref="statusBadgeRef"
              :is-restarting="isRestarting"
              :status="statusStore.status" />
          </div>
        </transition>
        <window-controls side="right" />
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
            <h-card
              v-if="isWaitingForDaemon && !isLoading"
              class="app-offline"
              data-background-focus>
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
              <router-view v-slot="{ Component }">
                <transition :duration="PAGE_DURATION" mode="out-in" name="page">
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

$page-padding: variables.$page-padding;

.app-frame {
  -webkit-backdrop-filter: v-bind("panel.backdrop");
  backdrop-filter: v-bind("panel.backdrop");
}

.app-main {
  position: relative;
  display: flex;
  flex: 1;
  flex-direction: column;
  min-width: 0;
}

.app-bar {
  display: flex;
  flex: none;
  gap: 10px;
  align-items: center;
  box-sizing: border-box;
  height: variables.$bar-height;
  padding-left: $page-padding;
  border-bottom: 1px solid v-bind("themeVars.dividerColor");
  background: v-bind(barColor);
}

.app-title {
  flex: none;
  margin: 0;
  color: v-bind("themeVars.textColor1");
  font-size: 17px;
  font-weight: 650;
}

.app-subtitle {
  min-width: 0;
  overflow: hidden;
  font-size: variables.$font-size-help;
  text-overflow: ellipsis;
  white-space: nowrap;

  @media (max-width: 960px) {
    display: none;
  }
}

.app-status {
  display: flex;
  flex: 0 1 auto;
  gap: 10px;
  align-items: center;
  min-width: 0;
  margin-right: $page-padding;
  margin-left: auto;
}

.app-content {
  flex: 1;
  min-height: 0;
}

.app-page {
  box-sizing: border-box;
  max-width: 1104px;
  margin: 0 auto;
  padding: $page-padding $page-padding 84px;
}

// Hauteur de la zone sous la barre : `height: 100%` ne marche pas dans le contenu de NScrollbar
.app-page--filled {
  display: flex;
  flex-direction: column;
  height: calc(100vh - #{variables.$bar-height});
  padding-bottom: $page-padding;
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
