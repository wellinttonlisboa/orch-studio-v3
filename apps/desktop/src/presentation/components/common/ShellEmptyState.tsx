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

type ShellEmptyTile = {
  id: string;
  label: string;
  icon: LucideIcon;
  onSelect: () => void;
  testId?: string;
};

type ShellEmptyStateProps = {
  title: string;
  description?: string;
  icon: LucideIcon;
  tiles?: ShellEmptyTile[];
  testId: string;
  children?: ReactNode;
};

/** Shared empty surface for shell pages that still need a titled placeholder. */
export function ShellEmptyState({
  title,
  description,
  icon: Icon,
  tiles = [],
  testId,
  children,
}: ShellEmptyStateProps) {
  return (
    <div className="flex min-h-0 flex-1 items-center justify-center p-6" data-testid={testId}>
      <Empty className="w-full max-w-xl border-0 bg-transparent shadow-none">
        <EmptyHeader>
          <EmptyMedia variant="default" className="mb-0 text-text-muted">
            <Icon className="size-5" aria-hidden />
          </EmptyMedia>
          <EmptyTitle className="text-[13px] font-semibold">{title}</EmptyTitle>
          {description ? (
            <EmptyDescription className="text-[12px]">{description}</EmptyDescription>
          ) : null}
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
                  className="flex h-[72px] flex-col items-center justify-center gap-2 rounded-lg bg-surface-docked px-3 text-[12px] font-medium text-text-primary hover:bg-surface-interactive"
                >
                  <TileIcon className="size-4 text-text-muted" aria-hidden />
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
