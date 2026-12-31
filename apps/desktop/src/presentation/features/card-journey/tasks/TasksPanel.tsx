import { ListChecks } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useCardTaskPrompts } from "@/application/useCases/cardOrchestration/useCardTaskPrompts";
import { Segmented } from "@/presentation/components/ui/segmented";
import { CardDocument } from "@/presentation/features/card-journey/documents/CardDocument";
import { TaskList } from "@/presentation/features/card-journey/tasks/TaskList";
import { TaskPromptView } from "@/presentation/features/card-journey/tasks/TaskPromptView";

type TasksPanelProps = { projectId: string; cardId: string };

/** The tasks of the card and what the agent receives for each one, before it touches the code. */
export function TasksPanel({ projectId, cardId }: TasksPanelProps) {
  const { t } = useTranslation();
  const query = useCardTaskPrompts(projectId, cardId);
  const [view, setView] = useState<"prompts" | "document">("prompts");
  const [pickedId, setPickedId] = useState<string | null>(null);
  const tasks = query.data ?? [];
  const task =
    tasks.find((own) => own.id === pickedId) ?? tasks.find((own) => !own.checked) ?? tasks[0];

  if (query.isLoading) {
    return <p className="text-sm text-text-secondary">{t("state.loading")}</p>;
  }
  if (query.isError) {
    return <p className="text-sm text-destructive">{t("specKit.tasks.loadError")}</p>;
  }
  const document = (
    <CardDocument
      projectId={projectId}
      cardId={cardId}
      path="tasks.md"
      testId="card-tasks-document"
    />
  );
  return (
    <div className="space-y-3" data-testid="card-tasks">
      {task ? (
        <>
          <div className="flex items-center justify-between gap-3">
            <p className="flex items-center gap-2 text-[13px] text-text-secondary tabular-nums">
              <ListChecks className="size-4" aria-hidden />
              {t("specKit.tasks.summary", {
                completed: tasks.filter((own) => own.checked).length,
                total: tasks.length,
              })}
            </p>
            <Segmented
              label={t("cardTasks.view.label")}
              options={[
                { value: "prompts", label: t("cardTasks.view.prompts") },
                { value: "document", label: "tasks.md" },
              ]}
              value={view}
              onChange={setView}
              data-testid="card-tasks-view"
            />
          </div>
          {view === "document" ? (
            document
          ) : (
            <div className="@container min-w-0">
              <div className="grid items-start gap-4 @min-[720px]:grid-cols-[minmax(280px,2fr)_minmax(0,3fr)]">
                <TaskList
                  projectId={projectId}
                  cardId={cardId}
                  tasks={tasks}
                  shownId={task.id}
                  onPick={setPickedId}
                />
                <TaskPromptView
                  key={task.id}
                  projectId={projectId}
                  cardId={cardId}
                  task={task}
                  onEditTasks={() => setView("document")}
                />
              </div>
            </div>
          )}
        </>
      ) : (
        document
      )}
    </div>
  );
}
