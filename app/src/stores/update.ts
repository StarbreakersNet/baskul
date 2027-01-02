import { defineStore } from "pinia";
import { computed, ref } from "vue";
import { useAppMessage } from "@/composables/useAppMessage";
import { useLoader } from "@/composables/useLoader";
import { useStatusStore } from "@/stores/status";
import { daemonClient, errorMessage } from "@/utils/daemonClient";
import type { UpdateInfo } from "@/types/Update";

// La recherche continue dans Baskul après la réponse : son état arrive ensuite avec celui de Baskul
const CHECK_FEEDBACK_MS = 1500;

export const useUpdateStore = defineStore("update", () => {
  const message = useAppMessage();
  const statusStore = useStatusStore();

  const lastCheck = ref<UpdateInfo | null>(null);
  const checking = useLoader();
  const launching = useLoader();
  const goingBack = useLoader();

  const info = computed<UpdateInfo | null>(() => statusStore.status?.update ?? lastCheck.value);

  const all = computed(() => statusStore.status?.update_all ?? null);
  const isUpdatingAll = computed(() =>
    ["preparing", "installing"].includes(all.value?.phase ?? "")
  );

  async function check() {
    await checking.run(async () => {
      try {
        lastCheck.value = await daemonClient.checkUpdate();
      } catch (error) {
        message.error(errorMessage(error));
      }
      await new Promise(resolve => setTimeout(resolve, CHECK_FEEDBACK_MS));
    });
  }

  /** Renvoie `true` si l'installation a démarré : Baskul redémarre ensuite */
  async function install() {
    let started = false;
    try {
      await daemonClient.installUpdate();
      started = true;
    } catch (error) {
      message.error(errorMessage(error));
    }
    return started;
  }

  async function installAll() {
    await launching.run(async () => {
      try {
        await daemonClient.updateAll();
        await statusStore.poll();
      } catch (error) {
        message.error(errorMessage(error));
      }
    });
  }

  /** Le téléchargement continue dans Baskul après la réponse, puis Baskul redémarre */
  async function goBack() {
    await goingBack.run(async () => {
      try {
        await daemonClient.goBack();
        await statusStore.poll();
      } catch (error) {
        message.error(errorMessage(error));
      }
    });
  }

  return {
    info,
    all,
    isUpdatingAll,
    checking,
    launching,
    goingBack,
    check,
    install,
    installAll,
    goBack,
  };
});
