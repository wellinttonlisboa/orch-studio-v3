import { Check, ShieldAlert } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { AgentItem, AgentRequestAnswer } from "@/domain/agentRun/agentRun";
import { Button } from "@/presentation/components/ui/button";
import { Card } from "@/presentation/components/ui/card";

type ChatApprovalCardProps = {
  item: AgentItem;
  worktree: string;
  busy: boolean;
  onAnswer: (answer: AgentRequestAnswer) => void;
};

/** Inline approval. It is the same request that Needs you answers. */
export function ChatApprovalCard({ item, worktree, busy, onAnswer }: ChatApprovalCardProps) {
  const { t } = useTranslation();
  const command =
    item.kind.type === "command"
      ? item.kind.command
      : item.request?.ask.type === "permission"
        ? item.request.ask.reason
        : item.output;
  return (
    <Card
      className="flex-row items-center justify-between gap-2.5 rounded-[7px] border border-status-amber/40 border-l-[3px] border-l-status-amber bg-status-amber/10 px-2.5 py-1.5 shadow-none"
      data-testid="chat-ide-approval"
      data-item-id={item.id}
      tabIndex={-1}
    >
      <div className="min-w-0">
        <div className="flex items-center gap-1.5 text-[11px] font-semibold text-status-amber">
          <ShieldAlert className="size-3" aria-hidden />
          {t("chatIde.approval", { id: worktree })}
        </div>
        <code className="mt-0.5 inline-block rounded border border-status-amber/30 bg-surface-elevated px-1.5 py-px font-mono text-[10.5px] text-text-primary">
          {command}
        </code>
      </div>
      <div className="flex shrink-0 items-center gap-1.5">
        <Button
          type="button"
          variant="outline"
          size="xs"
          className="h-[22px] border-status-rose/40 bg-surface-elevated px-2 text-[10.5px] font-semibold text-status-rose"
          disabled={busy}
          onClick={() => onAnswer({ type: "deny" })}
          data-testid="chat-ide-deny"
        >
          {t("chatIde.deny")}
        </Button>
        <Button
          type="button"
          variant="outline"
          size="xs"
          className="h-[22px] bg-surface-elevated px-2 text-[10.5px] font-semibold"
          disabled={busy}
          onClick={() => onAnswer({ type: "allow_for_run" })}
          data-testid="chat-ide-allow-worktree"
        >
          {t("chatIde.allowWorktree")}
        </Button>
        <Button
          type="button"
          size="xs"
          className="h-[22px] px-2 text-[10.5px] font-semibold"
          disabled={busy}
          onClick={() => onAnswer({ type: "allow_once" })}
          data-testid="chat-ide-allow-once"
        >
          <Check className="size-2.5" aria-hidden />
          {t("chatIde.allowOnce")}
        </Button>
      </div>
    </Card>
  );
}
