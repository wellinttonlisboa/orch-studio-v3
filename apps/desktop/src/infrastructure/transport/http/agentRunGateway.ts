import type { AgentRunGateway } from "@/application/ports/agentRunGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { AgentRunEventDto, AgentRunOutputDto } from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  getJson,
  postJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  mapAgentRunEvent,
  mapAgentRunOutput,
  toAnswerDto,
} from "@/infrastructure/transport/mappers/agentRunMapper";

function runBase(projectId: string, runId: string, baseUrl: string): string {
  return apiUrl(
    `/api/projects/${encodeURIComponent(projectId)}/runs/${encodeURIComponent(runId)}`,
    baseUrl,
  );
}

export function createHttpAgentRunGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): AgentRunGateway {
  return {
    kind,
    async getRunOutput(projectId, runId) {
      const url = `${runBase(projectId, runId, baseUrl)}/output`;
      return mapAgentRunOutput(await getJson<AgentRunOutputDto>(url));
    },
    subscribeRunEvents(projectId, runId, onEvent) {
      const source = new EventSource(`${runBase(projectId, runId, baseUrl)}/stream`);
      source.addEventListener("agent_run", (event) => {
        const message = event as MessageEvent<string>;
        if (typeof message.data !== "string") {
          return;
        }
        try {
          onEvent(mapAgentRunEvent(JSON.parse(message.data) as AgentRunEventDto));
        } catch {
          // ignore malformed frames
        }
      });
      return () => {
        source.close();
      };
    },
    async answerRequest(projectId, runId, itemId, answer) {
      await postJson<unknown>(
        `${runBase(projectId, runId, baseUrl)}/items/${encodeURIComponent(itemId)}/answer`,
        toAnswerDto(answer),
      );
    },
  };
}
