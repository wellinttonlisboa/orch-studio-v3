import { useQueryClient } from "@tanstack/react-query";
import { useEffect, useMemo, useState } from "react";
import type { AppBootstrapPorts } from "@/application/bootstrap/appBootstrapPorts";
import { formatBootstrapError } from "@/application/bootstrap/formatBootstrapError";
import { runAppBootstrap } from "@/application/bootstrap/runAppBootstrap";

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
  const [errorDetail, setErrorDetail] = useState<string | undefined>();

  useEffect(() => {
    let cancelled = false;
    setPhase("booting");
    setStepIndex(0);
    setErrorDetail(undefined);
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
      .catch((error: unknown) => {
        if (cancelled) {
          return;
        }
        setErrorDetail(formatBootstrapError(error));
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
      errorDetail,
      reducedMotion,
    }),
    [phase, stepIndex, version, errorDetail, reducedMotion],
  );
}
