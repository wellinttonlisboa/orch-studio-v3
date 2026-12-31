import { create } from "zustand";
import {
  DEFAULT_WORKSPACE_FILTER,
  type WorkspaceCardFilter,
} from "@/domain/ide/workspaceCardFilter";
import type { RequestWorkType } from "@/domain/requestQueue/queuedRequest";

export type IdeRightTab = "card" | "git" | "files" | "checks";

type IdeState = {
  selectedCardId: string | null;
  selectedProjectId: string | null;
  collapsedProjectIds: string[];
  filter: WorkspaceCardFilter;
  rightTab: IdeRightTab;
  rightOpen: boolean;
  revealPath: string | null;
  composerOpen: boolean;
  composerType: RequestWorkType;
  setSelectedCard: (projectId: string | null, cardId: string | null) => void;
  toggleProject: (projectId: string) => void;
  setFilter: (filter: WorkspaceCardFilter) => void;
  setRightTab: (tab: IdeRightTab) => void;
  setRightOpen: (open: boolean) => void;
  revealInTree: (path: string) => void;
  openComposer: (workType: RequestWorkType) => void;
  closeComposer: () => void;
};

export const useIdeStore = create<IdeState>((set, get) => ({
  selectedCardId: null,
  selectedProjectId: null,
  collapsedProjectIds: [],
  filter: DEFAULT_WORKSPACE_FILTER,
  rightTab: "card",
  rightOpen: true,
  revealPath: null,
  composerOpen: false,
  composerType: "chat",
  setSelectedCard: (selectedProjectId, selectedCardId) =>
    set({ selectedProjectId, selectedCardId }),
  toggleProject: (projectId) => {
    const collapsed = get().collapsedProjectIds;
    set({
      collapsedProjectIds: collapsed.includes(projectId)
        ? collapsed.filter((id) => id !== projectId)
        : [...collapsed, projectId],
    });
  },
  setFilter: (filter) => set({ filter }),
  setRightTab: (rightTab) => set({ rightTab, rightOpen: true }),
  setRightOpen: (rightOpen) => set({ rightOpen }),
  revealInTree: (revealPath) => set({ revealPath, rightTab: "files", rightOpen: true }),
  openComposer: (composerType) => set({ composerOpen: true, composerType }),
  closeComposer: () => set({ composerOpen: false }),
}));
