import { useTranslation } from "react-i18next";
import type { Terminal } from "@/domain/terminal/terminal";
import { Button } from "@/presentation/components/ui/button";

type EndedTerminalProps = {
  terminal: Terminal;
  busy: boolean;
  onAgain: () => void;
  onClose: () => void;
};

/** The shell ended, and what it wrote stays to be read. */
export function EndedTerminal({ terminal, busy, onAgain, onClose }: EndedTerminalProps) {
  const { t } = useTranslation();
  return (
    <div
      role="status"
      className="flex shrink-0 items-center gap-2 border-t border-border-hairline bg-surface-elevated px-3.5 py-2 text-[13px]"
    >
      <span className="flex-1 text-text-secondary">
        {t("terminal.ended", { code: terminal.exitCode ?? "?" })}
      </span>
      <Button size="sm" variant="outline" disabled={busy} onClick={onAgain}>
        {t("terminal.again")}
      </Button>
      <Button size="sm" variant="ghost" disabled={busy} onClick={onClose}>
        {t("common.close")}
      </Button>
    </div>
  );
}
