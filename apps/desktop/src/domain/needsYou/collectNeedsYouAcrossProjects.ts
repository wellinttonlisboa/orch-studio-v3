import { collectNeedsYouItems } from "@/domain/needsYou/collectNeedsYouItems";
import type { NeedsYouItem } from "@/domain/needsYou/needsYouItem";
import type { NeedsYouSources } from "@/domain/needsYou/needsYouSources";

/** The five Needs you sources of one registered project. */
export type ProjectNeedsYouSources = NeedsYouSources & {
  projectId: string;
};

/** A waiting item, with the project it belongs to. */
export type ProjectNeedsYouItem = {
  projectId: string;
  item: NeedsYouItem;
};

/** Needs you of every registered project, each project counted as the Inbox counts it. */
export function collectNeedsYouAcrossProjects(
  projects: ProjectNeedsYouSources[],
): ProjectNeedsYouItem[] {
  return projects.flatMap((project) =>
    collectNeedsYouItems(project).map((item) => ({ projectId: project.projectId, item })),
  );
}
