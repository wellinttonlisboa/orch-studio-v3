import type { SystemHealth } from "@/domain/system/health";

export type TransportKind = "electron" | "http";

/** Port for system health queries. */
export interface SystemGateway {
  readonly kind: TransportKind;
  getSystemHealth(): Promise<SystemHealth>;
}
