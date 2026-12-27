import type { CardType } from "@/domain/board/cardType";
import type { IssueOption } from "@/domain/issue/issueFilters";

/** What the team chose about where the issues come from. */
export interface IssueSourceChoice {
  /** Empty for none. */
  address: string;
  project: IssueOption | null;
  /** Type of the card by the name of the type of the issue. */
  cardTypes: Record<string, CardType>;
}

export interface IssueSource extends IssueSourceChoice {
  /** Whether what is sent there is encrypted. */
  encrypted: boolean;
  /** Whether this computer has a key for the address. */
  key: "kept" | "missing" | "address_changed";
  /** The address that the key was given for, when it is another one now. */
  previousAddress: string | null;
}

/** Whose key it is, and what it opens. */
export interface TrackerAccount {
  person: string;
  projects: IssueOption[];
}

/** Whether there is a list to show. */
export function canListIssues(source: IssueSource | null | undefined): boolean {
  return source?.key === "kept" && source.project !== null;
}

/** The name of the place in an address: `https://redmine.example.com/app` is there. */
export function addressHost(address: string): string {
  return address.replace(/^https?:\/\//, "").split("/")[0] ?? address;
}
