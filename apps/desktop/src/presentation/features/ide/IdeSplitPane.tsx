import type { EditorTab } from "@/domain/ide/editorTab";
import { BoardKanban } from "@/presentation/components/BoardKanban";
import { CardGitWorkspace } from "@/presentation/features/card-git/CardGitWorkspace";
import { ChatIdeFeature } from "@/presentation/features/chat-ide/ChatIdeFeature";
import { ChatIdeTerminalPane } from "@/presentation/features/chat-ide/ChatIdeTerminalPane";
import { IdeFileViewer } from "@/presentation/features/ide/IdeFileViewer";

type IdeSplitPaneProps = {
  projectId: string;
  tab: EditorTab;
};

/** The secondary editor pane: any tab can live here. */
export function IdeSplitPane({ projectId, tab }: IdeSplitPaneProps) {
  if (tab.kind === "board") {
    return <BoardKanban />;
  }
  if (tab.kind === "file" && tab.path) {
    return <IdeFileViewer projectId={projectId} path={tab.path} />;
  }
  if (!tab.cardId) {
    return <BoardKanban />;
  }
  if (tab.kind === "diff") {
    return (
      <CardGitWorkspace
        projectId={projectId}
        cardId={tab.cardId}
        file={tab.path}
        syncInspector={false}
      />
    );
  }
  if (tab.kind === "terminal") {
    return (
      <ChatIdeTerminalPane projectId={projectId} cardId={tab.cardId} onChat={() => undefined} />
    );
  }
  return <ChatIdeFeature projectId={projectId} cardId={tab.cardId} />;
}
