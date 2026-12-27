/** What was chosen about Git; what is null follows the next level. */
export interface GitChoices {
  remote: string | null;
  baseBranch: string | null;
  branchPrefix: string | null;
  /** With `{type}`, `{card_id}`, and `{slug}`. */
  branchNaming: string | null;
}

/** Choices of a level and, for a project, what rules there. */
export interface GitSettings {
  own: GitChoices;
  inEffect: GitChoices | null;
  /** How the branch of a card is called. Only for a project. */
  exampleBranch: string | null;
}
