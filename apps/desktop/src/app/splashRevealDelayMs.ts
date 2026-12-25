import { isElectronRuntime } from "@/app/composition";
import { SPLASH_REVEAL_DELAY_MS } from "@/application/bootstrap/bootstrapSteps";

/** Anti-flash delay for browser tabs; Electron desktop skips it for a crisp native handoff. */
export function splashRevealDelayMs(options?: { skipAntiFlash?: boolean }): number {
  if (options?.skipAntiFlash) {
    return 0;
  }
  if (isElectronRuntime()) {
    return 0;
  }
  return SPLASH_REVEAL_DELAY_MS;
}
