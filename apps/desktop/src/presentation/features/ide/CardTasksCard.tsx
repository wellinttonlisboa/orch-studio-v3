import { useTranslation } from "react-i18next";
import { useCardTaskPrompts } from "@/application/useCases/cardOrchestration/useCardTaskPrompts";
import { Card } from "@/presentation/components/ui/card";
import { Checkbox } from "@/presentation/components/ui/checkbox";

type CardTasksCardProps = {
  projectId: string;
  cardId: string;
};

export function CardTasksCard({ projectId, cardId }: CardTasksCardProps) {
  const { t } = useTranslation();
  const tasks = useCardTaskPrompts(projectId, cardId).data ?? [];
  const done = tasks.filter((task) => task.checked).length;

  return (
    <Card className="min-h-0 flex-1 gap-1.5 rounded-lg border border-border-hairline bg-surface-elevated p-2.5 shadow-none">
      <div className="flex items-center justify-between text-[10.5px] font-semibold tracking-wide text-text-muted uppercase">
        <span>{t("ide.tasks.title")}</span>
        <span>{t("ide.tasks.count", { done, total: tasks.length })}</span>
      </div>
      <ul className="flex flex-col gap-1.5 text-[11.5px]">
        {tasks.map((task) => (
          <li key={task.id} className="flex items-center gap-1.5">
            <Checkbox checked={task.checked} disabled aria-label={task.title} />
            <span className={task.checked ? "text-text-primary" : "text-text-muted"}>
              {task.title}
            </span>
          </li>
        ))}
      </ul>
    </Card>
  );
}
