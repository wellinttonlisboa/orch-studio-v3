import type { CardStage } from "@/domain/board/cardStage";

/** Where an issue stands, in the words of the tracker. */
export interface IssueState {
  name: string;
  closed: boolean;
}

export interface IssueSummary {
  number: number;
  title: string;
  /** Name of its type in the tracker. */
  kind: string;
  state: IssueState;
  assignee: string | null;
  /** The card that came from it, while it is on the board. */
  card: { id: string; stage: CardStage } | null;
}

export interface IssuePage {
  issues: IssueSummary[];
  /** How many there are in all pages. */
  total: number;
  pageSize: number;
}

export interface IssueComment {
  id: number;
  author: string;
  text: string;
  writtenAtUnixMs: number;
}

export interface Issue extends IssueSummary {
  /** Page of the issue in the tracker. */
  page: string;
  description: string;
  priority: string | null;
  version: string | null;
  /** As `2027-01-09`. */
  dueDate: string | null;
  author: string;
  openedAtUnixMs: number;
  attachments: { name: string; bytes: number }[];
  comments: IssueComment[];
}
