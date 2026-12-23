import type { AdrStatus } from "@/domain/knowledge/adrStatus";

/** Architecture decision record. */
export interface Adr {
  id: string;
  title: string;
  context: string;
  decision: string;
  consequences: string;
  status: AdrStatus;
  createdAtUnixMs: number;
  updatedAtUnixMs: number;
}
