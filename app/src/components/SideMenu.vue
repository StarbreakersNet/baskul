<script setup lang="ts">
import {
  computed,
  h,
  nextTick,
  onBeforeUnmount,
  onMounted,
  ref,
  useTemplateRef,
  watch,
  type Component,
} from "vue";
import { useRoute, useRouter } from "vue-router";
import { useI18n } from "vue-i18n";
import { useThemeVars, type MenuOption, type MenuProps } from "naive-ui";
import {
  IconAdjustments,
  IconBug,
  IconClipboard,
  IconDeviceDesktop,
  IconDownload,
  IconFileText,
  IconHome,
  IconInfoCircle,
  IconKeyboard,
  IconLayoutGrid,
  IconMouse,
  IconPalette,
} from "@tabler/icons-vue";
import HBadge from "@/components/c/hBadge.vue";
import HButton from "@/components/c/hButton.vue";
import HIcon from "@/components/c/hIcon.vue";
import HMenu from "@/components/c/hMenu.vue";
import HScrollbar from "@/components/c/hScrollbar.vue";
import HTooltip from "@/components/c/hTooltip.vue";
import BrandName from "@/components/BrandName.vue";
import MiniDesk from "@/components/MiniDesk.vue";
import WindowControls from "@/components/WindowControls.vue";
import logo from "@/assets/logo.svg";
import { useExternalLink } from "@/composables/useExternalLink";
import { useMediaQuery } from "@/composables/useMediaQuery";
import { useSceneColors } from "@/composables/useSceneColors";
import { useSettingsStore } from "@/stores/settings";
import { useStatusStore } from "@/stores/status";
import { useUpdateStore } from "@/stores/update";
import { useWindowButtonsStore } from "@/stores/windowButtons";

const { collapsed, collapsedWidth } = defineProps<{
  /** Icônes seules */
  collapsed: boolean;
  collapsedWidth: number;
}>();

const ICON_SIZE = 20;

const settings = useSettingsStore();
const statusStore = useStatusStore();
const update = useUpdateStore();
const windowButtons = useWindowButtonsStore();
const route = useRoute();
const router = useRouter();
const themeVars = useThemeVars();
const colors = useSceneColors();
const { reportIssue } = useExternalLink();
const { t } = useI18n();

const isTall = useMediaQuery("(min-height: 720px)");
const entriesRef = useTemplateRef<HTMLElement>("entriesRef");
const pillTop = ref<number>();

let resizeObserver: ResizeObserver | undefined;

const isPrimary = computed(() => settings.config?.role !== "secondary");
const version = computed(() => settings.info?.version ?? statusStore.status?.version ?? "");
const showMini = computed(
  () => !collapsed && isTall.value && route.name !== "home" && statusStore.phase === "ready"
);
const readyVersion = computed(() => (update.info?.state === "ready" ? update.info.version : null));

const menuOptions = computed<MenuOption[]>(() => [
  entry("home", t("nav.home"), IconHome),
  entry("log", t("nav.log"), IconFileText),
  {
    key: "settings",
    type: "group",
    label: renderSettingsLabel,
    children: [
      entry("settings-machine", t("nav.machine"), IconDeviceDesktop),
      isPrimary.value
        ? entry("settings-switching", t("nav.switching"), IconLayoutGrid)
        : entry("settings-mouse", t("nav.mouse"), IconMouse),
      entry("settings-keyboard", t("nav.keyboard"), IconKeyboard),
      entry("settings-clipboard", t("nav.clipboard"), IconClipboard),
      entry("settings-interface", t("nav.interface"), IconPalette),
      entry("settings-advanced", t("nav.advanced"), IconAdjustments),
    ],
  },
]);

// Le fond de l'entrée choisie est dessiné par la pastille qui glisse
const menuTheme = computed<MenuProps["themeOverrides"]>(() => ({
  itemColorActive: "transparent",
  itemColorActiveHover: "transparent",
  itemColorActiveCollapsed: "transparent",
}));

function entry(key: string, label: string, icon: Component): MenuOption {
  return { key, label, icon: () => h(HIcon, null, { default: () => h(icon, { stroke: 1.75 }) }) };
}

// Pastille : réglages modifiés, pas encore enregistrés
function renderSettingsLabel() {
  return h(
    HBadge,
    { dot: true, show: settings.isDirty, offset: [8, 6] },
    { default: () => t("nav.settings") }
  );
}

function navigate(name: string) {
  router.push({ name });
}

async function movePill() {
  await nextTick();
  const item = entriesRef.value?.querySelector<HTMLElement>(".n-menu-item-content--selected");
  pillTop.value =
    item && entriesRef.value
      ? item.getBoundingClientRect().top - entriesRef.value.getBoundingClientRect().top
      : undefined;
}

watch([() => route.name, isPrimary], movePill, { flush: "post" });

onMounted(() => {
  resizeObserver = new ResizeObserver(() => void movePill());
  resizeObserver.observe(entriesRef.value as HTMLElement);
});

onBeforeUnmount(() => resizeObserver?.disconnect());
</script>

