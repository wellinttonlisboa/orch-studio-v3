import type { BoardGateway, CreateBoardCardInput } from "@/application/ports/boardGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import { commands } from "@/infrastructure/generated/bindings";
import { mapBoard, mapBoardCard } from "@/infrastructure/transport/mappers/boardMapper";

export function createTauriBoardGateway(kind: TransportKind): BoardGateway {
  return {
    kind,
    async getBoard(projectId) {
      const dto = await commands.getBoard(projectId);
      return mapBoard(dto);
    },
    async createCard(projectId, input: CreateBoardCardInput) {
      const dto = await commands.createCard(
        projectId,
        input.title,
        input.cardType ?? null,
        input.cardSize ?? null,
        input.sprintId ?? null,
      );
      return mapBoardCard(dto);
    },
    async updateCard(projectId, cardId, title, description) {
      await commands.updateCard(projectId, cardId, title, description ?? null);
    },
    async moveCard(projectId, cardId, status) {
      await commands.moveCard(projectId, cardId, status);
    },
    async deleteCard(projectId, cardId) {
      await commands.deleteCard(projectId, cardId);
    },
  };
}
