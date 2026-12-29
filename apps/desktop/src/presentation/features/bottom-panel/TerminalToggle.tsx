import { useCallback, useEffect } from "react";
import { useTranslation } from "react-i18next";
import { TerminalPanelIcon } from "@/presentation/components/icons/TerminalPanelIcon";
import { PanelToggle } from "@/presentation/components/PanelToggle";
import { useBottomPanel } from "@/presentation/features/bottom-panel/bottomPanelContext";
import { useBottomTerminals } from "@/presentation/features/bottom-panel/useBottomTerminals";
import { useWorkbenchStore } from "@/stores/workbenchStore";

/** The button of the top bar, and the shortcut that does the same. */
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
    <PanelToggle
      icon={TerminalPanelIcon}
      label={t("terminal.name")}
      open={open}
      count={terminals.length}
      shortcut="Ctrl+`"
      onToggle={toggle}
      data-testid="terminal-toggle"
    />
  );
}
