/** Durable project memory entry. */
export interface ProjectMemory {
  id: string;
  title: string;
  content: string;
  tags: string[];
  source: string;
  kind: string;
  createdAtUnixMs: number;
  updatedAtUnixMs: number;
}
