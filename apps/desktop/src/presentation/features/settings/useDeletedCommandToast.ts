import { useTranslation } from "react-i18next";
import { toast } from "sonner";

/** Tells that a command was deleted, and offers to bring it back. */
export function useDeletedCommandToast() {
  const { t } = useTranslation();
  return (name: string, restore: () => void) =>
    toast.success(t("settings.commands.deleted", { name }), {
      action: { label: t("settings.undo"), onClick: restore },
    });
}
