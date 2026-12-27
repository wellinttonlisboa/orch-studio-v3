import { PanelBottom } from "lucide-react";
import { useCallback, useEffect } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import { Kbd } from "@/presentation/components/ui/kbd";
import { useBottomPanel } from "@/presentation/features/bottom-panel/bottomPanelContext";
import { useBottomTerminals } from "@/presentation/features/bottom-panel/useBottomTerminals";
import { cn } from "@/presentation/lib/cn";
import { useWorkbenchStore } from "@/stores/workbenchStore";

/** The button of the status bar, and the shortcut that does the same. */
export function TerminalToggle() {
  const { t } = useTranslation();
  const { terminals, opening, openHere } = useBottomTerminals();
  const { page } = useBottomPanel();
  const wanted = useWorkbenchStore((s) => s.bottomOpen);
  // With nothing to show there is no panel.
  const open = wanted && (terminals.length > 0 || page !== null);
  const toggle = useCallback(() => {
    const { bottomOpen, bottomTab, showBottom, setBottomOpen } = useWorkbenchStore.getState();
    const shown =
      bottomTab?.type === "terminal" && terminals.some((own) => own.id === bottomTab.id);
    const last = terminals.at(-1);
    if (bottomOpen && shown) {
      setBottomOpen(false);
    } else if (last) {
      showBottom({ type: "terminal", id: shown ? bottomTab.id : last.id });
    } else if (!bottomOpen && page) {
      // The person hid the views of the page. A terminal is one more click away.
      setBottomOpen(true);
    } else if (!opening) {
      openHere();
    }
  }, [openHere, opening, page, terminals]);
  useEffect(() => {
    const press = (event: KeyboardEvent) => {
      // By place on the keyboard: on many layouts the backquote waits for a letter.
      if (event.ctrlKey && !event.metaKey && !event.altKey && event.code === "Backquote") {
        event.preventDefault();
        event.stopPropagation();
        toggle();
      }
    };
    // Before the terminal, which would type it.
    window.addEventListener("keydown", press, { capture: true });
    return () => window.removeEventListener("keydown", press, { capture: true });
  }, [toggle]);
  return (
    <Button
      size="xs"
      variant="ghost"
      aria-expanded={open}
      className={cn(
        "h-5 gap-1.5 px-2 text-xs font-semibold text-text-secondary",
        open && "bg-surface-interactive text-text-primary",
      )}
      data-testid="terminal-toggle"
      onClick={toggle}
    >
      <PanelBottom className="size-[13px]" aria-hidden />
      {t("terminal.name")}
      {terminals.length > 0 ? <span>{terminals.length}</span> : null}
      <Kbd>Ctrl+`</Kbd>
    </Button>
  );
}
