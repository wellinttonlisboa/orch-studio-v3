/** Pull request of a card branch. */
export type CardGitPullRequest = {
  number: number;
  title: string;
  body: string;
  url: string;
  draft: boolean;
  checks: string;
  base: string;
};
