import type { ReactNode } from "react";
import { Group, Panel, Separator } from "react-resizable-panels";
import { editorSplitKey } from "@/domain/ide/editorTab";
import { IdeSplitPane } from "@/presentation/features/ide/IdeSplitPane";
import { useEditorSplitStore } from "@/stores/editorSplitStore";

type IdeEditorSplitProps = {
  projectId: string | null;
  cardId: string | null;
  children: ReactNode;
};

/** Primary editor, optionally split right or down. Layout is kept per card. */
export function IdeEditorSplit({ projectId, cardId, children }: IdeEditorSplitProps) {
  const layout = useEditorSplitStore((s) => s.layouts[editorSplitKey(cardId)]);
  const split = Boolean(layout && projectId);
  const orientation = layout?.direction === "down" ? "vertical" : "horizontal";
  return (
    <Group
      orientation={orientation}
      className="min-h-0 min-w-0 flex-1"
      data-testid={split ? "ide-editor-split" : undefined}
    >
      <Panel id="editor-primary" minSize="20%">
        <div className="flex h-full min-h-0 min-w-0 flex-col">{children}</div>
      </Panel>
      {split && layout && projectId ? (
        <>
          <Separator
            className={
              layout.direction === "down" ? "h-1 bg-border-hairline" : "w-1 bg-border-hairline"
            }
          />
          <Panel id="editor-secondary" minSize="20%">
            <div
              className="flex h-full min-h-0 min-w-0 flex-col"
              data-testid="ide-editor-split-secondary"
            >
              <IdeSplitPane projectId={projectId} tab={layout.secondary} />
            </div>
          </Panel>
        </>
      ) : null}
    </Group>
  );
}
