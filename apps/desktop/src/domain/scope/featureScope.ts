/** Inline project vs machine-wide scope for feature surfaces. */
export type FeatureScope = "project" | "global";

export function resolveDefaultFeatureScope(hasActiveProject: boolean): FeatureScope {
  return hasActiveProject ? "project" : "global";
}
