import type { ReactNode } from "react";
import { cn } from "@/presentation/lib/cn";

type HomeRowProps = {
  mark: ReactNode;
  title: string;
  /** What helps to tell it from the others. */
  text: ReactNode;
  children?: ReactNode;
  className?: string;
  "data-testid"?: string;
};

/** One thing of a list of the first screen. */
export function HomeRow({ mark, title, text, children, className, ...props }: HomeRowProps) {
  return (
    <li
      className={cn(
        "flex items-center gap-3 border-t border-border-hairline px-3.5 py-2.5 first:border-t-0",
        className,
      )}
      {...props}
    >
      {mark}
      <div className="min-w-0 flex-1">
        <p className="truncate text-[13px] font-semibold">{title}</p>
        <p className="truncate text-xs text-text-muted">{text}</p>
      </div>
      {children}
    </li>
  );
}
