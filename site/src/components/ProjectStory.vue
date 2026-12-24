<script setup lang="ts">
import { ref, useTemplateRef } from "vue";
import AutoplayToggle from "@/components/AutoplayToggle.vue";
import FeatureSection from "@/components/FeatureSection.vue";
import ProjectStoryDrawing from "@/components/ProjectStoryDrawing.vue";
import TextLink from "@/components/TextLink.vue";
import { useDemo } from "@/composables/useDemo";
import { useFirstView } from "@/composables/useFirstView";
import { useSite } from "@/composables/useSite";
import { DESKHOP_URL } from "@/utils/links";

const DESKHOP_MARK = "{deskhop}";
/** Le texte n'a plus qu'une colonne : même seuil que $narrow */
const NARROW_WIDTH = 900;

const { text } = useSite();
const paragraphs = text.story.paragraphs.map(paragraph => paragraph.split(/({\w+})/));

const areaRef = useTemplateRef("areaRef");
const drawingRef = useTemplateRef("drawingRef");
const paragraphsRef = useTemplateRef<HTMLElement[]>("paragraphsRef");
const isSeen = useFirstView(drawingRef, 0.4);

const current = ref(0);
const isPointed = ref(false);

function showNext() {
  current.value = (current.value + 1) % paragraphs.length;
}

/** Le dernier paragraphe à avoir passé le milieu de l'écran */
function followReading() {
  const readCount = (paragraphsRef.value ?? []).filter(
    paragraph => paragraph.getBoundingClientRect().top < innerHeight / 2
  ).length;
  current.value = Math.max(0, readCount - 1);
}

const { isPlaying, elapsed, restart } = useDemo(areaRef, {
  duration: 5,
  still: 0,
  draw() {
    if (isPointed.value || !isSeen.value) {
      restart();
    }
    if (innerWidth <= NARROW_WIDTH) {
      followReading();
    }
  },
  finish: showNext,
});

function pointAt(index: number) {
  isPointed.value = true;
  current.value = index;
}

function resume() {
  isPointed.value = false;
}
</script>

<template>
  <feature-section id="story" class="project-story">
    <div ref="areaRef">
      <div class="project-story-heading">
        <h2>{{ text.story.title }}</h2>
        <div ref="drawingRef" class="project-story-stage">
          <autoplay-toggle v-model="isPlaying" class="project-story-toggle" :elapsed="elapsed" />
          <project-story-drawing
            class="project-story-scenes"
            :scene="isSeen ? current : undefined" />
        </div>
      </div>
      <div class="project-story-text">
        <p
          v-for="(parts, index) in paragraphs"
          :key="parts[0]"
          ref="paragraphsRef"
          class="project-story-paragraph"
          :class="{ 'project-story-paragraph--told': isSeen && index === current }"
          @pointerenter="pointAt(index)"
          @pointerleave="resume()">
          <template v-for="part in parts" :key="part">
            <text-link v-if="part === DESKHOP_MARK" :href="DESKHOP_URL">DeskHop</text-link>
            <span v-else v-text="part"></span>
          </template>
        </p>
        <p class="project-story-author">{{ text.story.author }}</p>
      </div>
    </div>
  </feature-section>
</template>

<style lang="scss" scoped>
@use "@/assets/variables";

.project-story {
  padding-block: clamp(80px, 11vh, 110px) clamp(64px, 9vh, 90px);
  background: variables.$sun;
}

.project-story-heading {
  display: flex;
  gap: 40px;
  align-items: flex-end;
  justify-content: space-between;
}

.project-story-stage {
  display: flex;
  flex: none;
  gap: 26px;
  align-items: flex-end;
}

.project-story-scenes {
  width: 340px;
}

.project-story-text {
  margin-top: 34px;
  columns: 2;
  column-gap: variables.$column-gap;
}

.project-story-paragraph {
  position: relative;
  margin-bottom: 14px;
  font-size: 17px;
  break-inside: avoid;

  &::before {
    content: "";
    position: absolute;
    inset: 5px auto 5px -18px;
    width: 5px;
    border-radius: 5px;
    background: variables.$ink;
    transform: scaleY(0);
    transform-origin: top;
    transition: transform 0.45s cubic-bezier(0.3, 0.8, 0.3, 1);
  }
}

.project-story-paragraph--told::before {
  transform: none;
}

.project-story-author {
  font-size: 17px;
  font-weight: 650;
}

@media (max-width: variables.$narrow) {
  // Le dessin reste en haut de l'écran pendant toute la lecture
  .project-story-heading {
    display: contents;
  }

  .project-story-stage {
    position: sticky;
    top: 0;
    z-index: 1;
    margin: 14px calc(-1 * variables.$gutter) 0;
    padding: 14px variables.$gutter 8px;
    background: linear-gradient(variables.$sun calc(100% - 12px), transparent);
  }

  .project-story-toggle {
    display: none;
  }

  .project-story-scenes {
    width: 210px;
  }

  .project-story-text {
    margin-top: 14px;
    columns: 1;
  }

  .project-story-paragraph::before {
    left: -12px;
    width: 4px;
  }
}
</style>
