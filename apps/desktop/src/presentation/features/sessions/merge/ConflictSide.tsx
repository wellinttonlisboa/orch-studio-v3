import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import { cn } from "@/presentation/lib/cn";

type ConflictSideProps = {
  side: "project" | "conversation";
  /** Who made the change, or how big the file is. */
  detail: string;
  /** None when there is nothing to take, as while the agent looks at it. */
  onUse?: () => void;
  children?: ReactNode;
};

/** What one of the sides has, and the way to take it. */
export function ConflictSide({ side, detail, onUse, children }: ConflictSideProps) {
  const { t } = useTranslation();
  const isProject = side === "project";
  const name = t(isProject ? "sessions.merge.inProject" : "sessions.merge.inConversation");
  return (
    <section
      aria-label={name}
      className="min-w-0 flex-1 basis-72 overflow-hidden rounded-xl border border-border-hairline bg-surface-canvas"
    >
      <div
        className={cn(
          "flex items-center gap-2.5 px-3 py-2",
          isProject ? "bg-status-blue/8" : "bg-accent-brand/8",
        )}
      >
        <span
          className={cn(
            "size-2 shrink-0 rounded-full",
            isProject ? "bg-status-blue" : "bg-accent-brand-bright",
          )}
          aria-hidden
        />
        <div className="min-w-0 flex-1">
          <h4 className="text-[13px] font-semibold">{name}</h4>
          <p className="truncate text-xs text-text-secondary">{detail}</p>
        </div>
        {onUse ? (
          <Button size="sm" variant="outline" onClick={onUse}>
            {t("sessions.merge.useThis")}
          </Button>
        ) : null}
      </div>
      {children}
    </section>
  );
}
