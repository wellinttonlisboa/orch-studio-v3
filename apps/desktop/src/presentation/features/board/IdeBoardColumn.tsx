import { ChevronLeft } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import type { CompozyBoardColumn as BoardColumn } from "@/domain/board/compozyBoardColumn";
import { compozyBoardColumnTestId as boardColumnTestId } from "@/domain/board/compozyBoardColumn";
import { StatusDot, type StatusDotTone } from "@/presentation/components/common/StatusDot";
import { cn } from "@/presentation/lib/cn";

const TONE: Record<BoardColumn, StatusDotTone> = {
  needs_you: "amber",
  working: "green",
  waiting: "muted",
  in_review: "accent",
  done: "green",
};

type IdeBoardColumnProps = {
  column: BoardColumn;
  count: number;
  collapsed: boolean;
  onToggle: () => void;
  onDropCard?: (cardId: string) => void;
  children: ReactNode;
};

/** Flat board column with a status dot, count, and collapse. */
export function IdeBoardColumn({
  column,
  count,
  collapsed,
  onToggle,
  onDropCard,
  children,
}: IdeBoardColumnProps) {
  const { t } = useTranslation();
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
      className={cn("flex min-h-0 flex-col", collapsed ? "w-10 shrink-0" : "min-w-0 w-full flex-1")}
    >
      <header className="flex items-center justify-between gap-2 px-2 pt-2 pb-2">
        <div className="flex min-w-0 items-center gap-2">
          <StatusDot tone={TONE[column]} />
          {collapsed ? null : (
            <>
              <h3 className="text-[12.5px] font-medium whitespace-nowrap text-text-primary">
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
        <div className="flex min-h-0 flex-1 flex-col gap-2 overflow-auto px-1 pb-3">{children}</div>
      )}
    </section>
  );
}
