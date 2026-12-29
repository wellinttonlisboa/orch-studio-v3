import { useTranslation } from "react-i18next";
import { useToggleSpecKitTask } from "@/application/useCases/specKit/useToggleSpecKitTask";
import { type TaskPrompt, taskPhases } from "@/domain/board/taskPrompt";
import { Checkbox } from "@/presentation/components/ui/checkbox";
import { cn } from "@/presentation/lib/cn";

type TaskListProps = {
  projectId: string;
  cardId: string;
  tasks: TaskPrompt[];
  shownId: string;
  onPick: (taskId: string) => void;
};

/** The tasks in their phases. The one on screen is told apart. */
export function TaskList({ projectId, cardId, tasks, shownId, onPick }: TaskListProps) {
  const { t } = useTranslation();
  const toggle = useToggleSpecKitTask(projectId, cardId);
  return (
    <div className="overflow-hidden rounded-xl border border-border-hairline bg-surface-elevated">
      {taskPhases(tasks).map((phase) => (
        <section
          key={`${phase.name}-${phase.tasks[0]?.id}`}
          className="border-b border-border-hairline pb-1.5 last:border-b-0"
        >
          {phase.name ? (
            <h3 className="px-3 pt-2.5 pb-1 text-xs font-semibold text-text-secondary">
              {phase.name}
            </h3>
          ) : null}
          <ul>
            {phase.tasks.map((task) => (
              <li
                key={task.id}
                className={cn(
                  "flex items-start gap-2.5 px-3 text-[13px]",
                  task.id === shownId
                    ? "border-l-2 border-accent-brand bg-accent-brand/12 pl-2.5"
                    : "hover:bg-surface-interactive/50",
                )}
              >
                <Checkbox
                  className="mt-2"
                  checked={task.checked}
                  disabled={toggle.isPending}
                  aria-label={t("cardTasks.done", { task: task.id })}
                  onCheckedChange={() => toggle.mutate(task.lineIndex)}
                />
                <button
                  type="button"
                  className="flex min-w-0 flex-1 items-baseline gap-2 py-1.5 text-left"
                  aria-current={task.id === shownId}
                  data-testid={`card-task-${task.id}`}
                  onClick={() => onPick(task.id)}
                >
                  <span className="shrink-0 font-mono text-xs text-text-muted">{task.id}</span>
                  <span
                    className={cn(
                      "min-w-0 flex-1 break-words",
                      task.checked && "text-text-muted line-through",
                    )}
                  >
                    {task.title}
                  </span>
                  {task.parallel ? (
                    <span className="shrink-0 text-[11px] text-text-muted">
                      {t("cardTasks.parallel")}
                    </span>
                  ) : null}
                </button>
              </li>
            ))}
          </ul>
        </section>
      ))}
    </div>
  );
}
