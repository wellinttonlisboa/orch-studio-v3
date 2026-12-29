import { ChevronDown, ShieldAlert } from "lucide-react";
import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { useApprovalsSse } from "@/application/useCases/approvals/useApprovalsSse";
import { useDecideInteractiveApproval } from "@/application/useCases/approvals/useDecideInteractiveApproval";
import { useListInteractiveApprovals } from "@/application/useCases/approvals/useListInteractiveApprovals";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import type { InteractiveApproval } from "@/domain/permissions/interactiveApproval";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { cn } from "@/presentation/lib/cn";

const DECISION_MESSAGE = {
  approve_once: "approvals.toast.approvedOnce",
  approve_for_session: "approvals.toast.approvedSession",
  deny: "approvals.toast.denied",
} as const;

function ApprovalRow({
  item,
  onDecide,
  busy,
}: {
  item: InteractiveApproval;
  busy: boolean;
  onDecide: (approvalId: string, decision: "approve_once" | "approve_for_session" | "deny") => void;
}) {
  const { t } = useTranslation();
  return (
    <li className="rounded-md border border-border-hairline bg-surface-2 px-3 py-2 text-sm">
      <div className="flex flex-wrap items-start justify-between gap-2">
        <div className="min-w-0 space-y-1">
          <p className="font-medium text-text-primary">
            {t(`approvals.actionKind.${item.actionKind}`, { defaultValue: item.actionKind })}
            <span className="text-text-muted"> · </span>
            <span className="font-normal text-text-secondary">{item.target}</span>
          </p>
          <p className="text-xs text-text-secondary">{item.riskRationale}</p>
          <p className="font-mono text-[11px] text-text-muted">
            {item.agentProfileSlug} · {item.stage}
          </p>
        </div>
        <div className="flex shrink-0 flex-wrap gap-1">
          <Button
            type="button"
            size="sm"
            variant="outline"
            disabled={busy}
            onClick={() => onDecide(item.id, "approve_once")}
          >
            {t("approvals.action.once")}
          </Button>
          <Button
            type="button"
            size="sm"
            variant="secondary"
            disabled={busy}
            onClick={() => onDecide(item.id, "approve_for_session")}
          >
            {t("approvals.action.session")}
          </Button>
          <Button
            type="button"
            size="sm"
            variant="destructive"
            disabled={busy}
            onClick={() => onDecide(item.id, "deny")}
          >
            {t("approvals.action.deny")}
          </Button>
        </div>
      </div>
    </li>
  );
}

export function ApprovalsBanner() {
  const { t } = useTranslation();
  const { activeProjectId } = useActiveProject();
  useApprovalsSse();
  const listQuery = useListInteractiveApprovals({
    projectId: activeProjectId,
    status: "pending",
    enabled: Boolean(activeProjectId),
  });
  const decideMutation = useDecideInteractiveApproval();
  const [expanded, setExpanded] = useState(true);

  const pending = useMemo(() => listQuery.data ?? [], [listQuery.data]);

  if (!activeProjectId || pending.length === 0) {
    return null;
  }

  return (
    <div
      className="mb-4 rounded-lg border border-amber-500/25 bg-amber-500/5"
      data-testid="approvals-banner"
      tabIndex={-1}
    >
      <button
        type="button"
        className="flex w-full items-center justify-between gap-2 px-3 py-2 text-left"
        onClick={() => setExpanded((v) => !v)}
      >
        <span className="flex items-center gap-2 text-sm font-medium text-amber-950 dark:text-amber-50">
          <ShieldAlert className="size-4" aria-hidden />
          {t("approvals.banner.title")}
          <Badge variant="secondary" className="bg-amber-500/20 text-amber-950 dark:text-amber-50">
            {pending.length}
          </Badge>
        </span>
        <ChevronDown
          className={cn("size-4 transition-transform", expanded && "rotate-180")}
          aria-hidden
        />
      </button>
      {expanded ? (
        <ul className="space-y-2 border-t border-amber-500/15 px-3 py-3">
          {pending.map((item) => (
            <ApprovalRow
              key={item.id}
              item={item}
              busy={decideMutation.isPending}
              onDecide={(approvalId, decision) =>
                decideMutation.mutate(
                  { approvalId, decision },
                  { onSuccess: () => toast.success(t(DECISION_MESSAGE[decision])) },
                )
              }
            />
          ))}
        </ul>
      ) : null}
    </div>
  );
}
