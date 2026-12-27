import type { MemoryPlace, MemoryWords } from "@/domain/knowledge/memory";

/** Something that an agent learned. No agent reads it until a person keeps it. */
export type MemoryProposal = MemoryWords & {
  id: string;
  origin: MemoryPlace;
  /** The memory that it says the opposite of. */
  replaces: { id: string; text: string } | null;
  createdAtUnixMs: number;
};

/** What a person decides about proposals. */
export type ProposalDecision =
  { type: "keep" | "discard"; ids: string[] } | { type: "correct"; id: string; words: MemoryWords };
