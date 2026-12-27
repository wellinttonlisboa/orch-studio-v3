import type { TransportKind } from "@/application/ports/systemGateway";
import type { CardChanges, CardChangesToSend } from "@/domain/mergeRequest/cardChanges";
import type {
  AgentRequest,
  MergeRequest,
  MergeRequestPage,
  MergeRequestSummary,
  NewMergeRequest,
} from "@/domain/mergeRequest/mergeRequest";
import type { FileDiff, MergeRequestCode } from "@/domain/mergeRequest/mergeRequestCode";
import type { MergeRequestSearch } from "@/domain/mergeRequest/mergeRequestSearch";
import type { ProjectHost } from "@/domain/mergeRequest/projectHost";

/** Port for the merge requests of a project. The app only opens them. */
export interface MergeRequestGateway {
  readonly kind: TransportKind;
  getHost(projectId: string): Promise<ProjectHost>;
  /** Tries the key and keeps it. */
  saveKey(projectId: string, address: string, key: string): Promise<void>;
  /** `after` is where the last page ended. */
  search(
    projectId: string,
    search: MergeRequestSearch,
    after: string | null,
  ): Promise<MergeRequestPage>;
  read(projectId: string, number: number): Promise<MergeRequest>;
  readCode(projectId: string, number: number): Promise<MergeRequestCode>;
  /** Starts the agent of the card. */
  askAgent(projectId: string, number: number, request: AgentRequest): Promise<void>;
  /** Null for a card whose branch no merge request brings. */
  getOfCard(projectId: string, cardId: string): Promise<MergeRequestSummary | null>;
  getChanges(projectId: string, cardId: string): Promise<CardChanges>;
  /** What changed in one of the files that are in no commit. */
  readChange(projectId: string, cardId: string, path: string): Promise<FileDiff>;
  sendChanges(projectId: string, cardId: string, own: CardChangesToSend): Promise<void>;
  /** Joins what somebody sent to the branch with what is here. */
  bringBranch(projectId: string, cardId: string): Promise<void>;
  /** Starts the agent with why the commit was refused. */
  askAgentAboutCommit(projectId: string, cardId: string, output: string): Promise<void>;
  /** Sends the branch of the card, and gives the number of the merge request. */
  openOfCard(projectId: string, cardId: string, own: NewMergeRequest): Promise<number>;
}
