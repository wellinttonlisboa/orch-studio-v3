import type { TransportKind } from "@/application/ports/systemGateway";
import type { CardIssue } from "@/domain/issue/cardIssue";
import type { Issue, IssuePage } from "@/domain/issue/issue";
import type { IssueFilters } from "@/domain/issue/issueFilters";
import type { IssueSearch } from "@/domain/issue/issueSearch";
import type { IssueSource, IssueSourceChoice, TrackerAccount } from "@/domain/issue/issueSource";

/** Port for the issues of a tracker, which is only read. */
export interface IssueGateway {
  readonly kind: TransportKind;
  /** Null for a project without a tracker. */
  getSource(projectId: string): Promise<IssueSource | null>;
  saveSource(projectId: string, choice: IssueSourceChoice): Promise<IssueSource | null>;
  /** Tries the key and keeps it. With null, uses the one of the address before. */
  saveKey(projectId: string, address: string, key: string | null): Promise<TrackerAccount>;
  getAccount(projectId: string): Promise<TrackerAccount>;
  getFilters(projectId: string): Promise<IssueFilters>;
  search(projectId: string, search: IssueSearch): Promise<IssuePage>;
  read(projectId: string, number: number): Promise<Issue>;
  /** Gives the id of the card. */
  createCard(projectId: string, number: number, ownerHandle: string | null): Promise<string>;
  /** Null for a card that did not come from an issue. */
  getCardIssue(projectId: string, cardId: string): Promise<CardIssue | null>;
  /** The card takes the text of now, or stays as it is. */
  decideChange(projectId: string, cardId: string, take: boolean): Promise<void>;
}
