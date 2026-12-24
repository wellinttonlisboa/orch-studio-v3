/** API wire value for terminal session scope (`orch_domain::TerminalScope`). */
export type TerminalApiScope = "project" | "card" | "generic";

/** Maps UI feature scope to terminal API scope. */
export function terminalScopeFromFeatureScope(
  featureScope: "project" | "global",
): TerminalApiScope {
  return featureScope === "project" ? "project" : "generic";
}

/** Normalizes API scope tokens for UI display labels. */
export function terminalScopeForDisplay(apiScope: string): "project" | "global" | "card" {
  if (apiScope === "project") {
    return "project";
  }
  if (apiScope === "card") {
    return "card";
  }
  return "global";
}
