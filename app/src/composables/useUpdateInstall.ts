import { useDialog } from "naive-ui";
import { useI18n } from "vue-i18n";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useSettingsStore } from "@/stores/settings";
import { useStatusStore } from "@/stores/status";
import { useUpdateStore } from "@/stores/update";

/** Installe la mise à jour prête ; Baskul rouvre la fenêtre une fois redémarré */
export function useUpdateInstall() {
  const settings = useSettingsStore();
  const status = useStatusStore();
  const update = useUpdateStore();
  const dialog = useDialog();
  const { t } = useI18n();

  async function installAndClose() {
    if (await update.install()) {
      await getCurrentWindow().destroy();
    }
  }

  /** Baskul redémarre : les modifications non enregistrées seraient perdues */
  function confirmRestart(action: () => Promise<void>) {
    if (settings.isDirty) {
      dialog.warning({
        title: t("update.unsavedTitle"),
        content: t("update.unsavedText"),
        positiveText: t("update.restart"),
        negativeText: t("common.cancel"),
        onPositiveClick: () => void action(),
      });
    } else {
      void action();
    }
  }

  function install() {
    confirmRestart(installAndClose);
  }

  /** La fenêtre reste ouverte pour montrer où en est chaque machine */
  function installAll() {
    confirmRestart(update.installAll);
  }

  function goBack(version: string) {
    const lines = [t("update.goBack.text")];
    if (status.status?.peers.length) {
      lines.push(t("update.goBack.others"));
    }
    if (settings.isDirty) {
      lines.push(t("update.goBack.unsaved"));
    }
    dialog.warning({
      title: t("update.goBack.title", { version }),
      content: lines.join(" "),
      positiveText: t("update.goBack.confirm", { version }),
      negativeText: t("common.cancel"),
      onPositiveClick: () => void update.goBack(),
    });
  }

  return { install, installAll, goBack };
}
