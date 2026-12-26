import { useQueryClient } from "@tanstack/react-query";
import { useEffect, useMemo, useState } from "react";
import type { AppBootstrapPorts } from "@/application/bootstrap/appBootstrapPorts";
import { runAppBootstrap } from "@/application/bootstrap/runAppBootstrap";
import {
  describeRequestError,
  type ErrorDescription,
} from "@/application/errors/describeRequestError";

export type AppBootstrapPhase = "booting" | "error" | "ready";

export type UseAppBootstrapOptions = {
  ports: AppBootstrapPorts;
  revealDelayMs: number;
  replayKey: number;
  reducedMotion?: boolean;
};

export function useAppBootstrap({
  ports,
  revealDelayMs,
  replayKey,
  reducedMotion = false,
}: UseAppBootstrapOptions) {
  const queryClient = useQueryClient();
  const [phase, setPhase] = useState<AppBootstrapPhase>("booting");
  const [stepIndex, setStepIndex] = useState(0);
  const [version, setVersion] = useState("");
  const [error, setError] = useState<ErrorDescription | undefined>();

  useEffect(() => {
    let cancelled = false;
    setPhase("booting");
    setStepIndex(0);
    setError(undefined);
    const bootStartedAt = Date.now();

    void runAppBootstrap(
      ports,
      queryClient,
      (progress) => {
        if (cancelled) {
          return;
        }
        setStepIndex(progress.stepIndex);
        if (progress.version) {
          setVersion(progress.version);
        }
      },
      {
        paceSteps: !reducedMotion,
        bootStartedAt,
        revealDelayMs,
      },
    )
      .then((result) => {
        if (cancelled) {
          return;
        }
        setVersion(result.version);
        setPhase("ready");
      })
      .catch((cause: unknown) => {
        if (cancelled) {
          return;
        }
        console.error(cause);
        setError(describeRequestError(cause));
        setPhase("error");
      });

    return () => {
      cancelled = true;
    };
  }, [ports, queryClient, reducedMotion, revealDelayMs, replayKey]);

  return useMemo(
    () => ({
      phase,
      stepIndex,
      version,
      error,
      reducedMotion,
    }),
    [phase, stepIndex, version, error, reducedMotion],
  );
}
