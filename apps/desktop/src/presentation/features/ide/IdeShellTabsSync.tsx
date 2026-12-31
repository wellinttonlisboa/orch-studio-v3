import { useNavigate, useRouterState } from "@tanstack/react-router";
import { useEffect, useState } from "react";
import { shellTabFromLocation } from "@/domain/ide/shellTab";
import { navigateShellHref } from "@/presentation/features/ide/navigateShellHref";
import { useShellTabStore } from "@/stores/shellTabStore";

const BOOT_KEY = "code-studio-shell-boot";

function searchOf(searchKey: string): Record<string, unknown> {
  const parsed: unknown = JSON.parse(searchKey);
  if (parsed && typeof parsed === "object" && !Array.isArray(parsed)) {
    return parsed as Record<string, unknown>;
  }
  return {};
}

/** Keeps the editor tabs in step with the route, and restores them on relaunch. */
export function IdeShellTabsSync() {
  const navigate = useNavigate();
  const pathname = useRouterState({ select: (state) => state.location.pathname });
  const searchKey = useRouterState({
    select: (state) => JSON.stringify(state.location.search ?? {}),
  });
  const open = useShellTabStore((s) => s.open);
  const tabs = useShellTabStore((s) => s.tabs);
  const activeId = useShellTabStore((s) => s.activeId);
  const [hydrated, setHydrated] = useState(() => useShellTabStore.persist.hasHydrated());

  useEffect(() => {
    if (hydrated) {
      return;
    }
    return useShellTabStore.persist.onFinishHydration(() => {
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
    const active = tabs.find((tab) => tab.id === activeId);
    if ((pathname === "/" || pathname === "") && active && active.href !== "/") {
      navigateShellHref(navigate as never, active.href);
    }
  }, [activeId, hydrated, navigate, pathname, tabs]);

  useEffect(() => {
    if (!hydrated) {
      return;
    }
    open(shellTabFromLocation({ pathname, search: searchOf(searchKey) }));
  }, [hydrated, open, pathname, searchKey]);

  return null;
}
