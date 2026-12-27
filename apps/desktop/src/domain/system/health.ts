/** High-level health enumeration. */
export type HealthStatus = "ok" | "degraded" | "unhealthy";

/** Aggregate health snapshot for the studio backend. */
export interface SystemHealth {
  /** Semantic version of the Code Studio workspace. */
  version: string;
  /** Overall status. */
  status: HealthStatus;
  /** RFC3339 timestamp when the snapshot was produced. */
  checkedAt: string;
}
