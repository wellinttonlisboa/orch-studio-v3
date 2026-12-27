import { useTranslation } from "react-i18next";
import type { IssueSummary } from "@/domain/issue/issue";
import { IssueStateMark } from "@/presentation/components/common/IssueStateMark";
import { Table, TableCell, TableHead } from "@/presentation/components/ui/table";
import { IssueCardAction } from "@/presentation/features/issues/IssueCardAction";
import { cn } from "@/presentation/lib/cn";

type IssueTableProps = {
  projectId: string;
  issues: IssueSummary[];
  /** Number of the issue that is open beside the list. */
  shown: number | null;
  onShow: (number: number) => void;
};

export function IssueTable({ projectId, issues, shown, onShow }: IssueTableProps) {
  const { t } = useTranslation();
  return (
    <div className="overflow-hidden rounded-xl border border-border-hairline bg-surface-elevated">
      <Table>
        <thead>
          <tr>
            <TableHead className="w-20 pt-2 pl-4">{t("issues.column.number")}</TableHead>
            <TableHead className="pt-2">{t("issues.column.title")}</TableHead>
            <TableHead className="pt-2">{t("issues.filter.kind")}</TableHead>
            <TableHead className="pt-2">{t("issues.filter.state")}</TableHead>
            <TableHead className="pt-2">{t("issues.filter.person")}</TableHead>
            <TableHead className="pt-2 pr-4 text-right">{t("issues.column.card")}</TableHead>
          </tr>
        </thead>
        <tbody>
          {issues.map((issue) => (
            <tr
              key={issue.number}
              data-testid={`issue-${issue.number}`}
              className={cn(
                "h-[46px]",
                issue.number === shown &&
                  "bg-surface-interactive shadow-[inset_3px_0_0_var(--accent-brand)]",
              )}
            >
              <TableCell className="pl-4 font-mono text-xs text-text-muted">
                #{issue.number}
              </TableCell>
              <TableCell className="w-full max-w-0">
                <button
                  type="button"
                  className="block w-full truncate rounded text-left text-sm font-medium outline-none hover:underline focus-visible:ring-2 focus-visible:ring-ring"
                  title={issue.title}
                  aria-pressed={issue.number === shown}
                  onClick={() => onShow(issue.number)}
                >
                  {issue.title}
                </button>
              </TableCell>
              <TableCell className="text-[13px] text-text-secondary">{issue.kind}</TableCell>
              <TableCell>
                <IssueStateMark state={issue.state} />
              </TableCell>
              <TableCell
                className={cn(
                  "max-w-40 truncate text-[13px]",
                  issue.assignee ? "text-text-secondary" : "text-text-muted",
                )}
              >
                {issue.assignee ?? t("issues.filter.nobody")}
              </TableCell>
              <TableCell className="pr-4 text-right whitespace-nowrap">
                <IssueCardAction projectId={projectId} issue={issue} />
              </TableCell>
            </tr>
          ))}
        </tbody>
      </Table>
    </div>
  );
}
