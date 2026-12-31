import type { ActivityPulse, AgentRunGateway } from "@/application/ports/agentRunGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { WorkingAgent } from "@/domain/agentRun/workingAgent";
import type {
  ActivityEventDto,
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

const LAST_EVENT_KEY = "code-studio.activity.last-event-id";

function runBase(projectId: string, runId: string, baseUrl: string): string {
  return apiUrl(
    `/api/projects/${encodeURIComponent(projectId)}/runs/${encodeURIComponent(runId)}`,
    baseUrl,
  );
}

function readLastEventId(): string | null {
  try {
    return sessionStorage.getItem(LAST_EVENT_KEY);
  } catch {
    return null;
  }
}

function writeLastEventId(id: string) {
  try {
    sessionStorage.setItem(LAST_EVENT_KEY, id);
  } catch {
    // The stream still works when storage is blocked.
  }
}

function activityUrl(baseUrl: string, after: string | null): string {
  const path = after
    ? `/api/events/activity?after=${encodeURIComponent(after)}`
    : "/api/events/activity";
  return apiUrl(path, baseUrl);
}

function agentsOf(data: string): WorkingAgent[] | null {
  try {
    const parsed = JSON.parse(data) as ActivityEventDto | WorkingAgentDto[];
    const rows = Array.isArray(parsed) ? parsed : parsed.working_agents;
    return rows.map(mapWorkingAgent);
  } catch {
    return null;
  }
}

export function createHttpAgentRunGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): AgentRunGateway {
  const listeners = new Set<(agents: WorkingAgent[]) => void>();
  const changes = new Set<(kind: string) => void>();
  let activity: EventSource | null = null;
  let lastEventId = readLastEventId();

  const tell = (event: Event) => {
    const message = event as MessageEvent<string>;
    if (typeof message.data !== "string") {
      return;
    }
    if (message.lastEventId) {
      lastEventId = message.lastEventId;
      writeLastEventId(message.lastEventId);
    }
    const agents = agentsOf(message.data);
    if (!agents) {
      return;
    }
    for (const listener of listeners) {
      listener(agents);
    }
    try {
      const parsed = JSON.parse(message.data) as ActivityEventDto;
      if (parsed.kind) {
        for (const listener of changes) {
          listener(parsed.kind);
        }
      }
    } catch {
      // ignore malformed frames
    }
  };

  const open = () => {
    activity = new EventSource(activityUrl(baseUrl, lastEventId));
    activity.addEventListener("activity", tell);
  };

  const ensure = () => {
    if (!activity) {
      open();
    }
  };

  const closeIfIdle = () => {
    if (listeners.size === 0 && changes.size === 0 && activity) {
      activity.close();
      activity = null;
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
      ensure();
      return () => {
        listeners.delete(onAgents);
        closeIfIdle();
      };
    },
    subscribeActivityChanges(onChange) {
      changes.add(onChange);
      ensure();
      return () => {
        changes.delete(onChange);
        closeIfIdle();
      };
    },
    subscribeActivityEvents(onEvent) {
      const source = new EventSource(activityUrl(baseUrl, "0"));
      source.addEventListener("activity", (event) => {
        const message = event as MessageEvent<string>;
        if (typeof message.data !== "string") {
          return;
        }
        try {
          const parsed = JSON.parse(message.data) as ActivityEventDto;
          if (!parsed.kind) {
            return;
          }
          const pulse: ActivityPulse = {
            kind: parsed.kind,
            atUnixMs: parsed.at_unix_ms ?? 0,
          };
          onEvent(pulse);
        } catch {
          // ignore malformed frames
        }
      });
      return () => {
        source.close();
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
