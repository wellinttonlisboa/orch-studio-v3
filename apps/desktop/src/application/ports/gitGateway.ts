import type { TransportKind } from "@/application/ports/systemGateway";
import type { GitStatus } from "@/domain/git/gitStatus";

/** Port for git operations in a project workspace. */
export interface GitGateway {
  readonly kind: TransportKind;
  getStatus(projectId: string): Promise<GitStatus>;
  stage(projectId: string, paths: string[]): Promise<void>;
  unstage(projectId: string, paths: string[]): Promise<void>;
  commit(projectId: string, message: string): Promise<void>;
}
