import { parseCardWorkStage } from "@/domain/board/cardStage";
import { parseHookTiming } from "@/domain/stageHook/hookTiming";
import type { StageHook, UpsertStageHookInput } from "@/domain/stageHook/stageHook";
import type { StageHookExecution } from "@/domain/stageHook/stageHookExecution";
import type {
  StageHookDto,
  StageHookExecutionDto,
  UpsertStageHookBody,
} from "@/infrastructure/generated/bindings";

function requireStep(raw: string): StageHook["stage"] {
  const step = parseCardWorkStage(raw);
  if (!step) {
    throw new Error(`invalid journey step: ${raw}`);
  }
  return step;
}

function requireTiming(raw: string): StageHook["timing"] {
  const timing = parseHookTiming(raw);
  if (!timing) {
    throw new Error(`invalid hook timing: ${raw}`);
  }
  return timing;
}

export function mapStageHook(dto: StageHookDto): StageHook {
  return {
    id: dto.id,
    projectId: dto.project_id ?? null,
    stage: requireStep(dto.stage),
    timing: requireTiming(dto.timing),
    name: dto.name,
    command: dto.command,
    timeoutSecs: dto.timeout_secs,
    failClosed: dto.fail_closed,
    enabled: dto.enabled,
    confirmed: dto.confirmed,
  };
}

export function mapStageHookExecution(dto: StageHookExecutionDto): StageHookExecution {
  return {
    hookId: dto.hook_id,
    cardId: dto.card_id,
    stage: requireStep(dto.stage),
    timing: requireTiming(dto.timing),
    exitCode: dto.exit_code,
    stdoutExcerpt: dto.stdout_excerpt,
    stderrExcerpt: dto.stderr_excerpt,
    durationMs: dto.duration_ms,
    succeeded: dto.succeeded,
    executedAtUnixMs: dto.executed_at_unix_ms,
  };
}

export function toUpsertStageHookBody(hook: UpsertStageHookInput): UpsertStageHookBody {
  return {
    id: hook.id,
    project_id: hook.projectId,
    stage: hook.stage,
    timing: hook.timing,
    name: hook.name,
    command: hook.command,
    timeout_secs: hook.timeoutSecs,
    fail_closed: hook.failClosed,
    enabled: hook.enabled,
  };
}
