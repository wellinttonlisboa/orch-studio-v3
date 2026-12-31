import { useRouterState } from "@tanstack/react-router";
import { useCallback } from "react";
import { useOpenTerminal } from "@/application/useCases/terminal/useOpenTerminal";
import { useTerminalPlaces } from "@/application/useCases/terminal/useTerminalPlaces";
import { useTerminals } from "@/application/useCases/terminal/useTerminals";
import type { Terminal, TerminalPlace } from "@/domain/terminal/terminal";
import { useChatIdeTerminalStore } from "@/stores/chatIdeTerminalStore";
import { useUiStore } from "@/stores/uiStore";
import { useWorkbenchStore } from "@/stores/workbenchStore";

const NONE: Terminal[] = [];

function idAfter(path: string, page: string): string | null {
  const [, first, id] = path.split("/");
  return first === page && id ? decodeURIComponent(id) : null;
}

/** The terminals of the open project, and how to open one. */
export function useBottomTerminals() {
  const projectId = useUiStore((s) => s.activeProjectId);
  const path = useRouterState({ select: (s) => s.location.pathname });
  const seen = useWorkbenchStore((s) => s.bottomOpen);
  const claimed = useChatIdeTerminalStore((s) => s.ids);
  const terminals = (useTerminals(projectId, seen) ?? NONE).filter((own) => !claimed[own.id]);
  const places = useTerminalPlaces({
    projectId,
    cardId: idAfter(path, "board"),
    sessionId: idAfter(path, "sessions"),
  });
  const { mutate, isPending } = useOpenTerminal();
  const open = useCallback(
    (place: TerminalPlace, command?: string) =>
      mutate(
        { place, command },
        {
          onSuccess: ({ id }) => useWorkbenchStore.getState().showBottom({ type: "terminal", id }),
        },
      ),
    [mutate],
  );
  const here = places[0] as TerminalPlace;

  const openHere = useCallback(() => open(here), [here, open]);

  return { terminals, places, opening: isPending, open, openHere };
}
