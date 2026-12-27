import type { MemoryKind } from "@/domain/knowledge/memory";

/** A part of what is known about a project. */
export type KnownPiece = {
  source: "memory" | "decision" | "document";
  /** An id, or the path of a document. */
  place: string;
  /** Title of the part. Empty when it has none. */
  heading: string;
  /** Of a memory. */
  kind: MemoryKind | null;
  text: string;
};
