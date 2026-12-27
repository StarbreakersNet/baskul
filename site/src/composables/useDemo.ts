import { ref, type Ref } from "vue";
import { useAnimation } from "@/composables/useAnimation";
import { usePlayback } from "@/composables/usePlayback";

interface DemoStep {
  /** Où en est la démonstration, en secondes */
  phase: number;
  seconds: number;
  /** Temps écoulé depuis le début, arrêté quand le système demande moins de mouvement */
  time: number;
  isReduced: boolean;
}

interface DemoOptions {
  /** En secondes */
  duration: number;
  /** Instant montré quand rien ne bouge */
  still: number;
  draw: (step: DemoStep) => void;
  finish?: () => void;
}

/** Une démonstration en boucle, qui n'avance que lorsqu'elle est à l'écran. */
export function useDemo(
  areaRef: Readonly<Ref<Element | null>>,
  { duration, still, draw, finish }: DemoOptions
) {
  const { isReduced, isPlaying } = usePlayback();
  const elapsed = ref(0);
  let phase = 0;
  let time = 0;

  function advance(seconds: number) {
    phase += seconds;
    if (phase > duration) {
      phase = 0;
      finish?.();
    }
    elapsed.value = phase / duration;
  }

  function restart() {
    phase = 0;
  }

  useAnimation(areaRef, seconds => {
    if (isPlaying.value) {
      advance(seconds);
    }
    if (!isReduced.value) {
      time += seconds;
    }
    draw({
      phase: isPlaying.value || !isReduced.value ? phase : still,
      seconds,
      time,
      isReduced: isReduced.value,
    });
  });

  return { isPlaying, elapsed, restart };
}
