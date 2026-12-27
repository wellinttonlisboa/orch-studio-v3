export const MEMORY_KINDS = ["decision", "how_to", "caution", "fact"] as const;

/** What a memory is good for. */
export type MemoryKind = (typeof MEMORY_KINDS)[number];

/** Who has it: the team, in the repository, or only the person, on this computer. */
export type MemoryOwner = "team" | "person";

/** What a memory says. */
export type MemoryWords = { kind: MemoryKind; text: string };

/** What a person writes in a memory. */
export type MemoryDraft = MemoryWords & { owner: MemoryOwner };

/** A card or a conversation. */
export type MemoryPlace = {
  ownerKind: "card" | "conversation";
  ownerId: string;
  /** Null when it is gone, or is on the computer of someone else. */
  title: string | null;
};

/** Something that is good to know about a project. */
export type Memory = MemoryDraft & {
  id: string;
  /** Where an agent learned it. Null for one that a person wrote. */
  origin: MemoryPlace | null;
  createdAtUnixMs: number;
  updatedAtUnixMs: number;
  /** How many times agents began with it. */
  times: number;
  /** The last places where they did. */
  uses: (MemoryPlace & { lastAtUnixMs: number })[];
};

export const NEW_MEMORY: MemoryDraft = { owner: "team", kind: "fact", text: "" };

export const MEMORY_ORIGINS = ["all", "conversation", "card", "written"] as const;
export type MemoryOriginFilter = (typeof MEMORY_ORIGINS)[number];

export function comesFrom(memory: Memory, origin: MemoryOriginFilter): boolean {
  return origin === "all" || (memory.origin?.ownerKind ?? "written") === origin;
}
