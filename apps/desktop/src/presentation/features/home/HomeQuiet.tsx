import type { LucideIcon } from "lucide-react";
import type { ReactNode } from "react";
import { HomeFrame } from "@/presentation/features/home/HomeZone";
import { cn } from "@/presentation/lib/cn";

type HomeQuietProps = {
  icon: LucideIcon;
  /** Good news, or only nothing yet. */
  good?: boolean;
  title: string;
  text: string;
  action?: ReactNode;
};

/** Says that a zone has nothing, and what will come there. */
export function HomeQuiet({ icon: Icon, good, title, text, action }: HomeQuietProps) {
  return (
    <HomeFrame className="flex items-center gap-3 px-3.5 py-3.5">
      <Icon
        className={cn("size-5 shrink-0", good ? "text-status-emerald" : "text-accent-brand-bright")}
        aria-hidden
      />
      <div className="min-w-0 flex-1">
        <p className="text-[13px] font-semibold">{title}</p>
        <p className="text-xs text-text-muted">{text}</p>
      </div>
      {action}
    </HomeFrame>
  );
}
