import type { TransportKind } from "@/application/ports/systemGateway";
import type { TerminalGateway } from "@/application/ports/terminalGateway";
import type { TerminalDto } from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  deleteJson,
  getJson,
  postJson,
  postRaw,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import { createTypingQueue } from "@/infrastructure/transport/http/typingQueue";
import { mapTerminal, toPlaceDto } from "@/infrastructure/transport/mappers/terminalMapper";

function bytesOf(event: Event): Uint8Array {
  const text = atob((event as MessageEvent<string>).data);
  return Uint8Array.from(text, (own) => own.charCodeAt(0));
}

export function createHttpTerminalGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): TerminalGateway {
  const typing = new Map<string, (data: string) => Promise<void>>();
  const url = (terminalId: string, path = "") =>
    apiUrl(`/api/terminals/${encodeURIComponent(terminalId)}${path}`, baseUrl);
  return {
    kind,
    async list() {
      const dtos = await getJson<TerminalDto[]>(apiUrl("/api/terminals", baseUrl));
      return dtos.map(mapTerminal);
    },
    async open(place) {
      return mapTerminal(
        await postJson<TerminalDto>(apiUrl("/api/terminals", baseUrl), toPlaceDto(place)),
      );
    },
    write(terminalId, data) {
      let type = typing.get(terminalId);
      if (!type) {
        type = createTypingQueue((own) => postRaw(url(terminalId, "/input"), own));
        typing.set(terminalId, type);
      }
      return type(data);
    },
    async resize(terminalId, rows, cols) {
      await postJson(url(terminalId, "/resize"), { rows, cols });
    },
    async close(terminalId) {
      typing.delete(terminalId);
      await deleteJson(url(terminalId));
    },
    async closeCard(projectId, cardId) {
      await deleteJson(
        apiUrl(
          `/api/projects/${encodeURIComponent(projectId)}/cards/${encodeURIComponent(cardId)}/terminals`,
          baseUrl,
        ),
      );
    },
    follow(terminalId, listener) {
      const source = new EventSource(url(terminalId, "/stream"));
      source.addEventListener("past", (event) => listener.onPast(bytesOf(event)));
      source.addEventListener("output", (event) => listener.onOutput(bytesOf(event)));
      source.addEventListener("ended", () => listener.onEnded());
      return () => source.close();
    },
  };
}
