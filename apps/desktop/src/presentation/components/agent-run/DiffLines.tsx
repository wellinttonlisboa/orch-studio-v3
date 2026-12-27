import type { DiffLine } from "@/domain/agentRun/agentRun";
import { cn } from "@/presentation/lib/cn";

const SIGN = { context: " ", added: "+", removed: "−" } as const;

/** Lines of one change, with their numbers when they are known. */
export function DiffLines({ lines, className }: { lines: DiffLine[]; className?: string }) {
  return (
    <div
      className={cn(
        "overflow-x-auto rounded-md border border-border-hairline bg-surface-docked py-1.5 font-mono text-xs leading-[19px]",
        className,
      )}
    >
      <div className="w-fit min-w-full">
        {lines.map((line, place) => (
          <div
            // biome-ignore lint/suspicious/noArrayIndexKey: lines repeat and never move
            key={place}
            className={cn(
              "flex pr-3",
              line.kind === "added" && "bg-status-emerald/12",
              line.kind === "removed" && "bg-status-rose/12",
            )}
          >
            <span className="w-11 shrink-0 pr-2.5 text-right text-text-muted select-none">
              {line.number}
            </span>
            <span
              className={cn(
                "w-3.5 shrink-0 select-none",
                line.kind === "added" && "text-status-emerald",
                line.kind === "removed" && "text-status-rose",
              )}
            >
              {SIGN[line.kind]}
            </span>
            <span
              className={cn("whitespace-pre", line.kind === "context" && "text-text-secondary")}
            >
              {line.text}
            </span>
          </div>
        ))}
      </div>
    </div>
  );
}
