import { useCallback, useState } from "react";
import { useRunProjectAction } from "@/application/useCases/projectAction/useRunProjectAction";
import type { ProjectAction } from "@/domain/projectAction/projectAction";
import type { TerminalPlace } from "@/domain/terminal/terminal";
import { useWorkbenchStore } from "@/stores/workbenchStore";

type Waiting = { action: ProjectAction; place: TerminalPlace };

/** Runs actions of a project, and stops at the ones that nobody let run yet. */
export function useActionRunner(projectId: string) {
  const { mutate, isPending } = useRunProjectAction();
  const [waiting, setWaiting] = useState<Waiting | null>(null);
  const start = useCallback(
    ({ action, place }: Waiting) =>
      mutate(
        { projectId, actionId: action.id, place },
        {
          onSuccess: ({ id }) => useWorkbenchStore.getState().showBottom({ type: "terminal", id }),
        },
      ),
    [mutate, projectId],
  );
  const run = useCallback(
    (action: ProjectAction, place: TerminalPlace) =>
      action.trusted ? start({ action, place }) : setWaiting({ action, place }),
    [start],
  );
  return {
    run,
    busy: isPending,
    /** For the dialog that asks. */
    asking: {
      projectId,
      action: waiting?.action ?? null,
      onTrusted: () => {
        setWaiting(null);
        if (waiting) {
          start(waiting);
        }
      },
      onCancel: () => setWaiting(null),
    },
  };
}
