import type { TransportKind } from "@/application/ports/systemGateway";
import type { Sprint } from "@/domain/sprints/sprint";
import type { SprintReport } from "@/domain/sprints/sprintReport";
import type { SprintScope } from "@/domain/sprints/sprintScope";
import type { SprintStatus } from "@/domain/sprints/sprintStatus";

export interface CreateSprintInput {
  name: string;
  goal: string;
  startDateUnixMs: number;
  endDateUnixMs: number | null;
}

export interface UpdateSprintInput extends CreateSprintInput {
  status?: SprintStatus;
}

export interface SprintCard {
  projectId: string;
  cardId: string;
}

/** Port for sprint planning (project and global scopes). */
export interface SprintGateway {
  readonly kind: TransportKind;
  listSprints(scope: SprintScope, projectId?: string): Promise<Sprint[]>;
  createSprint(
    scope: SprintScope,
    projectId: string | null,
    input: CreateSprintInput,
  ): Promise<Sprint>;
  updateSprint(
    scope: SprintScope,
    projectId: string | null,
    sprintId: string,
    input: UpdateSprintInput,
  ): Promise<void>;
  deleteSprint(scope: SprintScope, projectId: string | null, sprintId: string): Promise<void>;
  /** Puts a card of a project in the sprint. */
  linkCard(
    scope: SprintScope,
    projectId: string | null,
    sprintId: string,
    card: SprintCard,
  ): Promise<void>;
  unlinkCard(
    scope: SprintScope,
    projectId: string | null,
    sprintId: string,
    card: SprintCard,
  ): Promise<void>;
  getSprintReport(
    scope: SprintScope,
    projectId: string | null,
    sprintId: string,
  ): Promise<SprintReport>;
}
