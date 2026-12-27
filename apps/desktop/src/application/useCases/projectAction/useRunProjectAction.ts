import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { projectActionsKey } from "@/application/useCases/projectAction/projectActionsKey";
import { TERMINALS_KEY } from "@/application/useCases/terminal/useTerminals";
import type { Terminal, TerminalPlace } from "@/domain/terminal/terminal";

type Wanted = { projectId: string; actionId: string; place: TerminalPlace };

/** Runs an action in its terminal of a folder. */
export function useRunProjectAction() {
  const { projectAction } = useGateways();
  const client = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: ({ projectId, actionId, place }: Wanted) =>
      projectAction.run(projectId, actionId, place),
    onSuccess: (terminal) => {
      client.setQueryData<Terminal[]>(TERMINALS_KEY, (all) => {
        const others = all ?? [];
        return others.some((own) => own.id === terminal.id)
          ? others.map((own) => (own.id === terminal.id ? terminal : own))
          : [...others, terminal];
      });
    },
    // Its command may have changed in the repository since it was read.
    onError: (_, { projectId }) =>
      client.invalidateQueries({ queryKey: projectActionsKey(projectId) }),
  });
}
