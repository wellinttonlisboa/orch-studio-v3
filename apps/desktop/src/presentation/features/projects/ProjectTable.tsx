import { ArrowDown } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { ProjectOrder } from "@/domain/project/projectOrder";
import type { ProjectRow } from "@/domain/project/projectRow";
import { ProjectTableRow } from "@/presentation/features/projects/ProjectTableRow";
import type { ProjectActions } from "@/presentation/features/projects/useProjectActions";
import { cn } from "@/presentation/lib/cn";

/** The columns, and the order that the title of each one asks for. */
const COLUMNS: { id: string; order?: ProjectOrder; className?: string }[] = [
  { id: "project", order: "name", className: "pl-3.5" },
  { id: "health" },
  { id: "now", order: "waiting", className: "w-[28%]" },
  { id: "cards", order: "cards", className: "min-w-28" },
  { id: "git", className: "hidden xl:table-cell w-[15%]" },
  { id: "stack", className: "hidden xl:table-cell min-w-36" },
  { id: "opened", order: "opened", className: "hidden md:table-cell w-28" },
];

type ProjectTableProps = {
  rows: ProjectRow[];
  activeProjectId: string | null;
  order: ProjectOrder;
  onOrder: (order: ProjectOrder) => void;
  actions: ProjectActions;
};

/** The projects one under the other. The title of a column puts them in its order. */
export function ProjectTable(props: ProjectTableProps) {
  const { rows, activeProjectId, order, onOrder, actions } = props;
  const { t } = useTranslation();
  return (
    <div className="overflow-x-auto rounded-[14px] border border-border-hairline bg-surface-elevated/70">
      <table className="w-full text-[13px]">
        <thead>
          <tr className="h-9 text-left text-xs text-text-muted">
            {COLUMNS.map(({ id, order: own, className }) => (
              <th
                key={id}
                scope="col"
                className={cn("pr-4 font-semibold whitespace-nowrap", className)}
                aria-sort={own ? (own === order ? sortOf(own) : "none") : undefined}
              >
                {own ? (
                  <button
                    type="button"
                    className={cn(
                      "flex items-center gap-1 hover:text-text-primary",
                      own === order && "text-text-primary",
                    )}
                    onClick={() => onOrder(own)}
                  >
                    {t(`projects.column.${id}`)}
                    {own === order ? <ArrowDown className="size-3" aria-hidden /> : null}
                  </button>
                ) : (
                  t(`projects.column.${id}`)
                )}
              </th>
            ))}
            <th scope="col">
              <span className="sr-only">{t("projects.column.actions")}</span>
            </th>
          </tr>
        </thead>
        <tbody>
          {rows.map((row) => (
            <ProjectTableRow
              key={row.project.id}
              row={row}
              active={row.project.id === activeProjectId}
              actions={actions}
            />
          ))}
        </tbody>
      </table>
    </div>
  );
}

/** Names go from A to Z, and the rest from the most. */
function sortOf(order: ProjectOrder): "ascending" | "descending" {
  return order === "name" ? "ascending" : "descending";
}
