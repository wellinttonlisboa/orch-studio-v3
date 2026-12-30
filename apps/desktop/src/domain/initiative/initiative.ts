import type { ChangesetEntry } from "@/domain/initiative/changesetEntry";
import type { ChildCard } from "@/domain/initiative/childCard";
import type { ContractCheck } from "@/domain/initiative/contractCheck";
import type { InitiativeNote } from "@/domain/initiative/initiativeNote";
import type { InitiativeStatus } from "@/domain/initiative/initiativeStatus";
import type { SharedContract } from "@/domain/initiative/sharedContract";

/** Cross-project work: contract, waves of child cards, and a linked changeset. */
export interface Initiative {
  id: string;
  title: string;
  workspaceId: string;
  projectIds: string[];
  prompt: string;
  status: InitiativeStatus;
  contracts: SharedContract[];
  checks: ContractCheck[];
  children: ChildCard[];
  changeset: ChangesetEntry[];
  feedback: string | null;
  providerSlug: string;
  createdAtUnixMs: number;
  approvedAtUnixMs: number | null;
  registryCommit: string | null;
  reposDone: number;
  currentWave: number;
  notes: InitiativeNote[];
}
