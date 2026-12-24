import type {
  CardOrchestrationGateway,
  StartCardRunInput,
} from "@/application/ports/cardOrchestrationGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import { commands } from "@/infrastructure/generated/bindings";
import {
  mapAgentRunSnapshot,
  mapApprovedCard,
  mapCardReconcile,
} from "@/infrastructure/transport/mappers/cardOrchestrationMapper";

export function createTauriCardOrchestrationGateway(kind: TransportKind): CardOrchestrationGateway {
  return {
    kind,
    async reconcileCard(projectId, cardId) {
      const dto = await commands.reconcileCard(projectId, cardId);
      return mapCardReconcile(dto);
    },
    async readArtifact(projectId, cardId, relativePath) {
      const dto = await commands.readCardArtifact(projectId, cardId, relativePath);
      return { relativePath: dto.relative_path, content: dto.content };
    },
    async saveArtifact(projectId, cardId, relativePath, content) {
      await commands.saveCardArtifact(projectId, cardId, relativePath, content);
    },
    async approveGate(projectId, cardId, gate) {
      const dto = await commands.approveCardGate(projectId, cardId, gate);
      return mapApprovedCard(dto);
    },
    async startRun(projectId, cardId, input: StartCardRunInput) {
      const dto = await commands.startCardPhaseRun(
        projectId,
        cardId,
        input.providerSlug,
        input.phase ?? null,
        input.prompt ?? null,
      );
      return mapAgentRunSnapshot(dto);
    },
    async getLiveRun(projectId, cardId) {
      const dto = await commands.getCardLiveRun(projectId, cardId);
      return dto ? mapAgentRunSnapshot(dto) : null;
    },
    async stopRun(projectId, cardId) {
      const dto = await commands.stopCardLiveRun(projectId, cardId);
      return mapAgentRunSnapshot(dto);
    },
    subscribeRunEvents(_projectId, _cardId, _runId, _onEvent) {
      return () => {};
    },
  };
}
