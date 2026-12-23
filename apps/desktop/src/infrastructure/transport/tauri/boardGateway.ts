import type { BoardGateway } from "@/application/ports/boardGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import { commands } from "@/infrastructure/generated/bindings";
import { mapBoard, mapBoardCard } from "@/infrastructure/transport/mappers/boardMapper";

export function createTauriBoardGateway(kind: TransportKind): BoardGateway {
  return {
    kind,
    async getBoard(projectId) {
      const dto = await commands.getBoard({ project_id: projectId });
      return mapBoard(dto);
    },
    async createCard(projectId, title) {
      const dto = await commands.createCard({ project_id: projectId, title });
      return mapBoardCard(dto);
    },
    async updateCard(projectId, cardId, title) {
      await commands.updateCard({ project_id: projectId, card_id: cardId, title });
    },
    async moveCard(projectId, cardId, status) {
      await commands.moveCard({ project_id: projectId, card_id: cardId, status });
    },
    async deleteCard(projectId, cardId) {
      await commands.deleteCard({ project_id: projectId, card_id: cardId });
    },
  };
}
