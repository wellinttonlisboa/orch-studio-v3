import { useNavigate } from "@tanstack/react-router";
import { useEffect } from "react";
import { navigateShellHref } from "@/presentation/features/ide/navigateShellHref";
import { useEditorSplitStore } from "@/stores/editorSplitStore";
import { useIdeStore } from "@/stores/ideStore";
import { useShellNavStore } from "@/stores/shellNavStore";
import { useUiStore } from "@/stores/uiStore";
import { useWorkbenchStore } from "@/stores/workbenchStore";

export function IdeShortcuts() {
  const openComposer = useIdeStore((s) => s.openComposer);
  const cardId = useIdeStore((s) => s.selectedCardId);
  const setRightOpen = useIdeStore((s) => s.setRightOpen);
  const rightOpen = useIdeStore((s) => s.rightOpen);
  const sidebarMode = useUiStore((s) => s.sidebarMode);
  const setSidebarMode = useUiStore((s) => s.setSidebarMode);
  const split = useEditorSplitStore((s) => s.split);
  const goBack = useShellNavStore((s) => s.goBack);
  const goForward = useShellNavStore((s) => s.goForward);
  const closeTopPanel = useShellNavStore((s) => s.closeTopPanel);
  const navigate = useNavigate();

  useEffect(() => {
    const walk = (href: string | null) => {
      if (href) {
        navigateShellHref(navigate as never, href);
      }
    };
    const onKey = (event: KeyboardEvent) => {
      const mod = event.metaKey || event.ctrlKey;
      if (event.key === "Escape") {
        if (document.querySelector("[role='dialog'], [data-slot='dialog-content']")) {
          return;
        }
        event.preventDefault();
        walk(closeTopPanel());
        return;
      }
      if (mod && !event.altKey && !event.shiftKey && event.key.toLowerCase() === "n") {
        event.preventDefault();
        openComposer("chat");
        return;
      }
      if (mod && event.altKey && event.key === "1") {
        event.preventDefault();
        openComposer("card");
        return;
      }
      if (mod && event.altKey && event.key === "2") {
        event.preventDefault();
        openComposer("chat");
        return;
      }
      if (mod && event.altKey && event.key === "3") {
        event.preventDefault();
        openComposer("quick_task");
        return;
      }
      if (mod && event.key === "[") {
        event.preventDefault();
        walk(goBack());
        return;
      }
      if (mod && event.key === "]") {
        event.preventDefault();
        walk(goForward());
        return;
      }
      if (mod && event.key === "\\") {
        event.preventDefault();
        split(cardId, "right", { kind: "diff", cardId, path: null });
        return;
      }
      if (event.ctrlKey && !event.metaKey && (event.key === "`" || event.code === "Backquote")) {
        event.preventDefault();
        const workbench = useWorkbenchStore.getState();
        workbench.setBottomOpen(!workbench.bottomOpen);
        return;
      }
      if (mod && !event.altKey && event.key.toLowerCase() === "b") {
        event.preventDefault();
        setSidebarMode(sidebarMode === "expanded" ? "rail" : "expanded");
        return;
      }
      if (mod && event.altKey && event.key.toLowerCase() === "b") {
        event.preventDefault();
        setRightOpen(!rightOpen);
      }
    };
    window.addEventListener("keydown", onKey, { capture: true });
    return () => window.removeEventListener("keydown", onKey, { capture: true });
  }, [
    cardId,
    closeTopPanel,
    goBack,
    goForward,
    navigate,
    openComposer,
    rightOpen,
    setRightOpen,
    setSidebarMode,
    sidebarMode,
    split,
  ]);

  return null;
}
