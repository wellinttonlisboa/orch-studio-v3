import type { IssueState } from "@/domain/issue/issue";
import { cn } from "@/presentation/lib/cn";

/** Where an issue stands. The name is of the tracker; the color only tells whether it is over. */
export function IssueStateMark({ state }: { state: IssueState }) {
  return (
    <span className="inline-flex min-w-0 items-center gap-1.5 text-[13px] text-text-secondary">
      <span
        aria-hidden
        className={cn(
          "size-[7px] shrink-0 rounded-full",
          state.closed ? "bg-status-emerald" : "bg-status-blue",
        )}
      />
      <span className="truncate">{state.name}</span>
    </span>
  );
}
