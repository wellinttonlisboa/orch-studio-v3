import type { TransportKind } from "@/application/ports/systemGateway";
import type { WorktreeGateway } from "@/application/ports/worktreeGateway";
import type { AdditionalRoot } from "@/domain/worktree/additionalRoot";
import type { AssistedExitPlan } from "@/domain/worktree/assistedExitPlan";
import type {
  AdditionalRootDto,
  AssistedExitPlanDto,
  CardWorktreeSpecDto,
  PreviewBaseBranchChangeDto,
  SyncWorktreeOutcomeDto,
  WorktreeDriftStatusDto,
} from "@/infrastructure/generated/bindings";
import {
  mapCardWorktreeSpec,
  mapWorktreeDrift,
} from "@/infrastructure/transport/mappers/worktreeMapper";
import { apiUrl, deleteJson, getJson, postJson, putJson, resolveApiBaseUrl } from "./client";

function projectPath(projectId: string, baseUrl: string, suffix: string): string {
  return apiUrl(`/api/v3/projects/${encodeURIComponent(projectId)}${suffix}`, baseUrl);
}

function mapAdditionalRoot(dto: AdditionalRootDto): AdditionalRoot {
  return {
    id: dto.id,
    label: dto.label,
    path: dto.path,
    readOnly: dto.read_only,
    overlayMode: dto.overlay_mode,
  };
}

function mapAssistedExit(dto: AssistedExitPlanDto): AssistedExitPlan {
  return {
    ready: dto.ready,
    targetBaseBranch: dto.target_base_branch,
    featureBranch: dto.feature_branch,
    prUrl: dto.pr_url ?? undefined,
    ghCommandPreview: dto.gh_command_preview ?? undefined,
    blockers: dto.blockers.map((b: { kind: string }) => ({
      kind: b.kind,
      detail: JSON.stringify(b),
    })),
    cleanWorkingTree: dto.clean_working_tree,
    driftBehind: dto.drift_behind,
  };
}

export function createHttpWorktreeGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): WorktreeGateway {
  return {
    kind,
    async getCardWorktreeSpec(projectId, cardId) {
      const dto = await getJson<CardWorktreeSpecDto | null>(
        projectPath(projectId, baseUrl, `/cards/${encodeURIComponent(cardId)}/worktree-spec`),
      );
      return dto ? mapCardWorktreeSpec(dto) : null;
    },
    async ensureCardWorktreeSpec(projectId, cardId, input) {
      const dto = await putJson<CardWorktreeSpecDto>(
        projectPath(projectId, baseUrl, `/cards/${encodeURIComponent(cardId)}/worktree-spec`),
        {
          base_branch_override: input.baseBranchOverride ?? null,
          override_reason: input.overrideReason ?? null,
        },
      );
      return mapCardWorktreeSpec(dto);
    },
    async materializeCardWorktree(projectId, cardId) {
      const dto = await postJson<CardWorktreeSpecDto>(
        projectPath(
          projectId,
          baseUrl,
          `/cards/${encodeURIComponent(cardId)}/worktree-spec/materialize`,
        ),
        {},
      );
      return mapCardWorktreeSpec(dto);
    },
    async getWorktreeDrift(projectId, cardId) {
      const dto = await getJson<WorktreeDriftStatusDto>(
        projectPath(projectId, baseUrl, `/cards/${encodeURIComponent(cardId)}/worktree-drift`),
      );
      return mapWorktreeDrift(dto);
    },
    async syncWorktreeWithBase(projectId, cardId, mode) {
      const dto = await postJson<SyncWorktreeOutcomeDto>(
        projectPath(projectId, baseUrl, `/cards/${encodeURIComponent(cardId)}/worktree-sync`),
        { mode },
      );
      if (dto.kind === "synced") {
        return { kind: "synced" };
      }
      if (dto.kind === "conflicts") {
        return { kind: "conflicts", files: dto.files };
      }
      return { kind: "blocked", reason: dto.reason };
    },
    async previewChangeBaseBranch(projectId, cardId, newBaseBranch) {
      const dto = await postJson<PreviewBaseBranchChangeDto>(
        projectPath(projectId, baseUrl, `/cards/${encodeURIComponent(cardId)}/change-base/preview`),
        { new_base_branch: newBaseBranch },
      );
      return {
        oldBaseBranch: dto.old_base_branch,
        newBaseBranch: dto.new_base_branch,
        commitsToReplay: dto.commits_to_replay,
        potentialConflictWarning: dto.potential_conflict_warning,
      };
    },
    async changeCardBaseBranch(projectId, cardId, input) {
      const dto = await postJson<CardWorktreeSpecDto>(
        projectPath(projectId, baseUrl, `/cards/${encodeURIComponent(cardId)}/change-base`),
        {
          new_base_branch: input.newBaseBranch,
          override_reason: input.overrideReason ?? null,
        },
      );
      return mapCardWorktreeSpec(dto);
    },
    async planAssistedExit(projectId, cardId) {
      const dto = await getJson<AssistedExitPlanDto>(
        projectPath(projectId, baseUrl, `/cards/${encodeURIComponent(cardId)}/assisted-exit/plan`),
      );
      return mapAssistedExit(dto);
    },
    async executeAssistedExit(projectId, cardId, title) {
      const dto = await postJson<AssistedExitPlanDto>(
        projectPath(
          projectId,
          baseUrl,
          `/cards/${encodeURIComponent(cardId)}/assisted-exit/execute`,
        ),
        { title: title ?? null },
      );
      return mapAssistedExit(dto);
    },
    async listAdditionalRoots(projectId) {
      const list = await getJson<AdditionalRootDto[]>(
        projectPath(projectId, baseUrl, "/workspace/additional-roots"),
      );
      return list.map(mapAdditionalRoot);
    },
    async addAdditionalRoot(projectId, input) {
      const dto = await postJson<AdditionalRootDto>(
        projectPath(projectId, baseUrl, "/workspace/additional-roots"),
        {
          id: input.id,
          label: input.label,
          path: input.path,
          read_only: input.readOnly,
          overlay_mode: input.overlayMode,
        },
      );
      return mapAdditionalRoot(dto);
    },
    async removeAdditionalRoot(projectId, rootId) {
      await deleteJson(
        projectPath(
          projectId,
          baseUrl,
          `/workspace/additional-roots/${encodeURIComponent(rootId)}`,
        ),
      );
    },
  };
}
