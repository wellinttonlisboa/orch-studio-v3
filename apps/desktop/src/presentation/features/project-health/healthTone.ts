export type HealthTone = "fine" | "warning" | "error";

/** The worst that was found decides the color. */
export function healthTone({
  failCount,
  warnCount,
}: {
  failCount: number;
  warnCount: number;
}): HealthTone {
  return failCount > 0 ? "error" : warnCount > 0 ? "warning" : "fine";
}
