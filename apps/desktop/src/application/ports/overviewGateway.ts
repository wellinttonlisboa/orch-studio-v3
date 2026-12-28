import type { TransportKind } from "@/application/ports/systemGateway";
import type { WorkOverview } from "@/domain/overview/workOverview";

/** Port for what happens in every project. */
export interface OverviewGateway {
  readonly kind: TransportKind;
  getWorkOverview(): Promise<WorkOverview>;
}
