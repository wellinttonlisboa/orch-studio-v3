import type { TransportKind } from "@/application/ports/systemGateway";
import type { Initiative } from "@/domain/initiative/initiative";

/** Port for initiatives. */
export interface InitiativeGateway {
  readonly kind: TransportKind;
  listInitiatives(): Promise<Initiative[]>;
  createInitiative(input: {
    title?: string;
    workspaceId: string;
    projectIds: string[];
    prompt: string;
    providerSlug: string;
  }): Promise<Initiative>;
  showInitiative(id: string): Promise<Initiative>;
  approveContract(id: string): Promise<Initiative>;
  requestChanges(id: string, feedback: string): Promise<Initiative>;
  stopInitiative(id: string): Promise<Initiative>;
  cancelInitiative(id: string, confirmed: boolean): Promise<Initiative>;
  reviewChangeset(id: string): Promise<Initiative>;
}
