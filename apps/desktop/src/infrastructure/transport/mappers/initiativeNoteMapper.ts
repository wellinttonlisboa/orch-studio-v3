import type { InitiativeNote } from "@/domain/initiative/initiativeNote";
import type { InitiativeNoteDto } from "@/infrastructure/generated/bindings";

/** Maps an initiative note DTO to the domain. */
export function mapInitiativeNote(dto: InitiativeNoteDto): InitiativeNote {
  return {
    atUnixMs: dto.at_unix_ms ?? 0,
    code: dto.code,
    subject: dto.subject,
  };
}