<template>
  <div
    :class="[
      'side-menu',
      { 'side-menu--collapsed': collapsed, 'side-menu--topped': windowButtons.isOnMenu },
    ]">
    <div class="side-menu-brand" data-tauri-drag-region="deep">
      <window-controls class="side-menu-controls" side="left" />
      <img alt="" class="side-menu-logo" :src="logo" />
      <transition name="fade">
        <brand-name v-if="!collapsed" />
      </transition>
    </div>

    <h-scrollbar class="side-menu-scroll">
      <div ref="entriesRef" class="side-menu-entries">
        <transition name="fade">
          <span
            v-if="pillTop !== undefined"
            class="side-menu-pill"
            :style="{ transform: `translateY(${pillTop}px)` }" />
        </transition>
        <h-menu
          :collapsed="collapsed"
          :collapsed-icon-size="ICON_SIZE"
          :collapsed-width="collapsedWidth"
          :icon-size="ICON_SIZE"
          :indent="0"
          :options="menuOptions"
          :root-indent="18"
          :theme-overrides="menuTheme"
          :value="String(route.name)"
          @update:value="navigate($event)" />
      </div>
    </h-scrollbar>

    <div class="side-menu-bottom">
      <transition name="side-menu-mini">
        <mini-desk v-if="showMini" @opened="navigate('home')" />
      </transition>
      <transition name="fade">
        <h-button
          v-if="readyVersion"
          :aria-label="$t('update.readyTitle', { version: readyVersion })"
          block
          secondary
          size="small"
          type="primary"
          @click="navigate('about')">
          <template #icon>
            <h-icon><icon-download /></h-icon>
          </template>
          <template v-if="!collapsed" #default>
            {{ $t("nav.updateReady", { version: readyVersion }) }}
          </template>
        </h-button>
      </transition>
      <div class="side-menu-footer">
        <button
          :class="['side-menu-about', { 'side-menu-about--on': route.name === 'about' }]"
          :title="$t('layout.aboutVersion', { version })"
          type="button"
          @click="navigate('about')">
          <h-icon :component="IconInfoCircle" :size="18" />
          <span v-if="!collapsed">{{ $t("nav.about") }}</span>
          <span v-if="!collapsed" class="side-menu-version">{{ version }}</span>
        </button>
        <h-tooltip v-if="!collapsed" placement="top">
          <template #trigger>
            <h-button
              :aria-label="$t('layout.reportIssue')"
              quaternary
              size="small"
              @click="reportIssue()">
              <template #icon>
                <h-icon><icon-bug /></h-icon>
              </template>
            </h-button>
          </template>
          {{ $t("layout.reportIssue") }}
        </h-tooltip>
      </div>
    </div>
  </div>
</template>

<style lang="scss" scoped>
@use "@/assets/variables";

.side-menu {
  position: relative;
  display: flex;
  flex-direction: column;
  height: 100%;
  color: v-bind("colors.ink");
}

.side-menu-brand {
  display: flex;
  flex: none;
  gap: 11px;
  align-items: center;
  box-sizing: border-box;
  height: variables.$bar-height;
  margin-bottom: 8px;
  padding: 0 18px;
}

.side-menu-logo {
  flex: none;
  width: 30px;
  height: 30px;
}

.side-menu-scroll {
  flex: 1;
  min-height: 0;
}

.side-menu-entries {
  position: relative;
}

.side-menu-pill {
  position: absolute;
  top: 0;
  right: 8px;
  left: 8px;
  height: 38px;
  border-radius: v-bind("themeVars.borderRadius");
  background: v-bind("colors.tint");
  transition:
    transform 0.38s cubic-bezier(0.22, 0.9, 0.3, 1),
    opacity 0.2s ease;
}

.side-menu-bottom {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 12px 8px 8px;
}

.side-menu-footer {
  display: flex;
  gap: 2px;
  align-items: center;
}

.side-menu-about {
  display: flex;
  flex: 1;
  gap: 8px;
  align-items: center;
  min-width: 0;
  height: 34px;
  padding: 0 8px 0 11px;
  border: 0;
  border-radius: v-bind("themeVars.borderRadius");
  background: none;
  color: v-bind("colors.muted");
  font: inherit;
  font-size: 13px;
  white-space: nowrap;
  cursor: pointer;

  &:hover,
  &:focus-visible {
    background: v-bind("colors.tint");
    outline: none;
  }
}

.side-menu-about--on {
  background: v-bind("colors.tint");
  color: v-bind("colors.accent");
}

.side-menu-version {
  margin-left: auto;
  font-size: 12px;
  font-variant-numeric: tabular-nums;
  line-height: 1.2;
  text-align: right;
  white-space: normal;
}

.side-menu--collapsed {
  .side-menu-brand {
    justify-content: center;
    padding-inline: 0;
  }

  .side-menu-controls {
    right: 0;
    left: 0;
    justify-content: center;
  }

  .side-menu-about {
    justify-content: center;
    padding: 0;
  }

  // Icônes seules : un trait à la place du titre du groupe
  :deep(.n-menu-item-group-title) {
    height: 1px;
    margin: 10px 16px;
    padding: 0 !important;
    overflow: hidden;
    background: v-bind("themeVars.dividerColor");
    font-size: 0;
  }
}

// Les boutons de la fenêtre sont posés en haut du menu
.side-menu--topped .side-menu-brand {
  height: 2 * variables.$bar-height - 8px;
  padding-top: variables.$bar-height - 8px;
}

.side-menu-controls {
  position: absolute;
  top: 17px;
  left: 16px;
}

.side-menu-mini-enter-active,
.side-menu-mini-leave-active {
  transition:
    opacity 0.25s ease,
    transform 0.35s cubic-bezier(0.22, 0.9, 0.3, 1);
}

.side-menu-mini-enter-from,
.side-menu-mini-leave-to {
  opacity: 0;
  transform: translateY(14px);
}

@media (prefers-reduced-motion: reduce) {
  .side-menu-pill,
  .side-menu-mini-enter-active,
  .side-menu-mini-leave-active {
    transition: none;
  }
}
</style>
