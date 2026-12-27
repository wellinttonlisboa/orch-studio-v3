export const LEARN_MODES = ["ask", "always", "never"] as const;

/** What happens to what the agents learn. */
export type LearnMode = (typeof LEARN_MODES)[number];

/** Choices of a level. Null follows the next one. */
export type MemoryChoices = { remember: boolean | null; learn: LearnMode | null };

/** The choices, and what comes out of them. */
export type MemorySettings = { own: MemoryChoices; remembers: boolean; learns: LearnMode };
