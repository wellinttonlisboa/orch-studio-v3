import type { MemoryKind } from "@/domain/knowledge/memory";

/** A part of what is known about a project. */
export type KnownPiece = {
  source: "memory" | "decision" | "document" | "card";
  /** An id, or the path of a document. */
  place: string;
  /** Title of the part. Empty when it has none. */
  heading: string;
  /** Of a memory. */
  kind: MemoryKind | null;
  text: string;
};

/** Name of the server of this app, where agents search what is known. */
export const KNOWLEDGE_SERVER = "code-studio";

/** What a search of an agent found. Null when it cannot be read, or found nothing. */
export function readFoundPieces(answer: string): KnownPiece[] | null {
  try {
    const all: unknown = JSON.parse(answer);
    const isPiece = (own: Partial<KnownPiece> | null) =>
      typeof own?.source === "string" &&
      typeof own.place === "string" &&
      typeof own.text === "string";
    return Array.isArray(all) && all.length > 0 && all.every(isPiece) ? all : null;
  } catch {
    return null;
  }
}
