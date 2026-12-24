import { onBeforeUnmount, onMounted, ref, type Ref } from "vue";

/** Passe à `true` la première fois que l'élément est assez visible. */
export function useFirstView(areaRef: Readonly<Ref<Element | null>>, threshold: number) {
  const isSeen = ref(false);
  let observer: IntersectionObserver | undefined;

  onMounted(() => {
    if (areaRef.value) {
      observer = new IntersectionObserver(
        ([entry]) => {
          if (entry.isIntersecting) {
            isSeen.value = true;
            observer?.disconnect();
          }
        },
        { threshold }
      );
      observer.observe(areaRef.value);
    }
  });

  onBeforeUnmount(() => observer?.disconnect());

  return isSeen;
}
