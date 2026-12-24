import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  CardQualitySummary,
  ProjectQualitySummary,
  SessionMetric,
} from "@/domain/quality/qualitySummary";

/** Port for quality and cost metrics. */
export interface QualityGateway {
  readonly kind: TransportKind;
  getProjectSummary(projectId: string): Promise<ProjectQualitySummary>;
  listSessionMetrics(projectId: string): Promise<SessionMetric[]>;
  getCardSummary(projectId: string, cardId: string): Promise<CardQualitySummary>;
  getGlobalSummary(): Promise<ProjectQualitySummary>;
  listGlobalSessionMetrics(): Promise<SessionMetric[]>;
}
