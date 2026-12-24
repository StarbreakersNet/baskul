import { onBeforeUnmount, onMounted, type Ref } from "vue";

const MAX_SECONDS = 0.033;

/** Appelle `draw` à chaque image, tant que l'élément est à l'écran. */
export function useAnimation(
  areaRef: Readonly<Ref<Element | null>>,
  draw: (seconds: number) => void
) {
  let observer: IntersectionObserver | undefined;
  let request = 0;
  let lastTime = 0;

  function drawFrame(now: number) {
    draw(Math.min(MAX_SECONDS, (now - lastTime) / 1000));
    lastTime = now;
    request = requestAnimationFrame(drawFrame);
  }

  function handleIntersection([entry]: IntersectionObserverEntry[]) {
    cancelAnimationFrame(request);
    if (entry.isIntersecting) {
      lastTime = performance.now();
      request = requestAnimationFrame(drawFrame);
    }
  }

  onMounted(() => {
    if (areaRef.value) {
      observer = new IntersectionObserver(handleIntersection);
      observer.observe(areaRef.value);
    }
  });

  onBeforeUnmount(() => {
    observer?.disconnect();
    cancelAnimationFrame(request);
  });
}
