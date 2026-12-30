import { useEffect, useState } from "react";
import { useGateways } from "@/application/gateways";
import type { ActivityPulse } from "@/application/ports/agentRunGateway";

/** Activity-bus events with the timestamps the live log shows. */
export function useInitiativeActivity(enabled: boolean): ActivityPulse[] {
  const { agentRun } = useGateways();
  const [events, setEvents] = useState<ActivityPulse[]>([]);
  useEffect(() => {
    if (!enabled) {
      return;
    }
    return agentRun.subscribeActivityEvents?.((event) => {
      setEvents((prev) => [...prev, event].slice(-80));
    });
  }, [agentRun, enabled]);
  return events;
}
