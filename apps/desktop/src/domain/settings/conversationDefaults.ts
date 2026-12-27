import type { PermissionMode } from "@/domain/permissions/interactiveApproval";

/** Whether a conversation gets a folder of its own when an agent already works in the project. */
export const SEPARATE_COPIES = ["ask", "always", "never"] as const;
export type SeparateCopy = (typeof SEPARATE_COPIES)[number];

/** How a new conversation begins; what is null follows the next level. */
export interface ConversationChoices {
  /** Without any, the CLI that was used last. */
  provider: string | null;
  permission: PermissionMode | null;
  separateCopy: SeparateCopy | null;
}

/** Choices of a level, and what comes out of them. */
export interface ConversationDefaults {
  own: ConversationChoices;
  inEffect: ConversationChoices;
}

/** What applies where nobody chose. */
export const FIRST_PERMISSION: PermissionMode = "approval_required";
export const FIRST_SEPARATE_COPY: SeparateCopy = "ask";
