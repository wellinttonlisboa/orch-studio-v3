import type { TransportKind } from "@/application/ports/systemGateway";
import type { EndedToday, WorkOverview } from "@/domain/overview/workOverview";

/** Port for what happens in every project. */
export interface OverviewGateway {
  readonly kind: TransportKind;
  getWorkOverview(projectId?: string | null): Promise<WorkOverview>;
  /** The last runs that ended today, at most `limit`. */
  listEndedToday(limit: number, projectId?: string | null): Promise<EndedToday>;
}
