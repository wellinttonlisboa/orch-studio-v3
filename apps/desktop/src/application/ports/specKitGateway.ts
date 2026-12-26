import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  SpecAnalyzeReport,
  SpecArtifactBody,
  SpecArtifactEntry,
  ToggleSpecTaskResult,
} from "@/domain/specKit/specKit";

/** Port for card spec-kit artifacts and analyze gate. */
export interface SpecKitGateway {
  readonly kind: TransportKind;
  listArtifacts(projectId: string, cardId: string): Promise<SpecArtifactEntry[]>;
  readArtifact(projectId: string, cardId: string, relativePath: string): Promise<SpecArtifactBody>;
  writeArtifact(projectId: string, cardId: string, body: SpecArtifactBody): Promise<void>;
  toggleTask(projectId: string, cardId: string, lineIndex: number): Promise<ToggleSpecTaskResult>;
  analyzeSpecs(projectId: string, cardId: string): Promise<SpecAnalyzeReport>;
}
