import type { MessageAttachment, NewMessage } from "@/domain/agentSession/attachment";
import type { PermissionMode } from "@/domain/permissions/interactiveApproval";

/** A message that waits for the agent to end. */
export type QueuedMessage = {
  id: string;
  content: string;
  providerSlug: string;
  permission: PermissionMode;
  attachments: MessageAttachment[];
};

/** What a person does with the messages that wait. */
export type QueueChange =
  | { type: "add"; message: NewMessage & { providerSlug: string; permission: PermissionMode } }
  | { type: "rewrite"; id: string; content: string }
  | { type: "remove"; id: string }
  | { type: "reorder"; ids: string[] }
  /** It goes before the others, and the agent stops what it is doing. */
  | { type: "send"; id: string };

/** The queue as it will be. What only the server knows stays as it is. */
export function withQueueChange(queue: QueuedMessage[], change: QueueChange): QueuedMessage[] {
  switch (change.type) {
    case "rewrite":
      return queue.map((own) =>
        own.id === change.id ? { ...own, content: change.content.trim() } : own,
      );
    case "remove":
      return queue.filter((own) => own.id !== change.id);
    case "reorder": {
      const place = (own: QueuedMessage) => {
        const at = change.ids.indexOf(own.id);
        return at < 0 ? change.ids.length : at;
      };
      return queue.toSorted((left, right) => place(left) - place(right));
    }
    default:
      return queue;
  }
}

/** The ids with one of them in another place. */
export function movedTo(ids: string[], id: string, place: number): string[] {
  const others = ids.filter((own) => own !== id);
  const at = Math.min(others.length, Math.max(0, place));
  return [...others.slice(0, at), id, ...others.slice(at)];
}
