/** One Draft PR of the linked changeset. */
export interface ChangesetEntry {
  order: number;
  projectId: string;
  cardId: string | null;
  title: string;
  pullRequest: string | null;
  checks: string;
  additions: number;
  deletions: number;
  mergeAfter: string | null;
}
