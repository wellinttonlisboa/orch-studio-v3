import { MessageSquare } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { MergeRequestSummary } from "@/domain/mergeRequest/mergeRequest";
import { PipelineMark } from "@/presentation/components/common/PipelineMark";
import { Table, TableCell, TableHead } from "@/presentation/components/ui/table";
import { MergeRequestCardLink } from "@/presentation/features/merge-requests/MergeRequestCardLink";
import { cn } from "@/presentation/lib/cn";

type MergeRequestTableProps = {
  mergeRequests: MergeRequestSummary[];
  /** Number of the one that is open beside the list. */
  shown: number | null;
  onShow: (number: number) => void;
};

export function MergeRequestTable({ mergeRequests, shown, onShow }: MergeRequestTableProps) {
  const { t } = useTranslation();
  const approvals = ({ given, left }: MergeRequestSummary["approvals"]) =>
    left === null ? String(given) : t("mergeRequests.approvalsOf", { given, needed: given + left });
  return (
    <div className="overflow-hidden rounded-xl border border-border-hairline bg-surface-elevated">
      <Table>
        <thead>
          <tr>
            <TableHead className="w-16 pt-2 pl-4">{t("mergeRequests.column.number")}</TableHead>
            <TableHead className="pt-2">{t("mergeRequests.column.title")}</TableHead>
            <TableHead className="pt-2">{t("mergeRequests.column.pipeline")}</TableHead>
            <TableHead className="pt-2">{t("mergeRequests.column.approvals")}</TableHead>
            <TableHead className="pt-2">{t("mergeRequests.column.author")}</TableHead>
            <TableHead className="pt-2 pr-4 text-right">{t("mergeRequests.column.card")}</TableHead>
          </tr>
        </thead>
        <tbody>
          {mergeRequests.map((own) => (
            <tr
              key={own.number}
              data-testid={`merge-request-${own.number}`}
              className={cn(
                "h-[58px]",
                own.number === shown &&
                  "bg-surface-interactive shadow-[inset_3px_0_0_var(--accent-brand)]",
              )}
            >
              <TableCell className="pl-4 font-mono text-xs text-text-muted">
                !{own.number}
              </TableCell>
              <TableCell className="w-full max-w-0">
                <button
                  type="button"
                  className="block w-full truncate rounded text-left text-sm font-medium outline-none hover:underline focus-visible:ring-2 focus-visible:ring-ring"
                  title={own.title}
                  aria-pressed={own.number === shown}
                  onClick={() => onShow(own.number)}
                >
                  {own.title}
                </button>
                <span className="flex items-center gap-3 text-xs text-text-muted">
                  {own.draft ? <span>{t("mergeRequests.state.draft")}</span> : null}
                  <span className="truncate font-mono">{own.sourceBranch}</span>
                  {own.openThreads > 0 ? (
                    <span className="flex shrink-0 items-center gap-1 text-status-amber">
                      <MessageSquare className="size-3" aria-hidden />
                      {t("mergeRequests.toSolve", { count: own.openThreads })}
                    </span>
                  ) : null}
                </span>
              </TableCell>
              <TableCell>
                <PipelineMark state={own.pipeline} />
              </TableCell>
              <TableCell className="text-[13px] whitespace-nowrap text-text-secondary">
                {approvals(own.approvals)}
              </TableCell>
              <TableCell className="max-w-36 truncate text-[13px] text-text-secondary">
                {own.author}
              </TableCell>
              <TableCell className="pr-4 text-right">
                <MergeRequestCardLink card={own.card} />
              </TableCell>
            </tr>
          ))}
        </tbody>
      </Table>
    </div>
  );
}
