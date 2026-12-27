import type { Terminal, TerminalPlace } from "@/domain/terminal/terminal";
import type { TerminalDto, TerminalPlaceDto } from "@/infrastructure/generated/bindings";

function mapPlace(dto: TerminalPlaceDto): TerminalPlace {
  switch (dto.type) {
    case "home":
      return { type: "home" };
    case "project":
      return { type: "project", projectId: dto.project_id };
    case "card":
      return { type: "card", projectId: dto.project_id, cardId: dto.card_id };
    case "conversation":
      return { type: "conversation", projectId: dto.project_id, sessionId: dto.session_id };
  }
}

export function toPlaceDto(place: TerminalPlace): TerminalPlaceDto {
  switch (place.type) {
    case "home":
      return { type: "home" };
    case "project":
      return { type: "project", project_id: place.projectId };
    case "card":
      return { type: "card", project_id: place.projectId, card_id: place.cardId };
    case "conversation":
      return { type: "conversation", project_id: place.projectId, session_id: place.sessionId };
  }
}

export function mapTerminal(dto: TerminalDto): Terminal {
  return {
    id: dto.id,
    place: mapPlace(dto.place),
    folder: dto.folder,
    shell: dto.shell,
    action: dto.action ?? null,
    program: dto.program ?? null,
    ended: dto.ended,
    exitCode: dto.exit_code ?? null,
  };
}
