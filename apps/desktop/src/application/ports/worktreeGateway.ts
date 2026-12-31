import type { TransportKind } from "@/application/ports/systemGateway";
import type { AdditionalRoot } from "@/domain/worktree/additionalRoot";
import type { AssistedExitPlan } from "@/domain/worktree/assistedExitPlan";
import type { CardWorktreeSpec } from "@/domain/worktree/cardWorktreeSpec";
import type { CardWorktreeStatus } from "@/domain/worktree/cardWorktreeStatus";
import type { PreviewBaseBranchChange } from "@/domain/worktree/previewBaseBranchChange";
import type { SyncWorktreeOutcome } from "@/domain/worktree/syncWorktreeOutcome";
import type { WorktreeDriftStatus } from "@/domain/worktree/worktreeDriftStatus";
import type { WorktreeProjectSettings } from "@/domain/worktree/worktreeProjectSettings";
import type {
  WorktreeRemovalAsk,
  WorktreeRemovalChoice,
} from "@/domain/worktree/worktreeRemovalAsk";

export type WorktreeGateway = {
  readonly kind: TransportKind;
  getCardWorktreeSpec(projectId: string, cardId: string): Promise<CardWorktreeSpec | null>;
  ensureCardWorktreeSpec(
    projectId: string,
    cardId: string,
    input: { baseBranchOverride?: string | null; overrideReason?: string | null },
  ): Promise<CardWorktreeSpec>;
  materializeCardWorktree(projectId: string, cardId: string): Promise<CardWorktreeSpec>;
  getWorktreeDrift(projectId: string, cardId: string): Promise<WorktreeDriftStatus>;
  syncWorktreeWithBase(
    projectId: string,
    cardId: string,
    mode: "rebase" | "merge",
  ): Promise<SyncWorktreeOutcome>;
  previewChangeBaseBranch(
    projectId: string,
    cardId: string,
    newBaseBranch: string,
  ): Promise<PreviewBaseBranchChange>;
  changeCardBaseBranch(
    projectId: string,
    cardId: string,
    input: { newBaseBranch: string; overrideReason?: string | null },
  ): Promise<CardWorktreeSpec>;
  planAssistedExit(projectId: string, cardId: string): Promise<AssistedExitPlan>;
  executeAssistedExit(
    projectId: string,
    cardId: string,
    title?: string | null,
  ): Promise<AssistedExitPlan>;
  listAdditionalRoots(projectId: string): Promise<AdditionalRoot[]>;
  addAdditionalRoot(
    projectId: string,
    input: Omit<AdditionalRoot, "id"> & { id: string },
  ): Promise<AdditionalRoot>;
  removeAdditionalRoot(projectId: string, rootId: string): Promise<void>;
  getWorktreeSettings(projectId: string): Promise<WorktreeProjectSettings>;
  saveWorktreeSettings(
    projectId: string,
    settings: WorktreeProjectSettings,
  ): Promise<WorktreeProjectSettings>;
  listCardWorktreeStatuses(projectId: string): Promise<CardWorktreeStatus[]>;
  getCardWorktreeStatus(projectId: string, cardId: string): Promise<CardWorktreeStatus>;
  createCardWorktree(projectId: string, cardId: string): Promise<CardWorktreeSpec>;
  removeCardWorktree(projectId: string, cardId: string, force: boolean): Promise<void>;
  listWorktreeRemovalAsks(projectId: string): Promise<WorktreeRemovalAsk[]>;
  answerWorktreeRemoval(
    projectId: string,
    cardId: string,
    choice: WorktreeRemovalChoice,
    force: boolean,
  ): Promise<void>;
};
