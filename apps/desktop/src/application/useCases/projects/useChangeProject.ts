import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { Project } from "@/domain/project/project";
import type { ProjectIcon } from "@/domain/project/projectIcon";

export type ProjectChange =
  | { type: "identity"; displayName: string; icon: ProjectIcon | null }
  | { type: "pin"; pinned: boolean }
  | { type: "archive"; archived: boolean };

type Changed = { id: string; change: ProjectChange };

/** Changes how a project shows in the app. The screen does not wait for the answer. */
export function useChangeProject() {
  const { project } = useGateways();
  const client = useQueryClient();
  const key = ["projects", project.kind];
  return useMutation({
    meta: { announceFailure: true },
    // One at a time: each identity goes whole.
    scope: { id: "change-project" },
    mutationFn: ({ id, change }: Changed) => {
      switch (change.type) {
        case "identity":
          return project.customizeProject(id, change.displayName, change.icon);
        case "pin":
          return project.toggleProjectFavorite(id, change.pinned);
        case "archive":
          return project.archiveProject(id, change.archived);
      }
    },
    onMutate: async ({ id, change }) => {
      // Whether it can be put away is not known here.
      if (change.type === "archive") {
        return;
      }
      await client.cancelQueries({ queryKey: key, exact: true });
      const next: Partial<Project> =
        change.type === "pin"
          ? { favorite: change.pinned }
          : { displayName: change.displayName, icon: change.icon };
      client.setQueryData<Project[]>(key, (all) =>
        all?.map((project) => (project.id === id ? { ...project, ...next } : project)),
      );
    },
    onSettled: () => client.invalidateQueries({ queryKey: ["projects"] }),
  });
}
