<script setup lang="ts">
import { computed, type Component } from "vue";
import { useI18n } from "vue-i18n";
import {
  IconFiles,
  IconLetterCase,
  IconPhoto,
  IconShieldLock,
  IconTypography,
} from "@tabler/icons-vue";
import HIcon from "@/components/c/hIcon.vue";
import SceneScreen from "@/components/scene/SceneScreen.vue";
import SceneStage from "@/components/scene/SceneStage.vue";
import { useSceneColors } from "@/composables/useSceneColors";
import type { BaskulConfig } from "@/types/Config";

type ClipboardConfig = BaskulConfig["clipboard"];

interface ClipboardItem {
  key: "enabled" | "html" | "images" | "files" | "skip_sensitive";
  label: string;
  icon: Component;
  hasCrossed: boolean;
}

const clipboard = defineModel<ClipboardConfig>({ required: true });

const { from, to } = defineProps<{
  from: string;
  to: string;
}>();

const colors = useSceneColors();
const { t } = useI18n();

const items = computed<ClipboardItem[]>(() => {
  const { enabled, html, images, files, skip_sensitive: skipsSensitive } = clipboard.value;
  return [
    {
      key: "enabled",
      label: t("settings.clipboard.pictureText"),
      icon: IconLetterCase,
      hasCrossed: enabled,
    },
    {
      key: "html",
      label: t("settings.clipboard.html"),
      icon: IconTypography,
      hasCrossed: enabled && html,
    },
    {
      key: "images",
      label: t("settings.clipboard.images"),
      icon: IconPhoto,
      hasCrossed: enabled && images,
    },
    {
      key: "files",
      label: t("settings.clipboard.files"),
      icon: IconFiles,
      hasCrossed: enabled && files,
    },
    {
      key: "skip_sensitive",
      label: t("settings.clipboard.picturePasswords"),
      icon: IconShieldLock,
      hasCrossed: enabled && !skipsSensitive,
    },
  ];
});

function toggle(key: ClipboardItem["key"]) {
  clipboard.value = { ...clipboard.value, [key]: !clipboard.value[key] };
}
</script>

<template>
  <scene-stage class="clipboard-picture">
    <scene-screen class="clipboard-screen">
      <span class="clipboard-name">{{ from }}</span>
    </scene-screen>
    <scene-screen class="clipboard-screen" is-lit>
      <span class="clipboard-name">{{ to }}</span>
    </scene-screen>
    <div class="clipboard-lanes">
      <span v-for="item in items" :key="item.key" class="clipboard-lane">
        <button
          :aria-pressed="item.hasCrossed"
          :class="['clipboard-item', { 'clipboard-item--crossed': item.hasCrossed }]"
          :disabled="!clipboard.enabled && item.key !== 'enabled'"
          type="button"
          @click="toggle(item.key)">
          <h-icon :component="item.icon" :size="16" />
          <span class="clipboard-label">{{ item.label }}</span>
        </button>
      </span>
    </div>
  </scene-stage>
</template>

<style lang="scss" scoped>
.clipboard-picture {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px;
  height: 262px;
  padding: 14px;
  box-sizing: border-box;
}

.clipboard-screen {
  height: 100%;
}

.clipboard-name {
  display: block;
  padding: 12px 15px;
  overflow: hidden;
  font-size: 14px;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.clipboard-lanes {
  position: absolute;
  inset: 60px 28px 26px;
  z-index: 1;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
}

.clipboard-lane {
  position: relative;
  height: 27px;
}

// Partagé : l'élément traverse le bord commun et se range sur l'autre écran
.clipboard-item {
  position: absolute;
  top: 0;
  left: 0;
  display: flex;
  gap: 7px;
  align-items: center;
  width: calc(50% - 32px);
  height: 27px;
  padding: 0 10px;
  border: 0;
  border-radius: 8px;
  background: v-bind("colors.tint");
  color: v-bind("colors.muted");
  font: inherit;
  font-size: 12.5px;
  font-weight: 500;
  cursor: pointer;
  transition:
    left 0.55s cubic-bezier(0.3, 0.75, 0.25, 1),
    background 0.4s ease,
    color 0.4s ease;

  &:disabled {
    cursor: default;
  }

  &:focus-visible {
    outline: 2px solid v-bind("colors.accent");
    outline-offset: 2px;
  }
}

.clipboard-item--crossed {
  left: calc(50% + 32px);
  background: rgba(255, 255, 255, 0.2);
  color: v-bind("colors.onLit");
}

.clipboard-label {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

@media (prefers-reduced-motion: reduce) {
  .clipboard-item {
    transition: none;
  }
}
</style>
