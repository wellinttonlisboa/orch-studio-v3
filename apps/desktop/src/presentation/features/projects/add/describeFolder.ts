import type { NewProjectDefaults } from "@/domain/project/newProjectDefaults";
import type { ProjectAnalysis } from "@/domain/project/projectAnalysis";
import type { FolderFact } from "@/presentation/features/projects/add/FolderFacts";

const FACT = "projects.add.fact";

function repository({ isGitRepo, gitBranch }: ProjectAnalysis): FolderFact | null {
  if (!isGitRepo) {
    return null;
  }
  return gitBranch
    ? { mark: "has", text: `${FACT}.branch`, name: gitBranch }
    : { mark: "has", text: `${FACT}.repository` };
}

/** What a folder that opens has. Nothing in it changes. */
export function factsOfFolder(own: ProjectAnalysis): FolderFact[] {
  const stacks = own.detectedStacks.map((stack) => stack.label).join(", ");
  return [
    repository(own) ?? { mark: "lacks", text: `${FACT}.noRepository` },
    own.hasProjectFolder
      ? { mark: "has", text: `${FACT}.prepared` }
      : { mark: "lacks", text: `${FACT}.notPrepared` },
    ...(stacks ? [{ mark: "has" as const, text: `${FACT}.stacks`, name: stacks }] : []),
  ];
}

/** What preparing a folder creates, and what is there already and stays as it is. */
export function factsOfPreparing(
  own: ProjectAnalysis,
  { createRepository }: NewProjectDefaults,
): FolderFact[] {
  return [
    repository(own) ??
      (createRepository
        ? { mark: "adds", text: `${FACT}.repository` }
        : { mark: "lacks", text: `${FACT}.noRepositoryBySettings` }),
    own.hasProjectFolder
      ? { mark: "has", text: `${FACT}.stays`, name: ".code" }
      : { mark: "adds", text: `${FACT}.projectFolder`, name: ".code" },
    own.hasAgentsMd
      ? { mark: "has", text: `${FACT}.stays`, name: "AGENTS.md" }
      : { mark: "adds", text: `${FACT}.agentsFile`, name: "AGENTS.md" },
  ];
}
