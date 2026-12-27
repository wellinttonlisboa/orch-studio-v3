import { ChevronDown, ChevronRight } from "lucide-react";
import { type ReactNode, useId, useState } from "react";
import { cn } from "@/presentation/lib/cn";

type PaneProps = {
  title: string;
  /** Short fact at the right of the title. */
  aside?: ReactNode;
  children: ReactNode;
  className?: string;
  "data-testid"?: string;
};

/** A section of a side bar that opens and closes. */
function Pane({ title, aside, children, className, ...props }: PaneProps) {
  const [open, setOpen] = useState(true);
  const body = useId();
  const Chevron = open ? ChevronDown : ChevronRight;
  return (
    <section
      data-slot="pane"
      className={cn("border-b border-border-hairline", className)}
      data-testid={props["data-testid"]}
    >
      <h2>
        <button
          type="button"
          className="flex h-8 w-full items-center gap-1.5 px-3 text-left"
          aria-expanded={open}
          aria-controls={body}
          onClick={() => setOpen((own) => !own)}
        >
          <Chevron className="size-3 shrink-0 text-text-muted" aria-hidden />
          <span className="flex-1 truncate text-[11.5px] font-bold tracking-wider text-text-secondary uppercase">
            {title}
          </span>
          {aside ? <span className="text-xs text-text-muted tabular-nums">{aside}</span> : null}
        </button>
      </h2>
      <div id={body} hidden={!open} className="px-3 pb-3">
        {children}
      </div>
    </section>
  );
}

export { Pane };
