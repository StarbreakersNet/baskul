<script setup lang="ts">
import { computed, onActivated, onBeforeUnmount, onDeactivated } from "vue";
import { useI18n } from "vue-i18n";
import { useThemeVars } from "naive-ui";
import HCard from "@/components/c/hCard.vue";
import HFlex from "@/components/c/hFlex.vue";
import HTag from "@/components/c/hTag.vue";
import HText from "@/components/c/hText.vue";
import ExpandTransition from "@/components/ExpandTransition.vue";
import { useLatencyStore } from "@/stores/latency";
import { withAlpha } from "@/utils/color";
import { formatMs, latencyStats, sparklinePoints, type LinkQuality } from "@/utils/latency";

const REFRESH_MS = 2000;
const CHART_WIDTH = 300;
const CHART_HEIGHT = 44;
const QUALITY_TAGS: Record<LinkQuality, "success" | "warning" | "error"> = {
  good: "success",
  fair: "warning",
  poor: "error",
};

const latency = useLatencyStore();
const themeVars = useThemeVars();
const { locale } = useI18n();

const rows = computed(() =>
  latency.peers.map(peer => {
    const points = sparklinePoints(peer.samples, CHART_WIDTH, CHART_HEIGHT);
    return {
      name: peer.name,
      stats: latencyStats(peer.samples),
      points,
      area: `0,${CHART_HEIGHT} ${points} ${CHART_WIDTH},${CHART_HEIGHT}`,
    };
  })
);
const areaColor = computed(() => withAlpha(themeVars.value.primaryColor, 0.16));

let refreshTimer: ReturnType<typeof setInterval> | undefined;

function startRefreshing() {
  clearInterval(refreshTimer);
  void latency.refresh();
  refreshTimer = setInterval(latency.refresh, REFRESH_MS);
}

function stopRefreshing() {
  clearInterval(refreshTimer);
}

onActivated(startRefreshing);
onDeactivated(stopRefreshing);
onBeforeUnmount(stopRefreshing);
</script>

<template>
  <expand-transition>
    <div v-if="rows.length" class="network-card">
      <h-card size="small" :title="$t('network.title')">
        <expand-transition group>
          <div v-for="row in rows" :key="row.name" class="network-row">
            <h-flex align="center" justify="space-between" :size="12" :wrap="false">
              <h-text strong>{{ row.name }}</h-text>
              <transition mode="out-in" name="fade">
                <h-tag
                  v-if="row.stats"
                  :key="row.stats.quality"
                  :bordered="false"
                  class="network-value"
                  round
                  size="small"
                  :type="QUALITY_TAGS[row.stats.quality]">
                  {{ $t("network.ms", { ms: formatMs(row.stats.last, locale) }) }}
                </h-tag>
              </transition>
            </h-flex>
            <svg
              aria-hidden="true"
              class="network-chart"
              preserveAspectRatio="none"
              :viewBox="`0 0 ${CHART_WIDTH} ${CHART_HEIGHT}`">
              <polygon :fill="areaColor" :points="row.area" />
              <polyline
                fill="none"
                :points="row.points"
                :stroke="themeVars.primaryColor"
                stroke-linejoin="round"
                stroke-width="1.75"
                vector-effect="non-scaling-stroke" />
            </svg>
            <h-text v-if="row.stats" class="small-text" depth="3" tag="div">
              {{
                $t("network.summary", {
                  average: formatMs(row.stats.average, locale),
                  max: formatMs(row.stats.max, locale),
                })
              }}
            </h-text>
          </div>
        </expand-transition>
        <template #footer>
          <h-text class="small-text" depth="3">{{ $t("network.help") }}</h-text>
        </template>
      </h-card>
    </div>
  </expand-transition>
</template>

<style lang="scss" scoped>
// Écart en padding : il grandit avec la carte
.network-card {
  padding-bottom: 16px;
}

.network-row {
  padding: 4px 0 10px;
}

.network-chart {
  display: block;
  width: 100%;
  height: 44px;
  margin: 6px 0 4px;
}

.network-value {
  min-width: 64px;
  justify-content: center;
  font-variant-numeric: tabular-nums;
}
</style>
