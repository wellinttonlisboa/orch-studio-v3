import { isTauriRuntime } from "@/app/composition";
import { SPLASH_REVEAL_DELAY_MS } from "@/application/bootstrap/bootstrapSteps";

/** Anti-flash delay for browser tabs; desktop Tauri shell skips it for a crisp native handoff. */
export function splashRevealDelayMs(options?: { skipAntiFlash?: boolean }): number {
  if (options?.skipAntiFlash) {
    return 0;
  }
  if (isTauriRuntime()) {
    return 0;
  }
  return SPLASH_REVEAL_DELAY_MS;
}
