import type { IssueComment, IssueState } from "@/domain/issue/issue";

/** What changed in an issue since its card took it. */
export interface IssueChange {
  titleBefore: string | null;
  descriptionBefore: string | null;
  newComments: IssueComment[];
}

/** The issue of a card, also when the tracker cannot be read. */
export interface CardIssue {
  number: number;
  /** Page of the issue in the tracker. */
  page: string;
  title: string | null;
  description: string | null;
  state: IssueState | null;
  /** Why the tracker was not read. */
  unread: { code: string; subject: string } | null;
  change: IssueChange | null;
  /** Whether a person wrote in the card what the issue would replace. */
  cardWasEdited: boolean;
}
