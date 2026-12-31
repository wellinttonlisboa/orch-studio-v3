import { useRouterState } from "@tanstack/react-router";
import { Columns2 } from "lucide-react";
import { useTranslation } from "react-i18next";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/presentation/components/ui/dropdown-menu";
import { useEditorSplitStore } from "@/stores/editorSplitStore";
import { useIdeStore } from "@/stores/ideStore";

/** Split and move-pane controls for the open card. */
export function IdeSplitMenu() {
  const { t } = useTranslation();
  const cardId = useIdeStore((s) => s.selectedCardId);
  const split = useEditorSplitStore((s) => s.split);
  const moveSecondary = useEditorSplitStore((s) => s.moveSecondary);
  const closeSplit = useEditorSplitStore((s) => s.close);
  const path = useRouterState({
    select: (state) => {
      const search = state.location.search as { path?: string };
      return typeof search.path === "string" ? search.path : null;
    },
  });

  const move = (kind: "agent" | "diff" | "terminal" | "board") => {
    moveSecondary(cardId, { kind, cardId, path });
  };

  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <button
          type="button"
          className="grid size-7 place-items-center rounded-md text-text-muted hover:bg-frame-hover"
          aria-label={t("ide.layout.split")}
          data-testid="ide-split"
        >
          <Columns2 className="size-3.5" aria-hidden />
        </button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        <DropdownMenuItem
          data-testid="ide-split-right"
          onClick={() => split(cardId, "right", { kind: "diff", cardId, path: null })}
        >
          {t("ide.layout.splitRight")}
        </DropdownMenuItem>
        <DropdownMenuItem
          data-testid="ide-split-down"
          onClick={() => split(cardId, "down", { kind: "diff", cardId, path: null })}
        >
          {t("ide.layout.splitDown")}
        </DropdownMenuItem>
        <DropdownMenuItem data-testid="ide-split-close" onClick={() => closeSplit(cardId)}>
          {t("ide.layout.unsplit")}
        </DropdownMenuItem>
        <DropdownMenuItem data-testid="ide-move-diff" onClick={() => move("diff")}>
          {t("ide.layout.moveDiff")}
        </DropdownMenuItem>
        <DropdownMenuItem data-testid="ide-move-agent" onClick={() => move("agent")}>
          {t("ide.layout.moveAgent")}
        </DropdownMenuItem>
        <DropdownMenuItem data-testid="ide-move-terminal" onClick={() => move("terminal")}>
          {t("ide.layout.moveTerminal")}
        </DropdownMenuItem>
        <DropdownMenuItem data-testid="ide-move-board" onClick={() => move("board")}>
          {t("ide.layout.moveBoard")}
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
