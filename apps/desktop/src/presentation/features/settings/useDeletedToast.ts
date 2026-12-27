import { useTranslation } from "react-i18next";
import { toast } from "sonner";

type Deleting = {
  /** What is said when it is gone. */
  told: string;
  remove: () => Promise<unknown>;
  /** Null when bringing it back would let run what nobody read here. */
  restore: (() => void) | null;
};

/**
 * Deletes something and offers to bring it back. The row is gone by then, so what comes after
 * cannot be a callback of its mutation.
 */
export function useDeletedToast() {
  const { t } = useTranslation();
  return async ({ told, remove, restore }: Deleting) => {
    try {
      await remove();
    } catch {
      // The mutation already told why.
      return;
    }
    if (restore) {
      toast.success(told, {
        action: { label: t("settings.undo"), onClick: restore },
      });
    }
  };
}
