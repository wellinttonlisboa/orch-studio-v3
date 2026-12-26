import { useCallback, useEffect, useRef, useState } from "react";
import { useGateways } from "@/application/gateways";
import {
  type AppUpdateAvailable,
  AppUpdateNoPendingError,
} from "@/application/ports/appUpdateGateway";

export type AppUpdateStatus =
  | { phase: "unavailable" }
  | { phase: "idle" }
  | { phase: "checking" }
  | { phase: "up-to-date" }
  | { phase: "available"; update: AppUpdateAvailable }
  | { phase: "downloading"; percent: number }
  | { phase: "ready-to-restart" }
  | { phase: "error"; message: string };

function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

export function useAppUpdate() {
  const { appUpdate } = useGateways();
  const [status, setStatus] = useState<AppUpdateStatus>(() =>
    appUpdate.isSupported ? { phase: "idle" } : { phase: "unavailable" },
  );
  const statusRef = useRef(status);

  useEffect(() => {
    statusRef.current = status;
  }, [status]);

  const check = useCallback(async () => {
    if (!appUpdate.isSupported) {
      setStatus({ phase: "unavailable" });
      return;
    }
    setStatus({ phase: "checking" });
    try {
      const result = await appUpdate.checkForUpdate();
      if (!result.available) {
        setStatus({ phase: "up-to-date" });
        return;
      }
      setStatus({ phase: "available", update: result });
    } catch (error) {
      setStatus({ phase: "error", message: errorMessage(error) });
    }
  }, [appUpdate]);

  const install = useCallback(async () => {
    if (!appUpdate.isSupported) {
      setStatus({ phase: "unavailable" });
      return;
    }
    if (statusRef.current.phase !== "available") {
      return;
    }
    setStatus({ phase: "downloading", percent: 0 });
    try {
      await appUpdate.downloadAndInstall((percent) => {
        setStatus({ phase: "downloading", percent });
      });
      setStatus({ phase: "ready-to-restart" });
    } catch (error) {
      if (error instanceof AppUpdateNoPendingError) {
        return;
      }
      setStatus({ phase: "error", message: errorMessage(error) });
    }
  }, [appUpdate]);

  const restart = useCallback(async () => {
    try {
      await appUpdate.relaunch();
    } catch (error) {
      setStatus({ phase: "error", message: errorMessage(error) });
    }
  }, [appUpdate]);

  return { status, check, install, restart, isSupported: appUpdate.isSupported };
}
