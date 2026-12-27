import { createContext, useContext } from "react";
import type { AgentGateway } from "@/application/ports/agentGateway";
import type { AgentProfileGateway } from "@/application/ports/agentProfileGateway";
import type { AgentRunGateway } from "@/application/ports/agentRunGateway";
import type { AgentSessionGateway } from "@/application/ports/agentSessionGateway";
import type { AppQuit } from "@/application/ports/appQuit";
import type { ApprovalsGateway } from "@/application/ports/approvalsGateway";
import type { AppUpdateGateway } from "@/application/ports/appUpdateGateway";
import type { AttentionSettingsGateway } from "@/application/ports/attentionSettingsGateway";
import type { AutomationsGateway } from "@/application/ports/automationsGateway";
import type { BoardGateway } from "@/application/ports/boardGateway";
import type { CardOrchestrationGateway } from "@/application/ports/cardOrchestrationGateway";
import type { DevicesGateway } from "@/application/ports/devicesGateway";
import type { DoctorGateway } from "@/application/ports/doctorGateway";
import type { ExternalLinks } from "@/application/ports/externalLinks";
import type { FlowGateway } from "@/application/ports/flowGateway";
import type { GitGateway } from "@/application/ports/gitGateway";
import type { IssueGateway } from "@/application/ports/issueGateway";
import type { JournalGateway } from "@/application/ports/journalGateway";
import type { KnowledgeGateway } from "@/application/ports/knowledgeGateway";
import type { LabelGroupsGateway } from "@/application/ports/labelGroupsGateway";
import type { McpGateway } from "@/application/ports/mcpGateway";
import type { MergeRequestGateway } from "@/application/ports/mergeRequestGateway";
import type { NotificationsGateway } from "@/application/ports/notificationsGateway";
import type { PersonNotices } from "@/application/ports/personNotices";
import type { ProjectFilesGateway } from "@/application/ports/projectFilesGateway";
import type { ProjectGateway } from "@/application/ports/projectGateway";
import type { QualityGateway } from "@/application/ports/qualityGateway";
import type { RagGateway } from "@/application/ports/ragGateway";
import type { ReadModelGateway } from "@/application/ports/readModelGateway";
import type { SessionDurableGateway } from "@/application/ports/sessionDurableGateway";
import type { SettingsGateway } from "@/application/ports/settingsGateway";
import type { SkillsGateway } from "@/application/ports/skillsGateway";
import type { SpecKitGateway } from "@/application/ports/specKitGateway";
import type { SprintGateway } from "@/application/ports/sprintGateway";
import type { StageHooksGateway } from "@/application/ports/stageHooksGateway";
import type { SupportBundleGateway } from "@/application/ports/supportBundleGateway";
import type { SystemGateway } from "@/application/ports/systemGateway";
import type { TerminalGateway } from "@/application/ports/terminalGateway";
import type { UsageGateway } from "@/application/ports/usageGateway";
import type { VaultGateway } from "@/application/ports/vaultGateway";
import type { VerificationGateway } from "@/application/ports/verificationGateway";
import type { WorktreeGateway } from "@/application/ports/worktreeGateway";

/** Every outbound port that hooks use. The composition root fills it. */
export type Gateways = {
  appUpdate: AppUpdateGateway;
  system: SystemGateway;
  doctor: DoctorGateway;
  agent: AgentGateway;
  agentProfile: AgentProfileGateway;
  agentRun: AgentRunGateway;
  agentSession: AgentSessionGateway;
  project: ProjectGateway;
  usage: UsageGateway;
  projectFiles: ProjectFilesGateway;
  board: BoardGateway;
  labelGroups: LabelGroupsGateway;
  cardOrchestration: CardOrchestrationGateway;
  git: GitGateway;
  issue: IssueGateway;
  mergeRequest: MergeRequestGateway;
  journal: JournalGateway;
  terminal: TerminalGateway;
  sprint: SprintGateway;
  knowledge: KnowledgeGateway;
  rag: RagGateway;
  mcp: McpGateway;
  externalLinks: ExternalLinks;
  personNotices: PersonNotices;
  appQuit: AppQuit;
  flow: FlowGateway;
  settings: SettingsGateway;
  skills: SkillsGateway;
  quality: QualityGateway;
  readModel: ReadModelGateway;
  devices: DevicesGateway;
  notifications: NotificationsGateway;
  approvals: ApprovalsGateway;
  automations: AutomationsGateway;
  attentionSettings: AttentionSettingsGateway;
  supportBundle: SupportBundleGateway;
  vault: VaultGateway;
  specKit: SpecKitGateway;
  sessionDurable: SessionDurableGateway;
  worktree: WorktreeGateway;
  verification: VerificationGateway;
  stageHooks: StageHooksGateway;
};

export const GatewaysContext = createContext<Gateways | null>(null);

export function useGateways(): Gateways {
  const gateways = useContext(GatewaysContext);
  if (!gateways) {
    throw new Error("useGateways must be used within GatewaysProvider");
  }
  return gateways;
}
