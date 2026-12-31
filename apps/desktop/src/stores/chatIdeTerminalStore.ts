import { create } from "zustand";
import { persist } from "zustand/middleware";

type ChatIdeTerminalState = {
  ids: Record<string, true>;
  claim: (id: string) => void;
  release: (id: string) => void;
};

/** Terminals that belong to Chat | Terminal, not to the bottom panel. */
export const useChatIdeTerminalStore = create<ChatIdeTerminalState>()(
  persist(
    (set, get) => ({
      ids: {},
      claim: (id) => set({ ids: { ...get().ids, [id]: true } }),
      release: (id) => {
        const ids = { ...get().ids };
        delete ids[id];
        set({ ids });
      },
    }),
    { name: "code-studio-chat-ide-terminals" },
  ),
);
