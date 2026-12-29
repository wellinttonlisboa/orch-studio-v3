import { FolderPlus } from "lucide-react";
import { motion } from "motion/react";
import { useTranslation } from "react-i18next";
import {
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from "@/presentation/components/ui/empty";
import { ProjectStartActionCards } from "@/presentation/features/projects/start/ProjectStartActionCards";
import type { ProjectStartWay } from "@/presentation/features/projects/start/projectStartWays";
import type { AddProjectWay } from "@/presentation/features/projects/toolbar/AddProjectMenu";

type ProjectsEmptyStateProps = {
  onSelect: (way: AddProjectWay) => void;
};

function toAddWay(way: ProjectStartWay): AddProjectWay {
  return way === "new" ? "prepare" : way;
}

/** Centered empty catalog with the three shared project-start cards. */
export function ProjectsEmptyState({ onSelect }: ProjectsEmptyStateProps) {
  const { t } = useTranslation();
  return (
    <motion.div
      className="flex flex-1 flex-col items-center justify-center px-4 py-10"
      initial={{ opacity: 0, y: 10 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.28 }}
      data-testid="projects-empty-state"
    >
      <Empty className="w-full max-w-6xl border-0 bg-transparent p-0">
        <EmptyHeader className="max-w-lg gap-3">
          <div className="relative grid place-items-center">
            <span
              className="pointer-events-none absolute size-28 rounded-full border border-dashed border-accent-brand/15"
              aria-hidden
            />
            <span
              className="pointer-events-none absolute size-[7.5rem] rounded-full border border-dashed border-accent-brand/10"
              aria-hidden
            />
            <EmptyMedia
              variant="default"
              className="relative z-10 mb-0 grid size-16 place-items-center rounded-xl border border-border-hairline bg-surface-elevated shadow-sm"
            >
              <FolderPlus className="size-8 stroke-[1.75] text-accent-brand-bright" aria-hidden />
            </EmptyMedia>
          </div>
          <EmptyTitle className="text-base font-semibold">{t("projects.empty.title")}</EmptyTitle>
          <EmptyDescription className="text-text-secondary">
            {t("projects.empty.description")}
          </EmptyDescription>
        </EmptyHeader>
        <EmptyContent
          className="w-full max-w-none items-stretch pt-2"
          data-testid="projects-empty-cards-row"
        >
          <ProjectStartActionCards
            variant="tile"
            onSelect={(way) => onSelect(toAddWay(way))}
            testIdFor={(way) => `projects-empty-${way}`}
          />
        </EmptyContent>
      </Empty>
    </motion.div>
  );
}
