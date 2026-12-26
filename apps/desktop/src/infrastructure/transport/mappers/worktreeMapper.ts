import type { CardWorktreeSpec } from "@/domain/worktree/cardWorktreeSpec";
import type { WorktreeDriftStatus } from "@/domain/worktree/worktreeDriftStatus";
import type {
  CardWorktreeSpecDto,
  WorktreeDriftStatusDto,
} from "@/infrastructure/generated/bindings";

export function mapCardWorktreeSpec(dto: CardWorktreeSpecDto): CardWorktreeSpec {
  return {
    cardId: dto.card_id,
    baseRemote: dto.base_remote,
    baseBranch: dto.base_branch,
    baseSha: dto.base_sha,
    branchName: dto.branch_name,
    worktreePath: dto.worktree_path,
    materialized: dto.materialized,
    baseFromPolicy: dto.base_from_policy,
    overrideReason: dto.override_reason ?? undefined,
  };
}

export function mapWorktreeDrift(dto: WorktreeDriftStatusDto): WorktreeDriftStatus {
  return {
    behindCount: dto.behind_count,
    aheadCount: dto.ahead_count,
    baseBranch: dto.base_branch,
    baseSha: dto.base_sha,
    latestBaseSha: dto.latest_base_sha,
    dirtyFiles: dto.dirty_files,
    hasConflicts: dto.has_conflicts,
    offlineFallback: dto.offline_fallback,
  };
}
