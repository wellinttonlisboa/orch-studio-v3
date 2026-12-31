import { useNavigate, useRouterState } from "@tanstack/react-router";
import { useEffect, useState } from "react";
import { navigateShellHref } from "@/presentation/features/ide/navigateShellHref";
import { useShellNavStore } from "@/stores/shellNavStore";

const BOOT_KEY = "code-studio-shell-boot";

function searchOf(searchKey: string): Record<string, unknown> {
  const parsed: unknown = JSON.parse(searchKey);
  if (parsed && typeof parsed === "object" && !Array.isArray(parsed)) {
    return parsed as Record<string, unknown>;
  }
  return {};
}

/** Keeps stacked panels and history in step with the route, and restores them on relaunch. */
export function IdeShellNavSync() {
  const navigate = useNavigate();
  const pathname = useRouterState({ select: (state) => state.location.pathname });
  const searchKey = useRouterState({
    select: (state) => JSON.stringify(state.location.search ?? {}),
  });
  const applyLocation = useShellNavStore((s) => s.applyLocation);
  const panels = useShellNavStore((s) => s.panels);
  const [hydrated, setHydrated] = useState(() => useShellNavStore.persist.hasHydrated());

  useEffect(() => {
    if (hydrated) {
      return;
    }
    return useShellNavStore.persist.onFinishHydration(() => {
      setHydrated(true);
    });
  }, [hydrated]);

  useEffect(() => {
    if (!hydrated) {
      return;
    }
    if (window.sessionStorage.getItem(BOOT_KEY)) {
      return;
    }
    window.sessionStorage.setItem(BOOT_KEY, "1");
    const top = panels[panels.length - 1];
    if ((pathname === "/" || pathname === "") && top && top.href !== "/") {
      navigateShellHref(navigate as never, top.href);
    }
  }, [hydrated, navigate, panels, pathname]);

  useEffect(() => {
    if (!hydrated) {
      return;
    }
    applyLocation(pathname, searchOf(searchKey));
  }, [applyLocation, hydrated, pathname, searchKey]);

  return null;
}
