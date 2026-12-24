<script setup lang="ts">
import { useTemplateRef } from "vue";
import FeatureSection from "@/components/FeatureSection.vue";
import TextLink from "@/components/TextLink.vue";
import { useFirstView } from "@/composables/useFirstView";
import { useSite } from "@/composables/useSite";
import { DESKHOP_URL } from "@/utils/links";

const DESKHOP_MARK = "{deskhop}";

const { text } = useSite();
const paragraphs = text.story.paragraphs.map(paragraph => paragraph.split(/({\w+})/));

const drawingRef = useTemplateRef("drawingRef");
const isSeen = useFirstView(drawingRef, 0.4);
</script>

<template>
  <feature-section id="story" class="project-story">
    <div class="project-story-columns">
      <div class="project-story-heading">
        <h2>{{ text.story.title }}</h2>
        <svg
          ref="drawingRef"
          class="project-story-drawing"
          :class="{ 'project-story-drawing--seen': isSeen }"
          viewBox="0 0 520 250"
          role="img"
          :aria-label="text.story.drawing">
          <g class="project-story-fill">
            <rect x="38" y="38" width="100" height="190" rx="16" fill="#5b36e8" />
            <circle cx="88" cy="74" r="13" fill="#ffd166" />
            <rect x="168" y="188" width="120" height="40" rx="10" fill="#fff" />
            <rect x="308" y="176" width="34" height="52" rx="17" fill="#fff" />
            <rect x="378" y="108" width="128" height="92" rx="12" fill="#ff7d5c" />
          </g>
          <path
            class="project-story-line"
            pathLength="1"
            d="M-40 220H30V46Q30 30 46 30H114Q130 30 130 46V220H30H160V190Q160 180 170 180H270Q280 180 280 190V210Q280 220 270 220H170Q160 220 160 210V190V220H317C306 220 300 212 300 203V185C300 174 307 168 317 168C327 168 334 174 334 185V203C334 212 328 220 317 220H364L372 194V112Q372 100 384 100H486Q498 100 498 112V192H372L356 220H514L498 192" />
        </svg>
      </div>
      <div class="project-story-text">
        <p v-for="parts in paragraphs" :key="parts[0]">
          <template v-for="part in parts" :key="part">
            <text-link v-if="part === DESKHOP_MARK" :href="DESKHOP_URL">DeskHop</text-link>
            <span v-else v-text="part"></span>
          </template>
        </p>
        <p>{{ text.story.name }}</p>
        <p class="project-story-author">{{ text.story.author }}</p>
      </div>
    </div>
  </feature-section>
</template>

<style lang="scss" scoped>
@use "@/assets/mixins";
@use "@/assets/variables";

.project-story {
  padding-block: clamp(90px, 14vh, 140px);
  background: variables.$sun;
}

.project-story-columns {
  @include mixins.columns;

  align-items: start;
}

.project-story-drawing {
  @include mixins.drawing;

  max-width: 480px;
  margin-top: 44px;
}

.project-story-line {
  @include mixins.self-drawing(3s);

  stroke: variables.$ink;
}

.project-story-fill {
  opacity: 0;
  transition: opacity 0.9s 1.6s;
}

.project-story-drawing--seen {
  .project-story-line {
    stroke-dashoffset: 0;
  }

  .project-story-fill {
    opacity: 1;
  }
}

.project-story-text p {
  margin-top: 18px;
  font-size: 20px;
}

.project-story-text p:first-child {
  margin-top: 0;
}

.project-story-text .project-story-author {
  font-weight: 650;
}
</style>
