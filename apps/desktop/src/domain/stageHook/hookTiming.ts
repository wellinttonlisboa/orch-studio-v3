/** When a stage hook runs relative to journey step work. */
export type HookTiming = "pre_stage" | "post_stage";

const HOOK_TIMINGS: readonly HookTiming[] = ["pre_stage", "post_stage"] as const;

export function parseHookTiming(raw: string): HookTiming | null {
  switch (raw) {
    case "pre_stage":
    case "pre":
      return "pre_stage";
    case "post_stage":
    case "post":
      return "post_stage";
    default:
      if ((HOOK_TIMINGS as readonly string[]).includes(raw)) {
        return raw as HookTiming;
      }
      return null;
  }
}
