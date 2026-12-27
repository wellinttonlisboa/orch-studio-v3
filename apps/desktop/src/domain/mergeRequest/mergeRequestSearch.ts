export const MERGE_REQUEST_VIEWS = ["open", "mine", "to_review", "merged"] as const;

export type MergeRequestView = (typeof MERGE_REQUEST_VIEWS)[number];

/** Which merge requests to show. */
export interface MergeRequestSearch {
  view: MergeRequestView;
  /** Part of the title, a whole branch, or the number. */
  text: string;
}
