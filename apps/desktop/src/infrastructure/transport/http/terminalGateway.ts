import type { TransportKind } from "@/application/ports/systemGateway";
import type { TerminalGateway } from "@/application/ports/terminalGateway";
import type { TerminalSessionDto } from "@/infrastructure/generated/bindings";
import {
  apiUrl,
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
    async startSession(input) {
      const dto = await postJson<TerminalSessionDto>(apiUrl("/api/terminal/sessions", baseUrl), {
        project_id: input.projectId ?? null,
        working_directory: input.workingDirectory ?? null,
        agent_slug: input.agentSlug ?? null,
      });
      return mapTerminalSession(dto);
    },
    async writeInput(sessionId, data) {
      await postRaw(
        apiUrl(`/api/terminal/sessions/${encodeURIComponent(sessionId)}/input`, baseUrl),
        data,
      );
    },
    async resize(sessionId, rows, cols) {
      await postJson(
        apiUrl(`/api/terminal/sessions/${encodeURIComponent(sessionId)}/resize`, baseUrl),
        { rows, cols },
      );
    },
    async stop(sessionId) {
      await postJson(
        apiUrl(`/api/terminal/sessions/${encodeURIComponent(sessionId)}/stop`, baseUrl),
        {},
      );
    },
    subscribeOutput(sessionId, onChunk) {
      const url = apiUrl(
        `/api/terminal/sessions/${encodeURIComponent(sessionId)}/stream`,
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
