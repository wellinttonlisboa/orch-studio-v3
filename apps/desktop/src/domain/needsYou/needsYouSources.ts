import type { BoardCard } from "@/domain/board/card";
import type { DoctorCheck } from "@/domain/doctor/doctorCheck";
import type { AgentQuestion, Approval } from "@/domain/flow/flowTypes";
import type { AttentionItem } from "@/domain/notifications/attentionItem";
import type { InteractiveApproval } from "@/domain/permissions/interactiveApproval";
import type { WorktreeRemovalAsk } from "@/domain/worktree/worktreeRemovalAsk";

/** The lists that Needs you reads, already loaded. */
export type NeedsYouSources = {
  cards: BoardCard[];
  checks: DoctorCheck[];
  approvals: Approval[];
  questions: AgentQuestion[];
  attention: AttentionItem[];
  permissions: InteractiveApproval[];
  worktreeAsks?: WorktreeRemovalAsk[];
};
