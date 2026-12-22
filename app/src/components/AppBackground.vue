<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, useTemplateRef, watch } from "vue";
import { useThemeVars } from "naive-ui";
import { useRoute } from "vue-router";
import { useMachines } from "@/composables/useMachines";
import { useBackgroundTuningStore } from "@/stores/backgroundTuning";
import { lightDot, moveFocus, type BackgroundFocus } from "@/utils/backgroundFocus";
import {
  BACKGROUND_PATTERNS,
  NEIGHBOUR_HUE,
  type BackgroundName,
  type BackgroundPalette,
  type DotInput,
} from "@/utils/backgroundPatterns";
import {
  gradientAt,
  isDarkColor,
  mixRgb,
  parseColor,
  rgbaString,
  rotateHue,
  type Rgb,
} from "@/utils/color";

const {
  pattern,
  origin = null,
  pulseColor,
  hasTrouble,
} = defineProps<{
  pattern: BackgroundName;
  /** Élément d'où part l'onde de connexion */
  origin?: HTMLElement | null;
  pulseColor: string;
  /** En attente ou en erreur : le fond prend la couleur de l'état */
  hasTrouble: boolean;
}>();

const FRAME_MS = 40;
// Cadence ralentie si une image coûte plus que cette part du temps entre deux images (grand écran)
const MAX_DRAW_SHARE = 0.4;
const MAX_FRAME_MS = 120;
const MAX_PIXEL_RATIO = 2;
const MIN_RADIUS = 0.4;
// Les points sont regroupés par teinte et par opacité : un seul remplissage par groupe
const TONE_STEPS = 12;
const ALPHA_STEPS = 16;
// Une case de la nappe de couleur (px) : le flou de la feuille de style efface les bords
const GLOW_STEP = 20;
const TROUBLE_TINT = 0.75;
// Le temps que la page suivante soit en place
const SETTLE_MS = 400;

const glowRef = useTemplateRef("glowRef");

const canvasRef = useTemplateRef("canvasRef");
const themeVars = useThemeVars();
const backgroundTuning = useBackgroundTuningStore();
const { activeKey } = useMachines();
const route = useRoute();
const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)");

const isDark = computed(() => isDarkColor(themeVars.value.bodyColor));

let palette = readPalette();
let frameId = 0;
let clock = 0;
let lastTick = 0;
let lastDraw = 0;
let frameInterval = FRAME_MS;
let isResizePending = false;
let focus: BackgroundFocus | null = null;

function readPalette(): BackgroundPalette {
  return {
    neutral: parseColor(themeVars.value.textColor3),
    accent: parseColor(themeVars.value.primaryColor),
    secondary: rotateHue(themeVars.value.primaryColor, NEIGHBOUR_HUE),
    tertiary: rotateHue(themeVars.value.primaryColor, -NEIGHBOUR_HUE),
    pulse: parseColor(pulseColor),
  };
}

function originPoint(centerX: number, centerY: number) {
  const rect = origin?.getBoundingClientRect();
  return rect
    ? { x: rect.left + rect.height / 2 - centerX, y: rect.top + rect.height / 2 - centerY }
    : null;
}

// Le plus grand des éléments marqués : l'écran actif de la page avant celui de la vignette du menu
function focusTarget() {
  const screens = [...document.querySelectorAll("[data-background-focus]")].map(element =>
    element.getBoundingClientRect()
  );
  const rect = screens.sort((a, b) => b.width - a.width)[0] ?? origin?.getBoundingClientRect();
  return rect
    ? { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 }
    : { x: window.innerWidth / 2, y: window.innerHeight / 3 };
}

function resize() {
  const canvas = canvasRef.value;
  const glow = glowRef.value;
  if (glow) {
    glow.width = Math.ceil(window.innerWidth / GLOW_STEP) + 1;
    glow.height = Math.ceil(window.innerHeight / GLOW_STEP) + 1;
    glow.style.width = `${glow.width * GLOW_STEP}px`;
  }
  if (canvas) {
    const ratio = Math.min(MAX_PIXEL_RATIO, window.devicePixelRatio || 1);
    canvas.width = Math.round(window.innerWidth * ratio);
    canvas.height = Math.round(window.innerHeight * ratio);
    // Échelle exacte après l'arrondi : un pixel CSS tombe toujours au même endroit du canevas
    canvas
      .getContext("2d")
      ?.setTransform(
        canvas.width / window.innerWidth,
        0,
        0,
        canvas.height / window.innerHeight,
        0,
        0
      );
  }
}

function patternStops() {
  const stops = BACKGROUND_PATTERNS[pattern].stops(palette);
  return hasTrouble ? stops.map(stop => mixRgb(stop, palette.pulse, TROUBLE_TINT)) : stops;
}

function drawGlow(input: DotInput, light: BackgroundFocus, stops: Rgb[]) {
  const canvas = glowRef.value;
  const context = canvas?.getContext("2d");
  if (canvas && context) {
    const centerX = Math.round(window.innerWidth / 2);
    const centerY = Math.round(window.innerHeight / 2);
    const image = context.createImageData(canvas.width, canvas.height);
    const strength = 255 * (isDark.value ? 0.48 : 0.32);
    for (let i = 0; i < canvas.width * canvas.height; i++) {
      input.x = ((i % canvas.width) + 0.5) * GLOW_STEP - centerX;
      input.y = (Math.floor(i / canvas.width) + 0.5) * GLOW_STEP - centerY;
      const { tone, glow } = lightDot(BACKGROUND_PATTERNS[pattern].dot(input), input, light);
      image.data.set([...gradientAt(stops, tone), glow * strength], i * 4);
    }
    context.putImageData(image, 0, 0);
  }
}

