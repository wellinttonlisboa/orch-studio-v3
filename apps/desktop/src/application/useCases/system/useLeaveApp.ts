import { useCallback, useEffect, useState } from "react";
import { useGateways } from "@/application/gateways";
import { useWorkingAgents } from "@/application/useCases/agentRun/useWorkingAgents";
import type { WorkingAgent } from "@/domain/agentRun/workingAgent";

/** An agent that worked when the person asked to leave. */
export type LeavingAgent = WorkingAgent & { ended: boolean };

export type LeaveApp = {
  /** `asked` waits for the person, and `waiting` for the agents. */
  step: "none" | "asked" | "waiting";
  agents: LeavingAgent[];
  leave: () => void;
  wait: () => void;
  stay: () => void;
};

/** Leaves the app now, when its agents end, or not at all. `onAsked` hears each question. */
export function useLeaveApp(onAsked: () => void): LeaveApp {
  const { appQuit, system } = useGateways();
  const [step, setStep] = useState<LeaveApp["step"]>("none");
  const [seen, setSeen] = useState<WorkingAgent[]>([]);
  const working = useWorkingAgents(step !== "none").data;

  useEffect(
    () =>
      appQuit.onAsked(() => {
        setStep((now) => (now === "waiting" ? now : "asked"));
        onAsked();
      }),
    [appQuit, onAsked],
  );

  // Who ended stays in the list, so that the person sees what happened.
  useEffect(() => {
    if (step === "none") {
      setSeen([]);
    } else if (working) {
      setSeen((known) => {
        const ended = known.filter((own) => !working.some((now) => now.run.id === own.run.id));
        return [...ended, ...working];
      });
    }
  }, [step, working]);

  const leave = useCallback(() => void appQuit.answer(true), [appQuit]);

  useEffect(() => {
    if (step === "waiting" && working?.length === 0) {
      leave();
    }
  }, [leave, step, working]);

  return {
    step,
    agents: seen.map((own) => ({
      ...own,
      ended: !working?.some((now) => now.run.id === own.run.id),
    })),
    leave,
    wait: () => void system.setClosing(true).then(() => setStep("waiting")),
    stay: () => {
      setStep("none");
      void system.setClosing(false);
      void appQuit.answer(false);
    },
  };
}
