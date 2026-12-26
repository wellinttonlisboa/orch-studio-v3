import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useSpecKitArtifact } from "@/application/useCases/specKit/useSpecKitArtifact";
import { useToggleSpecKitTask } from "@/application/useCases/specKit/useToggleSpecKitTask";
import { Checkbox } from "@/presentation/components/ui/checkbox";
import { Label } from "@/presentation/components/ui/label";

const TASKS_PATH = "tasks.md";
const TASK_LINE = /^(\s*[-*]\s+)\[([ xX])\](.*)$/;

type SpecKitTasksPanelProps = {
  projectId: string;
  cardId: string;
};

export function SpecKitTasksPanel({ projectId, cardId }: SpecKitTasksPanelProps) {
  const { t } = useTranslation();
  const tasksQuery = useSpecKitArtifact(projectId, cardId, TASKS_PATH);
  const toggleTask = useToggleSpecKitTask(projectId, cardId);
  const content = tasksQuery.data?.content ?? "";

  const rows = useMemo(() => {
    const lines = content.split("\n");
    return lines.map((line, lineIndex) => {
      const match = TASK_LINE.exec(line);
      if (!match) {
        return { kind: "text" as const, line, lineIndex };
      }
      return {
        kind: "task" as const,
        lineIndex,
        checked: match[2]?.toLowerCase() === "x",
        label: match[3]?.trim() ?? "",
      };
    });
  }, [content]);

  const summary = useMemo(() => {
    const tasks = rows.filter((r) => r.kind === "task");
    const completed = tasks.filter((r) => r.kind === "task" && r.checked).length;
    return { total: tasks.length, completed };
  }, [rows]);

  if (tasksQuery.isLoading) {
    return <p className="text-sm text-text-secondary">{t("state.loading")}</p>;
  }

  if (tasksQuery.isError) {
    return <p className="text-sm text-destructive">{t("specKit.tasks.loadError")}</p>;
  }

  return (
    <div className="space-y-3" data-testid="spec-kit-tasks-panel">
      <p className="text-xs text-text-muted tabular-nums">
        {t("specKit.tasks.summary", {
          completed: summary.completed,
          total: summary.total,
        })}
      </p>
      <ul className="space-y-2 rounded-md border border-border-hairline bg-surface-2 p-3">
        {rows.map((row) => {
          if (row.kind === "text") {
            if (!row.line.trim()) {
              return <li key={`spacer-${row.lineIndex}`} className="h-2" />;
            }
            return (
              <li
                key={`text-${row.lineIndex}`}
                className="font-mono text-xs text-text-secondary whitespace-pre-wrap"
              >
                {row.line}
              </li>
            );
          }
          const id = `spec-task-${row.lineIndex}`;
          return (
            <li key={id} className="flex items-start gap-2">
              <Checkbox
                id={id}
                checked={row.checked}
                disabled={toggleTask.isPending}
                data-testid={id}
                onCheckedChange={() => void toggleTask.mutateAsync(row.lineIndex)}
              />
              <Label htmlFor={id} className="font-mono text-xs leading-snug">
                {row.label || t("specKit.tasks.emptyLabel")}
              </Label>
            </li>
          );
        })}
      </ul>
    </div>
  );
}
