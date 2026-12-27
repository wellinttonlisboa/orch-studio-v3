import { create } from "zustand";
import type { NewAttachment } from "@/domain/agentSession/attachment";

interface MessageInboxState {
  /** Whether a message is being written on the screen. */
  open: boolean;
  /** What other parts of the screen want in it. */
  waiting: NewAttachment[];
  setOpen: (open: boolean) => void;
  put: (attachment: NewAttachment) => void;
  empty: () => void;
}

/** Brings pieces of the files and of the terminals to the message that is being written. */
export const useMessageInboxStore = create<MessageInboxState>()((set) => ({
  open: false,
  waiting: [],
  setOpen: (open) => set({ open, waiting: [] }),
  put: (attachment) => set(({ waiting }) => ({ waiting: [...waiting, attachment] })),
  empty: () => set({ waiting: [] }),
}));
