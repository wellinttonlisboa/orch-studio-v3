import { X } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { AttentionItem } from "@/domain/notifications/attentionItem";
import type { Project } from "@/domain/project/project";
import { iconOf } from "@/domain/project/projectIcon";
import { RowsEnd } from "@/presentation/components/RowsEnd";
import { Button } from "@/presentation/components/ui/button";
import { ProjectTile } from "@/presentation/components/ui/project-tile";
import { AnswerItem } from "@/presentation/features/projects/answers/AnswerItem";
import { useMoreRows } from "@/presentation/hooks/useMoreRows";

const FEW = 5;

type ProjectAnswersProps = {
  project: Project;
  items: AttentionItem[];
  onClose: () => void;
};

/** Everything that waits for the person in a project, to answer without going there. */
export function ProjectAnswers({ project, items, onClose }: ProjectAnswersProps) {
  const { t } = useTranslation();
  const more = useMoreRows(items.length, FEW);
  return (
    <div data-testid="project-answers">
      <header className="flex items-center gap-2.5 border-b border-border-hairline py-2 pr-2 pl-4 text-[13px]">
        <ProjectTile icon={iconOf(project)} size="sm" />
        <b className="truncate font-semibold">{project.displayName}</b>
        <span className="flex-1 truncate text-text-muted">
          {t("projects.state.waiting", { count: items.length })}
        </span>
        <Button size="icon-xs" variant="ghost" aria-label={t("common.close")} onClick={onClose}>
          <X aria-hidden />
        </Button>
      </header>
      <ul className="max-h-[min(560px,65vh)] divide-y divide-border-hairline overflow-y-auto">
        {items.slice(0, more.shown).map((item) => (
          <AnswerItem key={item.id} item={item} />
        ))}
      </ul>
      <RowsEnd {...more} className="border-t border-border-hairline px-4 py-2.5" />
    </div>
  );
}
