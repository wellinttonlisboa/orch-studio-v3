import { Copy, Pencil } from "lucide-react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import type { TaskPrompt } from "@/domain/board/taskPrompt";
import { MarkdownText } from "@/presentation/components/common/MarkdownText";
import { Button } from "@/presentation/components/ui/button";
import { TaskGuidance } from "@/presentation/features/card-journey/tasks/TaskGuidance";

type TaskPromptViewProps = {
  projectId: string;
  cardId: string;
  task: TaskPrompt;
  onEditTasks: () => void;
};

/** What the documents say about a task, each part with where it comes from. */
export function TaskPromptView({ projectId, cardId, task, onEditTasks }: TaskPromptViewProps) {
  const { t } = useTranslation();
  const copy = () => {
    const parts = task.parts.map((own) => `${t(`cardTasks.part.${own.kind}`)}\n${own.text}`);
    void navigator.clipboard
      .writeText([`${task.id} ${task.title}`, ...parts, task.guidance].filter(Boolean).join("\n\n"))
      .then(() => toast.success(t("cardTasks.copied")));
  };
  return (
    <div className="space-y-3">
      <article
        className="rounded-xl border border-border-hairline bg-surface-elevated"
        data-testid="card-task-prompt"
      >
        <header className="flex items-start gap-3 px-4 py-3">
          <div className="min-w-0 flex-1">
            <h3 className="text-[15px] font-semibold break-words">
              {task.id} · {task.title}
            </h3>
            <p className="pt-0.5 text-[12.5px] text-text-muted">{t("cardTasks.whatAgentGets")}</p>
          </div>
          <Button size="sm" variant="outline" onClick={copy}>
            <Copy aria-hidden />
            {t("cardTasks.copy")}
          </Button>
          <Button size="sm" variant="outline" onClick={onEditTasks}>
            <Pencil aria-hidden />
            {t("specKit.artifact.edit")}
          </Button>
        </header>
        <dl>
          {task.parts
            .filter((own) => own.kind !== "task")
            .map((part) => (
              <div
                key={part.kind}
                className="grid gap-x-4 gap-y-1 border-t border-border-hairline px-4 py-3 md:grid-cols-[170px_minmax(0,1fr)]"
              >
                <dt>
                  <span className="block text-[12.5px] font-semibold">
                    {t(`cardTasks.part.${part.kind}`)}
                  </span>
                  <span className="block pt-0.5 font-mono text-[11.5px] break-words text-text-muted">
                    {[part.document, part.references.join(", ")].filter(Boolean).join(" · ")}
                  </span>
                </dt>
                <dd className="min-w-0 text-[13.5px] leading-relaxed text-text-secondary">
                  <MarkdownText text={part.text} />
                </dd>
              </div>
            ))}
        </dl>
        <TaskGuidance projectId={projectId} cardId={cardId} task={task} />
      </article>
      <p className="text-[12.5px] text-text-muted">{t("cardTasks.howItIsMade")}</p>
    </div>
  );
}
