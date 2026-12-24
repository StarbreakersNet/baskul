import { ref, watch } from "vue";
import { useReducedMotion } from "@/composables/useReducedMotion";

/** Lecture ou pause d'une animation : à l'arrêt d'office quand le système demande moins de mouvement. */
export function usePlayback() {
  const isReduced = useReducedMotion();
  const isPlaying = ref(true);

  watch(isReduced, () => (isPlaying.value = !isReduced.value));

  return { isReduced, isPlaying };
}
