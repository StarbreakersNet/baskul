<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { useThemeVars } from "naive-ui";
import HButton from "@/components/c/hButton.vue";
import HCard from "@/components/c/hCard.vue";
import HEmpty from "@/components/c/hEmpty.vue";
import HScrollbar from "@/components/c/hScrollbar.vue";
import HText from "@/components/c/hText.vue";
import HTime from "@/components/c/hTime.vue";
import { useCurrentTime } from "@/composables/useCurrentTime";
import { useActivityStore } from "@/stores/activity";
import { describeActivity, groupByDay, type ActivityColor } from "@/utils/activity";
import { capitalize } from "@/utils/text";

const CLOCK_MS = 15_000;
const DAY_MS = 24 * 60 * 60 * 1000;

const activity = useActivityStore();
const { t, locale } = useI18n();
const themeVars = useThemeVars();
const now = useCurrentTime(CLOCK_MS);

const dotColors = computed<Record<ActivityColor, string>>(() => ({
  success: themeVars.value.successColor,
  warning: themeVars.value.warningColor,
  error: themeVars.value.errorColor,
  info: themeVars.value.primaryColor,
  default: themeVars.value.textColor3,
}));

const days = computed(() =>
  groupByDay(activity.events).map(group => ({
    ...group,
    title: dayTitle(group.day),
    items: group.events.map(event => ({ ...event, label: describeActivity(event, locale.value) })),
  }))
);

function dayTitle(day: number) {
  const today = new Date(now.value);
  today.setHours(0, 0, 0, 0);
  let title = capitalize(
    new Intl.DateTimeFormat(locale.value, {
      weekday: "long",
      day: "numeric",
      month: "long",
    }).format(day)
  );
  if (day === today.getTime()) {
    title = t("home.today");
  } else if (day === today.getTime() - DAY_MS) {
    title = t("home.yesterday");
  }
  return title;
}
</script>

<template>
  <h-card size="small" :title="$t('home.activity')">
    <template #header-extra>
      <transition name="fade">
        <h-button v-if="activity.events.length" text type="primary" @click="activity.clear()">
          {{ $t("home.activityClear") }}
        </h-button>
      </transition>
    </template>
    <transition mode="out-in" name="fade">
      <div v-if="days.length" key="days">
        <h-scrollbar class="activity-days">
          <section v-for="group in days" :key="group.day">
            <h-text class="activity-day small-text" depth="3" tag="div">{{ group.title }}</h-text>
            <transition-group name="activity-event">
              <div v-for="item in group.items" :key="item.id" class="activity-item">
                <h-text class="activity-time" depth="3">
                  <h-time format="HH:mm" :time="item.until" />
                </h-text>
                <span class="activity-dot" :style="{ background: dotColors[item.label.color] }" />
                <span class="activity-text">
                  <h-text>{{ $t(`home.${item.label.key}`, item.label.params) }}</h-text>
                  <h-text v-if="item.count > 1" class="small-text" depth="3" tag="div">
                    <i18n-t keypath="home.activityRun" scope="global" tag="span">
                      <template #from><h-time format="HH:mm" :time="item.at" /></template>
                      <template #to><h-time format="HH:mm" :time="item.until" /></template>
                    </i18n-t>
                  </h-text>
                </span>
              </div>
            </transition-group>
          </section>
        </h-scrollbar>
      </div>
      <h-empty v-else key="empty" class="activity-empty" :description="$t('home.activityEmpty')" />
    </transition>
  </h-card>
</template>

<style lang="scss" scoped>
.activity-days {
  max-height: 380px;
}

.activity-day {
  padding: 4px 0 2px;
}

.activity-item {
  position: relative;
  display: grid;
  grid-template-columns: 48px 9px 1fr;
  gap: 10px;
  align-items: baseline;
  padding: 6px 0;

  // Le fil entre deux événements
  & + &::before {
    content: "";
    position: absolute;
    top: -9px;
    left: 62px;
    width: 1px;
    height: 17px;
    background: v-bind("themeVars.borderColor");
  }
}

.activity-time {
  font-variant-numeric: tabular-nums;
}

.activity-dot {
  width: 9px;
  height: 9px;
  border-radius: 50%;
}

.activity-text {
  min-width: 0;
}

.activity-empty {
  padding: 16px 0;
}

.activity-event-enter-active {
  transition:
    opacity 0.3s ease,
    transform 0.3s ease;
}

.activity-event-enter-from {
  opacity: 0;
  transform: translateY(-6px);
}

@media (prefers-reduced-motion: reduce) {
  .activity-event-enter-active {
    transition: none;
  }
}
</style>
