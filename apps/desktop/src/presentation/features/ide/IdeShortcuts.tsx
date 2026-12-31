import { useNavigate } from "@tanstack/react-router";
import { useEffect } from "react";
import { navigateShellHref } from "@/presentation/features/ide/navigateShellHref";
import { useEditorSplitStore } from "@/stores/editorSplitStore";
import { useIdeStore } from "@/stores/ideStore";
import { useShellTabStore } from "@/stores/shellTabStore";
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
  const closeTab = useShellTabStore((s) => s.close);
  const activeId = useShellTabStore((s) => s.activeId);
  const navigate = useNavigate();

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      const mod = event.metaKey || event.ctrlKey;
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
      if (mod && !event.altKey && event.key.toLowerCase() === "w") {
        event.preventDefault();
        if (activeId) {
          const next = closeTab(activeId);
          if (next) {
            navigateShellHref(navigate as never, next.href);
          }
        }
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
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [
    activeId,
    cardId,
    closeTab,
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
