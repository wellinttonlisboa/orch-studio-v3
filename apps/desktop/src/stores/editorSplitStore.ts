import { create } from "zustand";
import { persist } from "zustand/middleware";
import type { EditorSplitDirection, EditorSplitLayout, EditorTab } from "@/domain/ide/editorTab";
import { editorSplitKey } from "@/domain/ide/editorTab";

type EditorSplitState = {
  layouts: Record<string, EditorSplitLayout>;
  split: (cardId: string | null, direction: EditorSplitDirection, secondary: EditorTab) => void;
  moveSecondary: (cardId: string | null, secondary: EditorTab) => void;
  close: (cardId: string | null) => void;
};

/** How the person split the editor of each card. */
export const useEditorSplitStore = create<EditorSplitState>()(
  persist(
    (set, get) => ({
      layouts: {},
      split: (cardId, direction, secondary) =>
        set({
          layouts: {
            ...get().layouts,
            [editorSplitKey(cardId)]: { direction, secondary },
          },
        }),
      moveSecondary: (cardId, secondary) => {
        const key = editorSplitKey(cardId);
        const current = get().layouts[key];
        if (!current) {
          return;
        }
        set({ layouts: { ...get().layouts, [key]: { ...current, secondary } } });
      },
      close: (cardId) => {
        const layouts = { ...get().layouts };
        delete layouts[editorSplitKey(cardId)];
        set({ layouts });
      },
    }),
    { name: "code-studio-editor-split" },
  ),
);
