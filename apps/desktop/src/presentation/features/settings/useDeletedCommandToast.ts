import { useTranslation } from "react-i18next";
import { toast } from "sonner";

type Deleting = {
  name: string;
  remove: () => Promise<unknown>;
  /** Null when bringing it back would let run what nobody read here. */
  restore: (() => void) | null;
};

/**
 * Deletes a command and offers to bring it back. The row is gone by then, so what comes after
 * cannot be a callback of its mutation.
 */
export function useDeletedCommandToast() {
  const { t } = useTranslation();
  return async ({ name, remove, restore }: Deleting) => {
    try {
      await remove();
    } catch {
      // The mutation already told why.
      return;
    }
    if (restore) {
      toast.success(t("settings.commands.deleted", { name }), {
        action: { label: t("settings.undo"), onClick: restore },
      });
    }
  };
}
