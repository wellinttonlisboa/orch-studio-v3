import { useCallback } from "react";
import { type SideScreen, useWorkbenchStore } from "@/stores/workbenchStore";

/** Opens the panel at the right in one of the tabs that are always there. */
export function useShowInSidePanel(screen: SideScreen) {
  const setSide = useWorkbenchStore((s) => s.setSide);
  return useCallback(
    (id: string) => setSide(screen, { open: true, active: id }),
    [screen, setSide],
  );
}
