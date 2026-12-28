import { useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import type { AgentStanding } from "@/domain/agent/agentUpdate";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { useCliName } from "@/presentation/hooks/useCliName";

type AgentUpdateOutputProps = {
  /** Closed without it, and when its update is over. */
  standing: AgentStanding | undefined;
  onClose: () => void;
};

/** What the command of an update writes, while it runs. */
export function AgentUpdateOutput({ standing, onClose }: AgentUpdateOutputProps) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const end = useRef<HTMLDivElement>(null);
  const update = standing?.update;
  const lines = update?.output.length;
  // biome-ignore lint/correctness/useExhaustiveDependencies: each new line goes to the end.
  useEffect(() => end.current?.scrollIntoView?.({ block: "nearest" }), [lines]);
  return (
    <Dialog open={Boolean(update)} onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>
            {t("agentUpdates.outputTitle", { name: cliName(standing?.kind ?? "") })}
          </DialogTitle>
          <DialogDescription className="font-mono text-xs">{standing?.command}</DialogDescription>
        </DialogHeader>
        <div className="max-h-80 overflow-auto rounded-lg border border-border-hairline bg-surface-docked p-3">
          <pre className="font-mono text-xs whitespace-pre-wrap text-text-secondary">
            {update?.output.join("\n") || t("agentUpdates.noOutput")}
          </pre>
          <div ref={end} />
        </div>
      </DialogContent>
    </Dialog>
  );
}
