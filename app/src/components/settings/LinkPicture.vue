<script setup lang="ts">
import { computed } from "vue";
import { IconLock, IconLockOpen2 } from "@tabler/icons-vue";
import HIcon from "@/components/c/hIcon.vue";
import SceneScreen from "@/components/scene/SceneScreen.vue";
import SceneStage from "@/components/scene/SceneStage.vue";
import { useMachines } from "@/composables/useMachines";
import { useSceneColors } from "@/composables/useSceneColors";

const { address, isSafe } = defineProps<{
  /** Adresse où se joignent les machines */
  address: string;
  /** Secret assez long */
  isSafe: boolean;
}>();

const MAX_PEERS = 3;

const colors = useSceneColors();
const { self, peers, isConnected, isHere, activePeer } = useMachines();

const shownPeers = computed(() => peers.value.slice(0, MAX_PEERS));
const hiddenCount = computed(() => peers.value.length - shownPeers.value.length);
</script>

<template>
  <scene-stage class="link-picture">
    <span class="link-side">
      <scene-screen class="link-screen" :is-lit="isHere || !isConnected">
        <span class="link-label">
          <span class="link-name">{{ self.name }}</span>
          <span class="link-address mono">{{ address }}</span>
        </span>
      </scene-screen>
    </span>
    <span :class="['link-wire', { 'link-wire--live': isConnected }]">
      <span class="link-pulse" />
      <span class="link-pulse link-pulse--back" />
      <span :class="['link-lock', { 'link-lock--open': !isSafe }]">
        <h-icon :component="isSafe ? IconLock : IconLockOpen2" :size="18" />
      </span>
    </span>
    <transition mode="out-in" name="fade">
      <span v-if="isConnected" class="link-side link-side--peers">
        <scene-screen
          v-for="peer in shownPeers"
          :key="peer.name"
          :class="['link-screen', { 'link-screen--small': peers.length > 1 }]"
          :is-lit="peer.name === activePeer?.name">
          <span class="link-label">
            <span class="link-name">{{ peer.name }}</span>
          </span>
        </scene-screen>
        <span v-if="hiddenCount" class="link-more">+{{ hiddenCount }}</span>
      </span>
      <span v-else class="link-side">
        <span class="link-radar">
          <span class="link-ring" />
          <span class="link-ring link-ring--late" />
          <scene-screen class="link-screen" is-offline>
            <span class="link-label">
              <span class="link-name">{{ $t("settings.connection.pictureSearching") }}</span>
            </span>
          </scene-screen>
        </span>
      </span>
    </transition>
  </scene-stage>
</template>

<style lang="scss" scoped>
.link-picture {
  display: grid;
  grid-template-columns: auto minmax(60px, 220px) auto;
  align-items: center;
  justify-content: center;
  min-height: 176px;
  padding: 16px;
}

.link-side {
  display: flex;
  flex-direction: column;
  gap: 8px;
  align-items: center;
}

.link-screen {
  width: 150px;
  height: 94px;
}

.link-screen--small {
  height: 44px;
}

.link-label {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 11px 13px;
}

.link-name {
  overflow: hidden;
  font-size: 14px;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.link-address {
  font-size: 12px;
  opacity: 0.75;
}

.link-more {
  color: v-bind("colors.muted");
  font-size: 12px;
}

.link-wire {
  position: relative;
  height: 40px;

  &::before {
    content: "";
    position: absolute;
    top: 19px;
    right: 6px;
    left: 6px;
    border-top: 2px dashed v-bind("colors.line");
  }
}

.link-wire--live::before {
  border-top-style: solid;
  border-top-color: v-bind("colors.accent");
}

.link-lock {
  position: absolute;
  top: 2px;
  left: calc(50% - 18px);
  display: grid;
  width: 36px;
  height: 36px;
  place-items: center;
  box-sizing: border-box;
  border: 2px solid v-bind("colors.accent");
  border-radius: 50%;
  background: v-bind("colors.surface");
  color: v-bind("colors.accent");
}

.link-lock--open {
  border-style: dashed;
}

.link-pulse {
  position: absolute;
  top: 16px;
  left: 0;
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: v-bind("colors.accent");
  opacity: 0;
}

.link-wire--live .link-pulse {
  animation: link-travel 2.4s linear infinite;
}

.link-wire--live .link-pulse--back {
  animation-direction: reverse;
  animation-delay: 1.2s;
}

.link-radar {
  position: relative;
}

.link-ring {
  position: absolute;
  inset: 0;
  border: 1.5px solid v-bind("colors.accent");
  border-radius: 14px;
  animation: link-search 2.6s ease-out infinite;
}

.link-ring--late {
  animation-delay: 1.3s;
}

@keyframes link-travel {
  0% {
    left: 0;
    opacity: 0;
  }

  12%,
  88% {
    opacity: 1;
  }

  100% {
    left: calc(100% - 8px);
    opacity: 0;
  }
}

@keyframes link-search {
  0% {
    transform: scale(0.96);
    opacity: 0.7;
  }

  100% {
    transform: scale(1.3, 1.45);
    opacity: 0;
  }
}

@media (prefers-reduced-motion: reduce) {
  .link-wire--live .link-pulse,
  .link-ring {
    animation: none;
  }
}
</style>
