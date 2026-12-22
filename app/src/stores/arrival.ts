import { defineStore } from "pinia";
import { useAppMessage } from "@/composables/useAppMessage";
import { useLoader } from "@/composables/useLoader";
import { daemonClient, errorMessage } from "@/utils/daemonClient";
import type { ArrivalTest } from "@/types/Arrival";

/** Commande qui choisit où le curseur arrive sur cette machine */
export const useArrivalStore = defineStore("arrival", () => {
  const message = useAppMessage();
  const testing = useLoader();

  /** Renvoie `null` si Baskul n'a pas pu faire l'essai */
  async function test(command: string) {
    let result: ArrivalTest | null = null;
    try {
      result = await testing.run(() => daemonClient.testArrivalCommand(command));
    } catch (error) {
      message.error(errorMessage(error));
    }
    return result;
  }

  return { testing, test };
});