function addDot(
  paths: Map<number, Path2D>,
  input: DotInput,
  light: BackgroundFocus,
  centerX: number,
  centerY: number
) {
  const dot = lightDot(BACKGROUND_PATTERNS[pattern].dot(input), input, light);
  const alpha = Math.round(dot.alpha * (ALPHA_STEPS - 1));
  if (alpha > 0) {
    const key = Math.round(dot.tone * (TONE_STEPS - 1)) * ALPHA_STEPS + alpha;
    const path = paths.get(key) ?? new Path2D();
    const radius = Math.max(MIN_RADIUS, dot.size * input.spacing);
    const x = input.x + centerX;
    const y = input.y + centerY;
    if (radius < 1) {
      path.rect(x - radius, y - radius, radius * 2, radius * 2);
    } else {
      path.moveTo(x + radius, y);
      path.arc(x, y, radius, 0, Math.PI * 2);
    }
    paths.set(key, path);
  }
}

function fillPaths(context: CanvasRenderingContext2D, paths: Map<number, Path2D>, stops: Rgb[]) {
  paths.forEach((path, key) => {
    const tone = Math.floor(key / ALPHA_STEPS) / (TONE_STEPS - 1);
    context.fillStyle = rgbaString(
      gradientAt(stops, tone),
      (key % ALPHA_STEPS) / (ALPHA_STEPS - 1)
    );
    context.fill(path);
  });
}

function draw() {
  const context = canvasRef.value?.getContext("2d");
  if (context) {
    const width = window.innerWidth;
    const height = window.innerHeight;
    const spacing = backgroundTuning.tuning.spacing;
    // Grille et motif partent du centre de la fenêtre, arrondi au pixel pour garder des points nets
    const centerX = Math.round(width / 2);
    const centerY = Math.round(height / 2);
    const paths = new Map<number, Path2D>();
    const input: DotInput = {
      x: 0,
      y: 0,
      t: clock,
      now: performance.now() / 1000,
      spacing,
      isDark: isDark.value,
      origin: originPoint(centerX, centerY),
    };
    const stops = patternStops();
    const center = focus ?? { ...focusTarget(), heat: 0 };
    const light = { ...center, x: center.x - centerX, y: center.y - centerY };
    drawGlow(input, light, stops);
    for (let y = -Math.floor(centerY / spacing) * spacing; y < height - centerY; y += spacing) {
      for (let x = -Math.floor(centerX / spacing) * spacing; x < width - centerX; x += spacing) {
        input.x = x;
        input.y = y;
        addDot(paths, input, light, centerX, centerY);
      }
    }
    context.clearRect(0, 0, width, height);
    fillPaths(context, paths, stops);
  }
}

function tick(time: number) {
  if (time - lastDraw >= frameInterval) {
    const seconds = Math.min(MAX_FRAME_MS, time - lastTick) / 1000;
    const target = focusTarget();
    focus = moveFocus(focus ?? { ...target, heat: 0 }, target, seconds);
    clock += seconds * backgroundTuning.tuning.speed;
    lastTick = time;
    lastDraw = time;
    const start = performance.now();
    draw();
    const cost = performance.now() - start;
    frameInterval = Math.min(MAX_FRAME_MS, Math.max(FRAME_MS, cost / MAX_DRAW_SHARE));
  }
  frameId = requestAnimationFrame(tick);
}

function stop() {
  cancelAnimationFrame(frameId);
  frameId = 0;
}

// Arrêté quand la fenêtre est cachée ; une seule image, fixe, si le système demande moins de mouvement
function refresh() {
  stop();
  if (document.hidden || reducedMotion.matches) {
    focus = null;
    draw();
  } else {
    lastTick = performance.now();
    frameId = requestAnimationFrame(tick);
  }
}

// Une fenêtre qu'on étire envoie des dizaines d'événements : un seul nouveau dessin par image
function handleResize() {
  if (!isResizePending) {
    isResizePending = true;
    requestAnimationFrame(() => {
      isResizePending = false;
      resize();
      draw();
    });
  }
}

watch([themeVars, () => pulseColor, () => hasTrouble], () => {
  palette = readPalette();
  draw();
});

watch([() => pattern, () => backgroundTuning.tuning.spacing], () => draw());

watch([activeKey, () => route.name], () => {
  if (reducedMotion.matches) {
    window.setTimeout(draw, SETTLE_MS);
  }
});

onMounted(() => {
  resize();
  refresh();
  window.addEventListener("resize", handleResize);
  document.addEventListener("visibilitychange", refresh);
  reducedMotion.addEventListener("change", refresh);
});

onBeforeUnmount(() => {
  stop();
  window.removeEventListener("resize", handleResize);
  document.removeEventListener("visibilitychange", refresh);
  reducedMotion.removeEventListener("change", refresh);
});
</script>

<template>
  <div aria-hidden="true" class="app-background">
    <canvas ref="glowRef" class="app-background-glow" />
    <canvas ref="canvasRef" class="app-background-dots" />
  </div>
</template>

<style lang="scss" scoped>
.app-background {
  position: fixed;
  inset: 0;
  overflow: hidden;
  pointer-events: none;
}

.app-background-glow {
  position: absolute;
  top: 0;
  left: 0;
  filter: blur(14px);
}

.app-background-dots {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
}
</style>
