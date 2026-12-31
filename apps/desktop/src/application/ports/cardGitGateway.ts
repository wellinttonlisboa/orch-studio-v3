import type { TransportKind } from "@/application/ports/systemGateway";
import type { CardGitDiff } from "@/domain/cardGit/cardGitDiff";
import type { CardGitStatus } from "@/domain/cardGit/cardGitStatus";

/** Git actions of a card worktree. */
export type CardGitGateway = {
  readonly kind: TransportKind;
  getStatus(projectId: string, cardId: string): Promise<CardGitStatus>;
  getDiffs(projectId: string, cardId: string, path?: string): Promise<CardGitDiff[]>;
  stage(projectId: string, cardId: string, paths: string[]): Promise<void>;
  unstage(projectId: string, cardId: string, paths: string[]): Promise<void>;
  discard(projectId: string, cardId: string, paths: string[], confirm: boolean): Promise<void>;
  commit(projectId: string, cardId: string, message: string): Promise<string>;
  amend(projectId: string, cardId: string, message: string): Promise<string>;
  commitAndPush(projectId: string, cardId: string, message: string): Promise<string>;
  push(projectId: string, cardId: string, force: boolean, confirmForce: boolean): Promise<void>;
  pull(projectId: string, cardId: string): Promise<void>;
  fetch(projectId: string, cardId: string): Promise<void>;
  sync(projectId: string, cardId: string): Promise<void>;
  generateMessage(projectId: string, cardId: string): Promise<string>;
  openPr(
    projectId: string,
    cardId: string,
    input: { title: string; description: string; draft: boolean },
  ): Promise<number>;
};
