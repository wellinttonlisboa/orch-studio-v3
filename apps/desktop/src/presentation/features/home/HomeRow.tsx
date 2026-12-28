import type { ReactNode } from "react";

type HomeRowProps = {
  mark: ReactNode;
  title: string;
  /** What helps to tell it from the others. */
  text: ReactNode;
  children?: ReactNode;
  "data-testid"?: string;
};

/** One thing of a list of the first screen. */
export function HomeRow({ mark, title, text, children, ...props }: HomeRowProps) {
  return (
    <li
      className="flex items-center gap-3 border-t border-border-hairline px-3.5 py-2.5 first:border-t-0"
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
