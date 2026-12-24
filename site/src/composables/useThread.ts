import { inject, onBeforeUnmount, onMounted, provide, type InjectionKey, type Ref } from "vue";

export type ThreadSide = "left" | "right";

interface ThreadStop {
  section: HTMLElement;
  side: ThreadSide;
}

type ThreadStops = Set<ThreadStop>;

const THREAD: InjectionKey<ThreadStops> = Symbol("thread");

/** Les sections que longe la ligne qui descend la page. */
export function provideThread() {
  const stops: ThreadStops = new Set();
  provide(THREAD, stops);
  return stops;
}

export function useThreadStop(sectionRef: Readonly<Ref<HTMLElement | null>>, side: ThreadSide) {
  const stops = inject(THREAD)!;
  let stop: ThreadStop | undefined;

  onMounted(() => {
    if (sectionRef.value) {
      stop = { section: sectionRef.value, side };
      stops.add(stop);
    }
  });

  onBeforeUnmount(() => {
    if (stop) {
      stops.delete(stop);
    }
  });
}
