import { parseCardWorkStage } from "@/domain/board/cardStage";
import type { ProjectHubEntry } from "@/domain/project/projectHubEntry";

/** Wire shape for `GET /api/hub`. */
export interface ProjectHubEntryDtoWire {
  id: string;
  display_name: string;
  path: string;
  short_path: string;
  favorite: boolean;
  last_opened_at?: string | null;
  last_activity_label?: string | null;
  health_status: string;
  needs_attention: boolean;
  git: {
    has_git: boolean;
    current_branch?: string | null;
    dirty_change_count: number;
    worktree_count: number;
    is_clean: boolean;
    base_branch?: string | null;
    default_remote?: string | null;
    local_branches: string[];
    remote_branches: string[];
  };
  layout: {
    initialized: boolean;
    spec_kit_detected: boolean;
    hub_label: string;
    has_constitution: boolean;
    constitution_source?: string | null;
  };
  doctor: {
    level: string;
    pass_count: number;
    warn_count: number;
    fail_count: number;
    total_count: number;
    worst: string | null;
  };
  counts: {
    active_cards: number;
    vault_secret_count: number;
    active_agent_sessions: number;
  };
  stacks: string[];
  cards_by_stage: { stage: string; count: number }[];
}

export function mapProjectHubEntry(dto: ProjectHubEntryDtoWire): ProjectHubEntry {
  return {
    id: dto.id,
    displayName: dto.display_name,
    path: dto.path,
    shortPath: dto.short_path,
    favorite: dto.favorite,
    lastOpenedAt: dto.last_opened_at ?? undefined,
    lastActivityLabel: dto.last_activity_label ?? undefined,
    healthStatus: dto.health_status,
    needsAttention: dto.needs_attention,
    git: {
      hasGit: dto.git.has_git,
      currentBranch: dto.git.current_branch ?? undefined,
      dirtyChangeCount: dto.git.dirty_change_count,
      worktreeCount: dto.git.worktree_count,
      isClean: dto.git.is_clean,
      baseBranch: dto.git.base_branch ?? undefined,
      defaultRemote: dto.git.default_remote ?? undefined,
      localBranches: dto.git.local_branches,
      remoteBranches: dto.git.remote_branches,
    },
    layout: {
      initialized: dto.layout.initialized,
      specKitDetected: dto.layout.spec_kit_detected,
      hubLabel: dto.layout.hub_label as ProjectHubEntry["layout"]["hubLabel"],
      hasConstitution: dto.layout.has_constitution,
      constitutionSource:
        dto.layout.constitution_source === "project"
          ? "project"
          : dto.layout.constitution_source === "spec_kit"
            ? "spec_kit"
            : undefined,
    },
    doctor: {
      level: dto.doctor.level as ProjectHubEntry["doctor"]["level"],
      passCount: dto.doctor.pass_count,
      warnCount: dto.doctor.warn_count,
      failCount: dto.doctor.fail_count,
      totalCount: dto.doctor.total_count,
      worst: dto.doctor.worst,
    },
    counts: {
      activeCards: dto.counts.active_cards,
      vaultSecretCount: dto.counts.vault_secret_count,
      activeAgentSessions: dto.counts.active_agent_sessions,
    },
    stacks: dto.stacks,
    cardsByStage: dto.cards_by_stage.flatMap(({ stage, count }) => {
      const known = parseCardWorkStage(stage);
      return known ? [{ stage: known, count }] : [];
    }),
  };
}
