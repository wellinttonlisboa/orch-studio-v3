import type { NewAttachment } from "@/domain/agentSession/attachment";

/** Reads what a person pastes, drops, or picks. */
export interface AttachedFiles {
  /** Gives nothing for what an agent cannot read, or that is too large. */
  read(file: File): Promise<NewAttachment | null>;
  /** Gives a small square picture, as a `data:` address. */
  readIcon(file: File): Promise<string | null>;
}
