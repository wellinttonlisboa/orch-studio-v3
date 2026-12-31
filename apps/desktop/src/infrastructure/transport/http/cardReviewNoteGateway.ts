import type { CardReviewNoteGateway } from "@/application/ports/cardReviewNoteGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { AddCardReviewNoteInput, CardReviewNote } from "@/domain/chatIde/cardReviewNote";
import {
  apiUrl,
  getJson,
  postJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";

type NoteDto = {
  id: string;
  path: string;
  line: number;
  content: string;
  resolved: boolean;
};

type AddDto = {
  note: NoteDto;
  follow_up_id: string;
};

function mapNote(dto: NoteDto): CardReviewNote {
  return {
    id: dto.id,
    path: dto.path,
    line: dto.line,
    content: dto.content,
    resolved: dto.resolved,
  };
}

function base(projectId: string, cardId: string, baseUrl: string): string {
  return apiUrl(
    `/api/projects/${encodeURIComponent(projectId)}/cards/${encodeURIComponent(cardId)}/review-notes`,
    baseUrl,
  );
}

/** HTTP adapter for the inline review notes of a card. */
export function createHttpCardReviewNoteGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): CardReviewNoteGateway {
  return {
    kind,
    async list(projectId, cardId) {
      const rows = await getJson<NoteDto[]>(base(projectId, cardId, baseUrl));
      return rows.map(mapNote);
    },
    async add(projectId, cardId, input: AddCardReviewNoteInput) {
      const dto = await postJson<AddDto>(base(projectId, cardId, baseUrl), {
        path: input.path,
        line: input.line,
        content: input.content,
        provider_slug: input.providerSlug,
        model_id: input.modelId,
        reasoning_effort: input.reasoningEffort,
      });
      return mapNote(dto.note);
    },
    async resolve(projectId, cardId, noteId) {
      await postJson(
        `${base(projectId, cardId, baseUrl)}/${encodeURIComponent(noteId)}/resolve`,
        {},
      );
    },
  };
}
