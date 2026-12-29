import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useSaveTaskGuidance } from "@/application/useCases/cardOrchestration/useSaveTaskGuidance";
import type { TaskPrompt } from "@/domain/board/taskPrompt";
import { Button } from "@/presentation/components/ui/button";
import { Label } from "@/presentation/components/ui/label";
import { Textarea } from "@/presentation/components/ui/textarea";

type TaskGuidanceProps = { projectId: string; cardId: string; task: TaskPrompt };

/** What a person wants the agent to have in mind. It stays when the documents change. */
export function TaskGuidance({ projectId, cardId, task }: TaskGuidanceProps) {
  const { t } = useTranslation();
  const save = useSaveTaskGuidance(projectId, cardId);
  const [draft, setDraft] = useState(task.guidance);
  useEffect(() => setDraft(task.guidance), [task.guidance]);
  const field = `task-guidance-${task.id}`;
  return (
    <div className="space-y-2 border-t border-border-hairline px-4 py-3">
      <Label htmlFor={field} className="text-[12.5px] font-semibold">
        {t("cardTasks.guidance")}
      </Label>
      <Textarea
        id={field}
        rows={2}
        value={draft}
        placeholder={t("cardTasks.guidancePlaceholder")}
        data-testid="card-task-guidance"
        onChange={(event) => setDraft(event.target.value)}
      />
      {draft === task.guidance ? null : (
        <Button
          size="sm"
          disabled={save.isPending}
          data-testid="card-task-guidance-save"
          onClick={() => save.mutate({ taskId: task.id, text: draft })}
        >
          {t("cardTasks.guidanceSave")}
        </Button>
      )}
    </div>
  );
}
