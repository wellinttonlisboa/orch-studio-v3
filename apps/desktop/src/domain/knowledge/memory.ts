export const MEMORY_KINDS = ["decision", "how_to", "caution", "fact"] as const;

/** What a memory is good for. */
export type MemoryKind = (typeof MEMORY_KINDS)[number];

/** Who has it: the team, in the repository, or only the person, on this computer. */
export type MemoryOwner = "team" | "person";

/** What a person writes in a memory. */
export type MemoryDraft = { owner: MemoryOwner; kind: MemoryKind; text: string };

/** A card or a conversation whose agent began with a memory. */
export type MemoryUse = {
  ownerKind: "card" | "conversation";
  ownerId: string;
  /** Null when it is gone. */
  title: string | null;
  lastAtUnixMs: number;
};

/** Something that is good to know about a project. */
export type Memory = MemoryDraft & {
  id: string;
  createdAtUnixMs: number;
  updatedAtUnixMs: number;
  /** How many times agents began with it. */
  times: number;
  /** The last ones. */
  uses: MemoryUse[];
};

export const NEW_MEMORY: MemoryDraft = { owner: "team", kind: "fact", text: "" };
