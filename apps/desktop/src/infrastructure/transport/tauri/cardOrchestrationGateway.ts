import type {
  CardOrchestrationGateway,
  StartCardRunInput,
} from "@/application/ports/cardOrchestrationGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import { commands, events } from "@/infrastructure/generated/bindings";
import {
  mapAgentRunEvent,
  mapAgentRunSnapshot,
  mapApprovedCard,
  mapCardReconcile,
} from "@/infrastructure/transport/mappers/cardOrchestrationMapper";
import { mapCardReviewReport } from "@/infrastructure/transport/mappers/cardReviewMapper";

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
    subscribeRunEvents(projectId, cardId, runId, onEvent) {
      void commands.subscribeCardRunEvents(projectId, cardId, runId);
      const pending = events.agentRunEvent.listen((payload) => {
        if (
          payload.payload.project_id !== projectId ||
          payload.payload.card_id !== cardId ||
          payload.payload.run_id !== runId
        ) {
          return;
        }
        onEvent(mapAgentRunEvent(payload.payload.event));
      });
      return () => {
        void commands.unsubscribeCardRunEvents(runId);
        void pending.then((unlisten) => unlisten());
      };
    },
    async getReviewReport(projectId, cardId) {
      const dto = await commands.getCardReviewReport(projectId, cardId);
      return mapCardReviewReport(dto);
    },
    async runReviewChecks(projectId, cardId) {
      const dto = await commands.runCardReviewChecks(projectId, cardId);
      return mapCardReviewReport(dto);
    },
    async triggerAutoFix(projectId, cardId, providerSlug) {
      const dto = await commands.triggerCardAutoFix(projectId, cardId, providerSlug);
      return mapAgentRunSnapshot(dto);
    },
    async submitVerdict(projectId, cardId, verdict, notes) {
      const dto = await commands.submitCardVerdict(projectId, cardId, verdict, notes ?? null);
      return mapApprovedCard(dto);
    },
  };
}
