import type { LucideIcon } from "lucide-react";
import type { ReactNode } from "react";
import {
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from "@/presentation/components/ui/empty";
import { cn } from "@/presentation/lib/cn";

type IdeEmptyTile = {
  id: string;
  label: string;
  icon: LucideIcon;
  onSelect: () => void;
  testId?: string;
};

type IdeEmptyStateProps = {
  title: string;
  description: string;
  icon: LucideIcon;
  tiles?: IdeEmptyTile[];
  testId: string;
  children?: ReactNode;
};

/** Centered empty surface with a solid border and equal action tiles. */
export function IdeEmptyState({
  title,
  description,
  icon: Icon,
  tiles = [],
  testId,
  children,
}: IdeEmptyStateProps) {
  return (
    <div className="flex min-h-0 flex-1 items-center justify-center p-6" data-testid={testId}>
      <Empty className="w-full max-w-xl border border-solid border-border-hairline bg-surface-elevated">
        <EmptyHeader>
          <EmptyMedia
            variant="default"
            className="mb-0 grid size-14 place-items-center rounded-2xl border border-border-hairline bg-surface-canvas"
          >
            <Icon className="size-7 text-accent-brand" aria-hidden />
          </EmptyMedia>
          <EmptyTitle className="text-base font-semibold">{title}</EmptyTitle>
          <EmptyDescription>{description}</EmptyDescription>
        </EmptyHeader>
        {tiles.length > 0 ? (
          <EmptyContent
            className={cn(
              "grid w-full max-w-none gap-3",
              tiles.length === 1 ? "grid-cols-1" : "grid-cols-2",
              tiles.length >= 3 && "grid-cols-3",
            )}
          >
            {tiles.map((tile) => {
              const TileIcon = tile.icon;
              return (
                <button
                  key={tile.id}
                  type="button"
                  data-testid={tile.testId}
                  onClick={tile.onSelect}
                  className="flex h-[88px] flex-col items-center justify-center gap-2 rounded-lg border border-border-hairline bg-surface-canvas px-3 text-[12px] font-medium text-text-primary hover:bg-surface-interactive"
                >
                  <TileIcon className="size-5 text-accent-brand" aria-hidden />
                  {tile.label}
                </button>
              );
            })}
          </EmptyContent>
        ) : null}
        {children}
      </Empty>
    </div>
  );
}
