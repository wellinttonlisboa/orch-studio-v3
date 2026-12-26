import type { TransportKind } from "@/application/ports/systemGateway";
import type { CardJourneyStep } from "@/domain/board/cardJourneyStep";
import type { HookTiming } from "@/domain/stageHook/hookTiming";
import type { StageHook, UpsertStageHookInput } from "@/domain/stageHook/stageHook";
import type { StageHookExecution } from "@/domain/stageHook/stageHookExecution";

export type ListStageHooksParams = {
  projectId?: string | null;
  stage?: CardJourneyStep;
  timing?: HookTiming;
};

export type StageHooksGateway = {
  readonly kind: TransportKind;
  listStageHooks(params: ListStageHooksParams): Promise<StageHook[]>;
  upsertStageHook(input: UpsertStageHookInput): Promise<StageHook>;
  deleteStageHook(hookId: string): Promise<void>;
  listCardStageHookExecutions(
    projectId: string,
    cardId: string,
    limit?: number,
  ): Promise<StageHookExecution[]>;
};
