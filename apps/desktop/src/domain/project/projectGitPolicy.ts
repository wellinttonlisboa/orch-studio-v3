/** Git policy fields for `.orch-v3/project.toml`. */
export interface ProjectGitPolicy {
  defaultRemote: string;
  defaultBaseBranch: string;
  cardBaseBranches: Array<{ cardType: string; baseBranch: string }>;
  branchPrefix?: string;
}

/** Input payload for persisting git policy. */
export type ProjectGitPolicyInput = ProjectGitPolicy;
