import {
  ChevronLeft,
  CircleAlert,
  CircleCheck,
  GitBranch,
  Hourglass,
  LoaderCircle,
} from "lucide-react";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import type { CompozyBoardColumn as BoardColumn } from "@/domain/board/compozyBoardColumn";
import { compozyBoardColumnTestId as boardColumnTestId } from "@/domain/board/compozyBoardColumn";
import { cn } from "@/presentation/lib/cn";

const ICONS: Record<BoardColumn, typeof CircleAlert> = {
  needs_you: CircleAlert,
  working: LoaderCircle,
  waiting: Hourglass,
  in_review: GitBranch,
  done: CircleCheck,
};

const ICON_CLASS: Record<BoardColumn, string> = {
  needs_you: "text-status-amber",
  working: "text-status-emerald",
  waiting: "text-text-muted",
  in_review: "text-accent-brand",
  done: "text-status-emerald",
};

type IdeBoardColumnProps = {
  column: BoardColumn;
  count: number;
  collapsed: boolean;
  onToggle: () => void;
  onDropCard?: (cardId: string) => void;
  children: ReactNode;
};

/** Flat sunken Compozy column with glyph, count, and collapse. */
export function IdeBoardColumn({
  column,
  count,
  collapsed,
  onToggle,
  onDropCard,
  children,
}: IdeBoardColumnProps) {
  const { t } = useTranslation();
  const Icon = ICONS[column];
  return (
    <section
      data-testid={boardColumnTestId(column)}
      aria-label={t(`board.column.${column}`)}
      onDragOver={(event) => {
        if (onDropCard) {
          event.preventDefault();
        }
      }}
      onDrop={(event) => {
        const cardId = event.dataTransfer.getData("text/card-id");
        if (cardId && onDropCard) {
          onDropCard(cardId);
        }
      }}
      className={cn(
        "flex min-h-0 flex-col rounded-lg bg-surface-canvas",
        collapsed ? "w-10 shrink-0" : "min-w-0 w-full flex-1",
      )}
    >
      <header className="flex items-center justify-between gap-2 px-3 pt-3 pb-2">
        <div className="flex min-w-0 items-center gap-2">
          <Icon className={cn("size-3.5 shrink-0", ICON_CLASS[column])} aria-hidden />
          {collapsed ? null : (
            <>
              <h3 className="truncate text-[12.5px] font-medium text-text-primary">
                {t(`board.column.${column}`)}
              </h3>
              <span className="text-[12px] text-text-muted">{count}</span>
            </>
          )}
        </div>
        <button
          type="button"
          className="grid size-[22px] place-items-center rounded text-text-muted"
          aria-label={t(collapsed ? "board.column.expand" : "board.column.collapse")}
          data-testid={`board-column-collapse-${column}`}
          onClick={onToggle}
        >
          <ChevronLeft className={cn("size-3.5", collapsed && "rotate-180")} aria-hidden />
        </button>
      </header>
      {collapsed ? null : (
        <div className="flex min-h-0 flex-1 flex-col gap-2 overflow-auto px-2 pb-3">{children}</div>
      )}
    </section>
  );
}
