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
      className="flex flex-col items-center px-4 pt-1 pb-6"
      initial={{ opacity: 0, y: 10 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.28 }}
      data-testid="projects-empty-state"
    >
      <Empty className="w-full max-w-6xl border-0 bg-transparent p-0">
        <EmptyHeader className="max-w-lg gap-0">
          <div
            className="relative isolate mx-auto grid size-[225px] place-items-center"
            data-testid="projects-empty-hero-rings"
          >
            <span
              className="pointer-events-none absolute size-[225px] rounded-full border border-dashed border-accent-brand/10"
              aria-hidden
            />
            <span
              className="pointer-events-none absolute size-[190px] rounded-full border border-dashed border-accent-brand/15"
              aria-hidden
            />
            <EmptyMedia
              variant="default"
              data-testid="projects-empty-hero-icon"
              className="relative mb-0 grid size-28 place-items-center rounded-3xl border border-border-hairline bg-card shadow-sm"
            >
              <FolderPlus className="size-14 stroke-[1.75] text-accent-brand-bright" aria-hidden />
            </EmptyMedia>
          </div>
          <EmptyTitle className="mt-6 text-xl font-semibold">
            {t("projects.empty.title")}
          </EmptyTitle>
          <EmptyDescription className="max-w-md text-base text-muted-foreground text-pretty">
            {t("projects.empty.description")}
          </EmptyDescription>
        </EmptyHeader>
        <EmptyContent
          className="mt-8 w-full max-w-none flex-row items-center justify-center gap-0 pt-0"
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
