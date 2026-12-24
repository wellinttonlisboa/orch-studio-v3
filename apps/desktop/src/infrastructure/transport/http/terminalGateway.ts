import type { TransportKind } from "@/application/ports/systemGateway";
import type { TerminalGateway } from "@/application/ports/terminalGateway";
import type { TerminalSessionDto } from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  getJson,
  postJson,
  postRaw,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import { mapTerminalSession } from "@/infrastructure/transport/mappers/terminalMapper";

export function createHttpTerminalGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): TerminalGateway {
  return {
    kind,
    async listSessions() {
      const dtos = await getJson<TerminalSessionDto[]>(apiUrl("/api/terminals", baseUrl));
      return dtos.map(mapTerminalSession);
    },
    async getSession(sessionId) {
      const dto = await getJson<TerminalSessionDto>(
        apiUrl(`/api/terminals/${encodeURIComponent(sessionId)}`, baseUrl),
      );
      return mapTerminalSession(dto);
    },
    async startSession(input) {
      const dto = await postJson<TerminalSessionDto>(apiUrl("/api/terminals", baseUrl), {
        project_id: input.projectId ?? null,
        working_directory: input.workingDirectory ?? null,
        agent_slug: input.agentSlug ?? null,
        cli_provider: input.cliProvider ?? null,
        title: input.title ?? null,
        scope: input.scope ?? null,
        card_id: input.cardId ?? null,
      });
      return mapTerminalSession(dto);
    },
    async writeInput(sessionId, data) {
      await postRaw(apiUrl(`/api/terminals/${encodeURIComponent(sessionId)}/input`, baseUrl), data);
    },
    async resize(sessionId, rows, cols) {
      await postJson(apiUrl(`/api/terminals/${encodeURIComponent(sessionId)}/resize`, baseUrl), {
        rows,
        cols,
      });
    },
    async stop(sessionId) {
      await postJson(apiUrl(`/api/terminals/${encodeURIComponent(sessionId)}/stop`, baseUrl), {});
    },
    subscribeOutput(sessionId, onChunk) {
      const url = apiUrl(
        `/api/terminals/${encodeURIComponent(sessionId)}/stream`,
        resolveApiBaseUrl(),
      );
      const source = new EventSource(url);
      source.addEventListener("output", (event) => {
        const message = event as MessageEvent<string>;
        if (typeof message.data === "string") {
          onChunk(message.data);
        }
      });
      return () => {
        source.close();
      };
    },
  };
}
