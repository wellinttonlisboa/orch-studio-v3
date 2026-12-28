import { createHashHistory, createRouter, RouterProvider } from "@tanstack/react-router";
import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { createBootstrapPorts } from "@/app/bootstrapPorts";
import { splashRevealDelayMs } from "@/app/splashRevealDelayMs";
import { useGateways } from "@/application/gateways";
import { useAppBootstrap } from "@/application/useCases/useAppBootstrap";
import { SplashScreen } from "@/presentation/features/splash/SplashScreen";
import { usePrefersReducedMotion } from "@/presentation/hooks/usePrefersReducedMotion";
import { routeTree } from "@/routeTree.gen";

function createAppRouter() {
  const history =
    typeof window !== "undefined" && window.location.protocol === "file:"
      ? createHashHistory()
      : undefined;
  return createRouter({
    routeTree,
    history,
    // A screen opens at its top, and is where it was left when the person goes back.
    scrollRestoration: true,
    scrollToTopSelectors: ["main"],
  });
}

const router = createAppRouter();

declare module "@tanstack/react-router" {
  interface Register {
    router: typeof router;
  }
}

export function BootstrapRoot() {
  const { t } = useTranslation();
  const gateways = useGateways();
  const ports = useMemo(() => createBootstrapPorts(gateways), [gateways]);
  const [replayKey, setReplayKey] = useState(0);
  const revealDelayMs = useMemo(
    () => splashRevealDelayMs({ skipAntiFlash: replayKey > 0 }),
    [replayKey],
  );

  const reducedMotion = usePrefersReducedMotion();
  const boot = useAppBootstrap({ ports, revealDelayMs, replayKey, reducedMotion });

  const retry = () => {
    setReplayKey((key) => key + 1);
  };

  if (boot.phase !== "ready") {
    return (
      <SplashScreen
        mode={boot.phase === "error" ? "error" : "booting"}
        stepIndex={boot.stepIndex}
        version={boot.version}
        reducedMotion={boot.reducedMotion}
        replayKey={replayKey}
        errorDetail={boot.error && t(boot.error.keys, boot.error.values)}
        onRetry={boot.phase === "error" ? retry : undefined}
        revealDelayMs={revealDelayMs}
      />
    );
  }

  return <RouterProvider router={router} />;
}
