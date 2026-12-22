import { computed, ref } from "vue";
import { useI18n } from "vue-i18n";
import { useLoader } from "@/composables/useLoader";
import { useSettingsStore } from "@/stores/settings";
import { useStatusStore } from "@/stores/status";
import { placeAll } from "@/utils/desk";
import { osLabel } from "@/utils/os";
import type { DeskMachine } from "@/types/Scene";

const SELF_KEY = "self";

function peerKey(name: string) {
  return `peer:${name}`;
}

/** Cette machine et les autres, placées sur le bureau, et celle où agissent le clavier et la souris */
export function useMachines() {
  const settings = useSettingsStore();
  const statusStore = useStatusStore();
  const { t } = useI18n();

  const switching = useLoader();
  const switchingTarget = ref("");

  const status = computed(() => statusStore.status);
  const isPrimary = computed(
    () => (settings.config?.role ?? status.value?.role ?? "primary") !== "secondary"
  );
  const peers = computed(() => status.value?.peers ?? []);
  const isConnected = computed(() => peers.value.length > 0);
  const selfName = computed(
    () => settings.config?.name || settings.info?.hostname || t("home.thisMachine")
  );

  const activeKey = computed(() => {
    const peer = status.value?.active_peer;
    if (isPrimary.value) {
      return peer ? peerKey(peer) : SELF_KEY;
    }
    const isHere = isConnected.value && !!status.value?.remote_active;
    const primaryKey = isConnected.value ? peerKey(peers.value[0].name) : null;
    return isHere ? SELF_KEY : primaryKey;
  });
  const isHere = computed(() => activeKey.value === SELF_KEY);

  const self = computed<DeskMachine>(() => ({
    key: SELF_KEY,
    name: selfName.value,
    detail: t("home.thisMachine"),
    os: settings.info?.os,
    x: isPrimary.value ? 0 : 1,
    y: 0,
    isOnline: !!status.value,
    target: isConnected.value && !isHere.value ? "here" : null,
  }));

  const desk = computed<DeskMachine[]>(() => {
    const others = isPrimary.value ? secondaries() : [primary()];
    return [self.value, ...(others.length ? others : [emptySeat()])];
  });

  function secondaries() {
    return placeAll(
      settings.config?.layout.machines ?? [],
      peers.value.map(peer => peer.name)
    ).map(({ name, x, y }) => machineOf(name, x, y));
  }

  function primary() {
    const [peer] = peers.value;
    return peer
      ? machineOf(peer.name, 0, 0)
      : {
          ...emptySeat(),
          name: t("home.primaryMachine"),
          detail: t("settings.layout.offline"),
          x: 0,
        };
  }

  function machineOf(name: string, x: number, y: number): DeskMachine {
    const key = peerKey(name);
    const peer = peers.value.find(candidate => candidate.name === name);
    return {
      key,
      name,
      detail: peer ? osLabel(peer.os) : t("settings.layout.offline"),
      os: peer?.os,
      x,
      y,
      isOnline: !!peer,
      target: peer && key !== activeKey.value ? name : null,
    };
  }

  function emptySeat(): DeskMachine {
    return {
      key: "empty",
      name: t("home.emptySeat"),
      detail: t("home.noClients"),
      x: 1,
      y: 0,
      isOnline: false,
      target: null,
    };
  }

  const active = computed(() => desk.value.find(machine => machine.key === activeKey.value));
  const activePeer = computed(() =>
    peers.value.find(peer => peerKey(peer.name) === activeKey.value)
  );

  async function goTo(target: string) {
    switchingTarget.value = target;
    await switching.run(async () => {
      await statusStore.switchTo(target);
      await statusStore.poll();
    });
  }

  return {
    status,
    isPrimary,
    isConnected,
    peers,
    self,
    desk,
    active,
    activeKey,
    activePeer,
    isHere,
    switching,
    switchingTarget,
    goTo,
  };
}
