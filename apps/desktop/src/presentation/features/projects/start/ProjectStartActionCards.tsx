import { cva } from "class-variance-authority";
import { ProjectStartActionCard } from "@/presentation/features/projects/start/ProjectStartActionCard";
import {
  PROJECT_START_WAYS,
  type ProjectStartActionVariant,
  type ProjectStartWay,
} from "@/presentation/features/projects/start/projectStartWays";

const layoutVariants = cva("grid w-full", {
  variants: {
    variant: {
      row: "grid-cols-1 gap-4 min-[900px]:grid-cols-3",
      tile: "mx-auto flex flex-wrap justify-center gap-3",
    },
  },
  defaultVariants: {
    variant: "row",
  },
});

type ProjectStartActionCardsProps = {
  variant?: ProjectStartActionVariant;
  onSelect: (way: ProjectStartWay) => void;
  testIdFor?: (way: ProjectStartWay) => string;
};

/** The three shared ways to start a project, in row or tile layout. */
export function ProjectStartActionCards({
  variant = "row",
  onSelect,
  testIdFor,
}: ProjectStartActionCardsProps) {
  return (
    <div
      className={layoutVariants({ variant })}
      data-testid="project-start-action-cards"
      data-layout={variant}
    >
      {PROJECT_START_WAYS.map(({ id, icon }) => (
        <ProjectStartActionCard
          key={id}
          way={id}
          icon={icon}
          variant={variant}
          onSelect={() => onSelect(id)}
          data-testid={testIdFor?.(id)}
        />
      ))}
    </div>
  );
}
