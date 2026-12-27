import type { TransportKind } from "@/application/ports/systemGateway";
import type { CardWorkStage } from "@/domain/board/cardStage";
import type { HookTiming } from "@/domain/stageHook/hookTiming";
import type { StageHook, UpsertStageHookInput } from "@/domain/stageHook/stageHook";
import type { StageHookExecution } from "@/domain/stageHook/stageHookExecution";

export type ListStageHooksParams = {
  projectId?: string | null;
  stage?: CardWorkStage;
  timing?: HookTiming;
};

export type StageHooksGateway = {
  readonly kind: TransportKind;
  listStageHooks(params: ListStageHooksParams): Promise<StageHook[]>;
  upsertStageHook(input: UpsertStageHookInput): Promise<StageHook>;
  /** The project tells where it is; with null, it is a general one. */
  deleteStageHook(hookId: string, projectId: string | null): Promise<void>;
  listCardStageHookExecutions(
    projectId: string,
    cardId: string,
    limit?: number,
  ): Promise<StageHookExecution[]>;
};
