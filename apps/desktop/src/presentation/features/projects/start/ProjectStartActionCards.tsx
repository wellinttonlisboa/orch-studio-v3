import { cva } from "class-variance-authority";
import { ProjectStartActionCard } from "@/presentation/features/projects/start/ProjectStartActionCard";
import {
  PROJECT_START_WAYS,
  type ProjectStartActionVariant,
  type ProjectStartWay,
} from "@/presentation/features/projects/start/projectStartWays";

const layoutVariants = cva("w-full", {
  variants: {
    variant: {
      row: "grid grid-cols-1 gap-4 min-[640px]:grid-cols-3",
      tile: "mx-auto flex min-w-0 flex-row flex-nowrap items-stretch justify-center gap-3 max-[639px]:flex-col max-[639px]:items-center",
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
