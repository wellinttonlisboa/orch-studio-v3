import { useTranslation } from "react-i18next";
import { toast } from "sonner";

/** Drops a choice of the project, and offers to bring it back. */
export function useBackToGeneral() {
  const { t } = useTranslation();
  return async (name: string, drop: () => Promise<unknown>, restore: () => void) => {
    try {
      await drop();
    } catch {
      // The mutation already told why.
      return;
    }
    toast.success(t("settings.wentBack", { name }), {
      action: { label: t("settings.undo"), onClick: restore },
    });
  };
}
