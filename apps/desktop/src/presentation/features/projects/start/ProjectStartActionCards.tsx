import { FolderOpen, FolderPlus, GitBranch } from "lucide-react";
import type { ProjectStartWay } from "@/presentation/features/projects/start/ProjectStartActionCard";
import { ProjectStartActionCard } from "@/presentation/features/projects/start/ProjectStartActionCard";

const WAYS: { id: ProjectStartWay; icon: typeof FolderOpen }[] = [
  { id: "open", icon: FolderOpen },
  { id: "clone", icon: GitBranch },
  { id: "new", icon: FolderPlus },
];

type ProjectStartActionCardsProps = {
  onSelect: (way: ProjectStartWay) => void;
  testIdFor?: (way: ProjectStartWay) => string;
};

/** The three shared ways to start a project, in a responsive row. */
export function ProjectStartActionCards({ onSelect, testIdFor }: ProjectStartActionCardsProps) {
  return (
    <div
      className="grid w-full grid-cols-1 gap-4 min-[900px]:grid-cols-3"
      data-testid="project-start-action-cards"
    >
      {WAYS.map(({ id, icon }, index) => (
        <ProjectStartActionCard
          key={id}
          way={id}
          icon={icon}
          primary={index === 0}
          onSelect={() => onSelect(id)}
          data-testid={testIdFor?.(id)}
        />
      ))}
    </div>
  );
}
