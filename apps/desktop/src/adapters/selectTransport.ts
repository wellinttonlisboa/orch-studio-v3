import { createHttpTransport } from "@/adapters/httpTransport";
import { tauriTransport } from "@/adapters/tauriTransport";
import type { StudioTransport } from "@/application/ports";

/** True when running inside the Tauri webview. */
export function isTauriRuntime(): boolean {
  return (
    typeof window !== "undefined" && ("__TAURI_INTERNALS__" in window || "__TAURI__" in window)
  );
}

/** Picks the v3 transport for the current runtime (no legacy fallbacks). */
export function selectTransport(): StudioTransport {
  if (isTauriRuntime()) {
    return tauriTransport;
  }
  return createHttpTransport();
}
