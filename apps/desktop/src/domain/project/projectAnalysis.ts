import type { DetectedStack } from "@/domain/project/detectedStack";

/** Read-only workspace inspection before registration. */
export interface ProjectAnalysis {
  rootPath: string;
  directoryExists: boolean;
  isGitRepo: boolean;
  gitBranch?: string;
  hasOrchV3: boolean;
  hasAgentsMd: boolean;
  detectedStacks: DetectedStack[];
  detectedAgentsCount: number;
  localBranches: string[];
  remoteBranches: string[];
  suggestedDefaultBaseBranch?: string;
}
