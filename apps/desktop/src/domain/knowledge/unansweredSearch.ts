import type { MemoryPlace } from "@/domain/knowledge/memory";

/** Something that agents looked for and the project does not say. */
export type UnansweredSearch = {
  text: string;
  /** Who looked for it the last time. */
  origin: MemoryPlace;
  times: number;
  lastAtUnixMs: number;
};
