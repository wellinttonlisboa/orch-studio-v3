import { create } from "zustand";

type ChatIdeMode = "chat" | "terminal";

type ChatIdeModeState = {
  modeByCard: Record<string, ChatIdeMode>;
  modeOf: (cardId: string) => ChatIdeMode;
  setMode: (cardId: string, mode: ChatIdeMode) => void;
};

function storedMode(cardId: string): ChatIdeMode {
  return sessionStorage.getItem(`code-studio-chat-ide-mode:${cardId}`) === "terminal"
    ? "terminal"
    : "chat";
}

/** Chat | Terminal mode of the open card panel. */
export const useChatIdeModeStore = create<ChatIdeModeState>((set, get) => ({
  modeByCard: {},
  modeOf: (cardId) => get().modeByCard[cardId] ?? storedMode(cardId),
  setMode: (cardId, mode) => {
    sessionStorage.setItem(`code-studio-chat-ide-mode:${cardId}`, mode);
    set({ modeByCard: { ...get().modeByCard, [cardId]: mode } });
  },
}));
