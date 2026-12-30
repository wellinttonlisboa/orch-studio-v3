import type { AgentRunGateway } from "@/application/ports/agentRunGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { WorkingAgent } from "@/domain/agentRun/workingAgent";
import type {
  AgentRunEventDto,
  AgentRunOutputDto,
  PlanReminderDto,
  WorkingAgentDto,
} from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  deleteJson,
  getJson,
  postJson,
  putJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  mapAgentRunEvent,
  mapAgentRunOutput,
  mapWorkingAgent,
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
  const listeners = new Set<(agents: WorkingAgent[]) => void>();
  let activity: EventSource | null = null;
  const tell = (event: Event) => {
    const message = event as MessageEvent<string>;
    if (typeof message.data !== "string") {
      return;
    }
    try {
      const rows = JSON.parse(message.data) as WorkingAgentDto[];
      const agents = rows.map(mapWorkingAgent);
      for (const listener of listeners) {
        listener(agents);
      }
    } catch {
      // ignore malformed frames
    }
  };
  return {
    kind,
    async getRunOutput(projectId, runId) {
      const url = `${runBase(projectId, runId, baseUrl)}/output`;
      return mapAgentRunOutput(await getJson<AgentRunOutputDto>(url));
    },
    async listWorkingAgents() {
      const url = apiUrl("/api/working-agents", baseUrl);
      return (await getJson<WorkingAgentDto[]>(url)).map(mapWorkingAgent);
    },
    subscribeActivity(onAgents) {
      listeners.add(onAgents);
      if (!activity) {
        activity = new EventSource(apiUrl("/api/events/activity", baseUrl));
        activity.addEventListener("activity", tell);
      }
      return () => {
        listeners.delete(onAgents);
        if (listeners.size === 0 && activity) {
          activity.close();
          activity = null;
        }
      };
    },
    async stopRun(projectId, runId) {
      await postJson(`${runBase(projectId, runId, baseUrl)}/stop`, {});
    },
    async listPlanReminders(projectId) {
      const path = `/api/projects/${encodeURIComponent(projectId)}/plan-reminders`;
      const reminders = await getJson<PlanReminderDto[]>(apiUrl(path, baseUrl));
      return reminders.map((reminder) => reminder.run_id);
    },
    async changePlanReminder(projectId, runId, wanted) {
      const url = `${runBase(projectId, runId, baseUrl)}/plan-reminder`;
      await (wanted ? putJson(url, {}) : deleteJson(url));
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
