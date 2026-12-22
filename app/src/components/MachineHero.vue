<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { useThemeVars } from "naive-ui";
import HButton from "@/components/c/hButton.vue";
import HCard from "@/components/c/hCard.vue";
import HTag from "@/components/c/hTag.vue";
import HText from "@/components/c/hText.vue";
import ExpandTransition from "@/components/ExpandTransition.vue";
import FactStrip from "@/components/FactStrip.vue";
import KeyCaps from "@/components/KeyCaps.vue";
import DeskScene from "@/components/scene/DeskScene.vue";
import { useCurrentTime } from "@/composables/useCurrentTime";
import { useMachines } from "@/composables/useMachines";
import { useActivityStore } from "@/stores/activity";
import { useLatencyStore } from "@/stores/latency";
import { useSettingsStore } from "@/stores/settings";
import { switchesSince } from "@/utils/activity";
import { deskBounds } from "@/utils/desk";
import { shortDuration } from "@/utils/duration";
import { formatMs } from "@/utils/latency";
import { capitalize } from "@/utils/text";
import type { DeskMachine } from "@/types/Scene";
import type { Fact } from "@/types/Fact";

interface HeroAction {
  label: string;
  target: string;
  hotkey: string;
}

const CLOCK_MS = 15_000;
const SCENE_BASE_PX = 150;
const SCENE_ROW_PX = 60;

const settings = useSettingsStore();
const activity = useActivityStore();
const latency = useLatencyStore();
const themeVars = useThemeVars();
const now = useCurrentTime(CLOCK_MS);
const { t, locale } = useI18n();
const {
  status,
  isPrimary,
  isConnected,
  peers,
  desk,
  active,
  activeKey,
  activePeer,
  isHere,
  switching,
  goTo,
} = useMachines();

const sceneHeight = computed(
  () => `${SCENE_BASE_PX + SCENE_ROW_PX * Math.min(3, deskBounds(desk.value).rows)}px`
);
const hasEdges = computed(
  () =>
    !isPrimary.value || (!!settings.config?.screen.edge_switching && !status.value?.edges_paused_by)
);

const heading = computed(() => {
  if (isConnected.value) {
    return { overline: t("home.keyboardMouseOn"), title: active.value?.name ?? "", help: "" };
  }
  if (status.value?.state === "error") {
    return {
      overline: t("home.connection"),
      title: t("home.noConnection"),
      help: capitalize(status.value.detail),
    };
  }
  return {
    overline: status.value ? t("home.waiting") : t("home.starting"),
    title: isPrimary.value ? t("home.noClients") : t("home.noPrimary"),
    help: isPrimary.value ? t("home.waitingClientsHelp") : t("home.waitingPrimaryHelp"),
  };
});

const lastPeer = computed(() => {
  const last = activity.events.find(event => event.kind === "switchedTo")?.peer;
  return peers.value.find(peer => peer.name === last) ?? peers.value[0];
});

const action = computed<HeroAction | null>(() => {
  const hotkeys = settings.config?.hotkeys;
  if (!isConnected.value) {
    return null;
  }
  return isHere.value
    ? {
        label: t("home.goToName", { name: lastPeer.value.name }),
        target: lastPeer.value.name,
        hotkey: (isPrimary.value && hotkeys?.switch_to_secondary) || "",
      }
    : {
        label: isPrimary.value ? t("home.returnHere") : t("home.comeHere"),
        target: "here",
        hotkey: (isPrimary.value && hotkeys?.return_to_primary) || "",
      };
});

const facts = computed<Fact[]>(() => {
  const peer = activePeer.value ?? lastPeer.value;
  const midnight = new Date(now.value).setHours(0, 0, 0, 0);
  const switches = switchesSince(activity.events, midnight);
  const list: (Fact | null)[] = [
    latencyFact(peer?.name),
    sinceFact(peer?.since),
    isPrimary.value && peers.value.length > 1
      ? {
          key: "peers",
          value: String(peers.value.length),
          label: t("home.factPeers", peers.value.length),
        }
      : null,
    switches
      ? { key: "switches", value: String(switches), label: t("home.factSwitches", switches) }
      : null,
  ];
  return list.filter(fact => fact !== null);
});

function latencyFact(name?: string): Fact | null {
  const last = latency.peers.find(peer => peer.name === name)?.samples.at(-1);
  return last
    ? {
        key: "latency",
        value: t("network.ms", { ms: formatMs(last.ms, locale.value) }),
        label: t("home.factLatency"),
      }
    : null;
}

function sinceFact(since?: number): Fact | null {
  const value = since ? shortDuration(now.value - since) : null;
  return value ? { key: "since", value, label: t("home.factSince") } : null;
}

function handleChosen(machine: DeskMachine) {
  if (machine.target) {
    void goTo(machine.target);
  }
}
</script>

<template>
  <h-card content-style="padding: 0">
    <div class="machine-hero-head">
      <div class="machine-hero-heading">
        <transition mode="out-in" name="fade">
          <h-text :key="heading.overline" depth="3" tag="div">{{ heading.overline }}</h-text>
        </transition>
        <transition mode="out-in" name="fade">
          <h-text :key="heading.title" class="machine-hero-title" strong tag="div">
            {{ heading.title }}
          </h-text>
        </transition>
        <expand-transition>
          <h-text v-if="heading.help" depth="3" tag="div">{{ heading.help }}</h-text>
        </expand-transition>
      </div>
      <transition name="fade">
        <h-tag v-if="status?.locked" :bordered="false" round>{{ $t("home.cursorLocked") }}</h-tag>
      </transition>
      <transition mode="out-in" name="fade">
        <h-button
          v-if="action"
          :key="action.target"
          class="machine-hero-action"
          :loading="switching.loading"
          size="large"
          type="primary"
          @click="goTo(action.target)">
          {{ action.label }}
          <key-caps
            v-if="action.hotkey"
            class="machine-hero-keys"
            :hotkey="action.hotkey"
            is-quiet />
        </h-button>
      </transition>
    </div>
    <desk-scene
      :active="activeKey"
      class="machine-hero-scene"
      :has-edges="hasEdges"
      :machines="desk"
      @chosen="handleChosen($event)" />
    <expand-transition>
      <div v-if="isConnected">
        <div class="machine-hero-foot">
          <fact-strip :facts="facts" />
          <h-text class="small-text machine-hero-hint" depth="3">
            {{ $t("home.pickScreen") }}
          </h-text>
        </div>
      </div>
    </expand-transition>
  </h-card>
</template>

<style lang="scss" scoped>
.machine-hero-head {
  display: flex;
  flex-wrap: wrap;
  gap: 12px;
  align-items: center;
  padding: 18px 20px 16px;
}

.machine-hero-heading {
  flex: 1;
  min-width: 200px;
}

.machine-hero-title {
  color: v-bind("themeVars.textColor1");
  font-size: 28px;
  font-weight: 650;
  line-height: 1.2;
  overflow-wrap: anywhere;
}

.machine-hero-keys {
  margin-left: 10px;
}

.machine-hero-scene {
  height: v-bind(sceneHeight);
  margin: 0 12px 12px;
}

.machine-hero-foot {
  display: flex;
  flex-wrap: wrap;
  gap: 6px 20px;
  align-items: baseline;
  justify-content: space-between;
  padding: 2px 20px 16px;
}
</style>
