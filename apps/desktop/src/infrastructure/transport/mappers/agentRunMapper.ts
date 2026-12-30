import type {
  AgentAsk,
  AgentItem,
  AgentItemKind,
  AgentItemState,
  AgentRequest,
  AgentRequestAnswer,
  AgentRunEvent,
  AgentRunOutput,
  AgentRunSnapshot,
  AgentRunStatus,
  AgentRunSummary,
  AgentUsage,
  DiffLine,
  FileChange,
  PlanStep,
} from "@/domain/agentRun/agentRun";
import type { ContextWindow } from "@/domain/agentRun/contextWindow";
import type { WorkingAgent } from "@/domain/agentRun/workingAgent";
import type {
  AgentAskDto,
  AgentItemDto,
  AgentItemKindDto,
  AgentRequestAnswerDto,
  AgentRequestDto,
  AgentRunEventDto,
  AgentRunOutputDto,
  AgentRunSnapshotDto,
  AgentRunSummaryDto,
  AgentUsageDto,
  ContextWindowDto,
  FileChangeDto,
  UsageLimitDto,
  WorkingAgentDto,
} from "@/infrastructure/generated/bindings";

export function mapWorkingAgent(dto: WorkingAgentDto): WorkingAgent {
  return {
    run: mapAgentRunSnapshot(dto.run),
    conversationId: dto.run.conversation_id ?? null,
    projectId: dto.project_id,
    projectName: dto.project_name,
    title: dto.title,
    inProjectFolder: dto.in_project_folder,
    doing: dto.doing ?? null,
  };
}

export function mapAgentRunSnapshot(dto: AgentRunSnapshotDto): AgentRunSnapshot {
  return {
    id: dto.id,
    cardId: dto.card_id ?? null,
    stage: dto.stage ?? null,
    providerSlug: dto.provider_slug,
    status: dto.status as AgentRunStatus,
    takesAnswers: dto.takes_answers,
    waitsForPerson: dto.waits_for_person,
    startedAtUnixMs: dto.started_at_unix_ms ?? 0,
    finishedAtUnixMs: dto.finished_at_unix_ms ?? null,
  };
}

function mapUsage(dto: AgentUsageDto): AgentUsage {
  return {
    inputTokens: dto.input_tokens ?? null,
    cachedInputTokens: dto.cached_input_tokens ?? null,
    outputTokens: dto.output_tokens ?? null,
    reasoningTokens: dto.reasoning_tokens ?? null,
    costUsd: dto.cost_usd ?? null,
    coverage: dto.coverage as AgentUsage["coverage"],
  };
}

function mapContext(dto: ContextWindowDto): ContextWindow {
  return {
    beganTokens: dto.began_tokens ?? 0,
    usedTokens: dto.used_tokens ?? 0,
    sizeTokens: dto.size_tokens ?? null,
  };
}

export function mapFileChange(dto: FileChangeDto): FileChange {
  return {
    path: dto.path,
    kind: dto.kind as FileChange["kind"],
    added: dto.added ?? null,
    removed: dto.removed ?? null,
    lines: dto.lines.map((line) => ({
      kind: line.kind as DiffLine["kind"],
      number: line.number ?? null,
      text: line.text,
    })),
  };
}

function mapKind(dto: AgentItemKindDto): AgentItemKind {
  switch (dto.type) {
    case "command":
      return { type: "command", command: dto.command, exitCode: dto.exit_code ?? null };
    case "file_change":
      return { type: "file_change", files: dto.files.map(mapFileChange) };
    case "plan":
      return {
        type: "plan",
        steps: dto.steps.map((step) => ({
          text: step.text,
          state: step.state as PlanStep["state"],
        })),
      };
    case "context_compaction":
      return { type: "context_compaction", before: dto.before ?? null, after: dto.after ?? null };
    default:
      return dto;
  }
}

function mapAsk(dto: AgentAskDto): AgentAsk {
  if (dto.type === "permission") {
    return { type: "permission", reason: dto.reason, forRun: dto.for_run };
  }
  const questions = dto.questions.map(({ picks_many, ...question }) => ({
    ...question,
    picksMany: picks_many,
  }));
  return { type: "questions", questions };
}

function mapAnswer(dto: AgentRequestAnswerDto): AgentRequestAnswer {
  if (dto.type !== "answer") {
    return dto;
  }
  const answers = dto.answers.map((own) => ({ questionId: own.question_id, words: own.words }));
  return { type: "answer", answers };
}

export function toAnswerDto(answer: AgentRequestAnswer): AgentRequestAnswerDto {
  if (answer.type !== "answer") {
    return answer;
  }
  const answers = answer.answers.map((own) => ({ question_id: own.questionId, words: own.words }));
  return { type: "answer", answers };
}

function mapRequest(dto: AgentRequestDto): AgentRequest {
  return {
    ask: mapAsk(dto.ask),
    askedAtUnixMs: dto.asked_at_unix_ms ?? 0,
    answer: dto.answer ? mapAnswer(dto.answer) : null,
  };
}

function mapItem(dto: AgentItemDto): AgentItem {
  return {
    id: dto.id,
    parentId: dto.parent_id ?? null,
    kind: mapKind(dto.kind),
    state: dto.state as AgentItemState,
    output: dto.output,
    request: dto.request ? mapRequest(dto.request) : null,
    startedAtUnixMs: dto.started_at_unix_ms ?? 0,
    finishedAtUnixMs: dto.finished_at_unix_ms ?? null,
  };
}

function mapLimit(dto: UsageLimitDto): { resetsAtUnixMs: number | null } {
  return { resetsAtUnixMs: dto.resets_at_unix_ms ?? null };
}

export function mapAgentRunSummary(dto: AgentRunSummaryDto): AgentRunSummary {
  return {
    run: mapAgentRunSnapshot(dto.run),
    usage: mapUsage(dto.usage),
    context: dto.context ? mapContext(dto.context) : null,
    model: dto.model ?? null,
    actions: dto.actions,
    changedFiles: dto.changed_files,
    failure: dto.failure ?? null,
  };
}

export function mapAgentRunOutput(dto: AgentRunOutputDto): AgentRunOutput {
  return {
    run: mapAgentRunSnapshot(dto.run),
    items: dto.items.map(mapItem),
    usage: mapUsage(dto.usage),
    context: dto.context ? mapContext(dto.context) : null,
    limit: dto.limit ? mapLimit(dto.limit) : null,
    model: dto.model ?? null,
    raw: dto.raw,
    failure: dto.failure ?? null,
  };
}

export function mapAgentRunEvent(dto: AgentRunEventDto): AgentRunEvent {
  switch (dto.kind) {
    case "output":
      return { kind: "output", output: mapAgentRunOutput(dto.output) };
    case "status_changed":
      return { kind: "status_changed", status: dto.status as AgentRunStatus };
    case "item":
      return { kind: "item", item: mapItem(dto.item) };
    case "usage":
      return { kind: "usage", usage: mapUsage(dto.usage) };
    case "context":
      return { kind: "context", context: mapContext(dto.context) };
    case "limit":
      return { kind: "limit", limit: mapLimit(dto.limit) };
    default:
      return dto;
  }
}
