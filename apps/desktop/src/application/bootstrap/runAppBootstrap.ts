import type { QueryClient } from "@tanstack/react-query";
import type { AppBootstrapPorts } from "@/application/bootstrap/appBootstrapPorts";
import type { BootstrapStepKey } from "@/application/bootstrap/bootstrapSteps";
import {
  SPLASH_REVEAL_DELAY_MS,
  SPLASH_STEP_DWELL_MS,
} from "@/application/bootstrap/bootstrapSteps";
import { formatBootstrapError } from "@/application/bootstrap/formatBootstrapError";

export type BootstrapProgress = {
  stepIndex: number;
  stepKey: BootstrapStepKey;
  version: string;
};

export type AppBootstrapPacing = {
  /** When false, skip artificial dwell (unit tests, reduced motion). */
  paceSteps?: boolean;
  /** Overrides resolved dwell; use 0 in tests. */
  stepDwellMs?: number;
  /** Epoch ms when bootstrap started (browser anti-flash pacing). */
  bootStartedAt?: number;
  /** Splash reveal delay at boot start (browser anti-flash). */
  revealDelayMs?: number;
};

function sleep(ms: number): Promise<void> {
  if (ms <= 0) {
    return Promise.resolve();
  }
  return new Promise((resolve) => {
    setTimeout(resolve, ms);
  });
}

/** Yields through the next display frame so a step can paint before the next runs. */
export function yieldForBootstrapStep(): Promise<void> {
  return new Promise((resolve) => {
    if (typeof requestAnimationFrame !== "function") {
      queueMicrotask(resolve);
      return;
    }
    requestAnimationFrame(() => {
      requestAnimationFrame(() => resolve());
    });
  });
}

export function resolveBootstrapStepDwellMs(pacing: AppBootstrapPacing = {}): number {
  if (pacing.stepDwellMs !== undefined) {
    return pacing.stepDwellMs;
  }
  if (pacing.paceSteps === false) {
    return 0;
  }
  const started = pacing.bootStartedAt ?? Date.now();
  const reveal = pacing.revealDelayMs ?? SPLASH_REVEAL_DELAY_MS;
  if (Date.now() - started >= reveal) {
    return SPLASH_STEP_DWELL_MS;
  }
  return 0;
}

export async function yieldForBootstrapStepProgress(
  pacing: AppBootstrapPacing = {},
): Promise<void> {
  await yieldForBootstrapStep();
  await sleep(resolveBootstrapStepDwellMs(pacing));
}

/**
 * Preloads TanStack Query data used by the shell: health, settings, projects, and agent detection.
 */
export async function runAppBootstrap(
  ports: AppBootstrapPorts,
  queryClient: QueryClient,
  onProgress: (progress: BootstrapProgress) => void,
  pacing: AppBootstrapPacing = {},
): Promise<{ version: string }> {
  let version = "";

  const progress = (stepIndex: number, stepKey: BootstrapStepKey) => {
    onProgress({ stepIndex, stepKey, version });
  };

  progress(0, "health");
  await yieldForBootstrapStepProgress(pacing);

  try {
    const health = await queryClient.fetchQuery({
      queryKey: ["system-health", ports.transportKind],
      queryFn: () => ports.getSystemHealth(),
    });
    version = health.version;
    onProgress({ stepIndex: 0, stepKey: "health", version });
  } catch (error) {
    throw error instanceof Error ? error : new Error(formatBootstrapError(error));
  }
  await yieldForBootstrapStepProgress(pacing);

  progress(1, "settings");
  await queryClient.fetchQuery({
    queryKey: ["settings", "app", "hydrate", ports.transportKind],
    queryFn: () => ports.getAppSettings(),
  });
  await yieldForBootstrapStepProgress(pacing);

  progress(2, "projects");
  await queryClient.fetchQuery({
    queryKey: ["projects", ports.transportKind],
    queryFn: () => ports.listProjects(),
  });
  await yieldForBootstrapStepProgress(pacing);

  progress(3, "agents");
  await queryClient.fetchQuery({
    queryKey: ["agents-detected", ports.transportKind],
    queryFn: () => ports.detectInstalledAgents(),
  });
  await yieldForBootstrapStepProgress(pacing);

  if (!version) {
    const cached = queryClient.getQueryData<{ version: string }>([
      "system-health",
      ports.transportKind,
    ]);
    version = cached?.version ?? "";
  }

  return { version };
}
