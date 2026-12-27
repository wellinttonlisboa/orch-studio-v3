import { useQueryClient } from "@tanstack/react-query";
import { useEffect, useState } from "react";
import { useGateways } from "@/application/gateways";
import {
  type AgentRunEvent,
  type AgentRunOutput,
  endsAgentRun,
  followAgentRun,
} from "@/domain/board/agentRun";

/** An agent may tell many things at once: the screen changes a few times a second at most. */
const PAUSE_MS = 80;

/** What a run did, while it happens. It stays after the run ends, until another begins. */
export function useFollowedRun(
  projectId: string,
  cardId: string,
  runId: string | null,
): AgentRunOutput | null {
  const { cardOrchestration } = useGateways();
  const queryClient = useQueryClient();
  const [output, setOutput] = useState<AgentRunOutput | null>(null);

  useEffect(() => {
    if (!runId) {
      return;
    }
    let waiting: AgentRunEvent[] = [];
    let timer: ReturnType<typeof setTimeout> | undefined;
    const show = () => {
      const events = waiting;
      waiting = [];
      timer = undefined;
      setOutput((known) => followAgentRun(known?.run.id === runId ? known : null, events));
    };
    const stop = cardOrchestration.subscribeRunEvents(projectId, cardId, runId, (event) => {
      waiting.push(event);
      timer ??= setTimeout(show, PAUSE_MS);
      if (endsAgentRun(event)) {
        for (const what of ["liveRun", "runs"]) {
          void queryClient.invalidateQueries({
            queryKey: ["cardOrchestration", what, projectId, cardId],
          });
        }
      }
    });
    return () => {
      stop();
      clearTimeout(timer);
      if (waiting.length > 0) {
        show();
      }
    };
  }, [cardId, cardOrchestration, projectId, queryClient, runId]);

  return output;
}
