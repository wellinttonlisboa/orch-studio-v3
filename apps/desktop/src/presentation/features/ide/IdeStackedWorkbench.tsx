import type { ReactNode } from "react";
import { IdeCardListPanel } from "@/presentation/features/ide/IdeCardListPanel";
import { IdeEditorSplit } from "@/presentation/features/ide/IdeEditorSplit";
import { IdeStackedPanelHeader } from "@/presentation/features/ide/IdeStackedPanelHeader";
import { useShellNavStore } from "@/stores/shellNavStore";

type IdeStackedWorkbenchProps = {
  projectId: string | null;
  cardId: string | null;
  onClosePanel: () => void;
  children: ReactNode;
};

/** Direction C: the list stays visible and the selected item slides over beside it. */
export function IdeStackedWorkbench({
  projectId,
  cardId,
  onClosePanel,
  children,
}: IdeStackedWorkbenchProps) {
  const panels = useShellNavStore((s) => s.panels);
  const stacked = panels.some((panel) => panel.kind !== "page" && panel.kind !== "cardList");
  const showList = panels.some((panel) => panel.kind === "cardList");

  if (!showList) {
    return (
      <IdeEditorSplit projectId={projectId} cardId={cardId}>
        {children}
      </IdeEditorSplit>
    );
  }

  return (
    <div className="flex h-full min-h-0 min-w-0 flex-1" data-testid="shell-stacked-workbench">
      <IdeCardListPanel />
      {stacked ? (
        <div
          className="flex min-h-0 min-w-0 flex-1 flex-col bg-surface-canvas shadow-[-8px_0_24px_rgba(0,0,0,0.06)]"
          data-testid="shell-slide-over"
        >
          <IdeStackedPanelHeader onClosePanel={onClosePanel} />
          <IdeEditorSplit projectId={projectId} cardId={cardId}>
            {children}
          </IdeEditorSplit>
        </div>
      ) : (
        <div className="flex min-h-0 min-w-0 flex-1 flex-col">{children}</div>
      )}
    </div>
  );
}
