import { Check, CircleCheck, Clock } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { ChildCardStatus } from "@/domain/initiative/childCard";
import type { InitiativeStatus } from "@/domain/initiative/initiativeStatus";
import { cn } from "@/presentation/lib/cn";

type InitiativeStatusPillProps = {
  status: InitiativeStatus;
};

type ChildStatusPillProps = {
  status: ChildCardStatus;
};

function Dot({ className }: { className: string }) {
  return <span className={cn("size-1.5 shrink-0 rounded-full", className)} aria-hidden />;
}

/** Initiative status with the icon the mockup puts on the badge. */
export function InitiativeStatusPill({ status }: InitiativeStatusPillProps) {
  const { t } = useTranslation();
  const awaiting = status === "awaiting_contract_approval";
  const running = status === "running" || status === "planning";
  return (
    <span
      data-testid="initiative-status"
      className={cn(
        "inline-flex items-center gap-1 rounded-md px-2 py-0.5 text-[11px] font-medium",
        awaiting
          ? "bg-[#fef3c7] text-status-amber"
          : running
            ? "bg-[#dbeafe] text-status-blue"
            : "bg-surface-canvas text-text-muted",
      )}
    >
      {awaiting ? <Clock className="size-3" aria-hidden /> : null}
      {running ? <Dot className="bg-status-blue" /> : null}
      {status === "done" ? <CircleCheck className="size-3" aria-hidden /> : null}
      {t(`initiative.status.${status}`)}
    </span>
  );
}

/** Child-card status with the icon the mockup puts on the badge. */
export function ChildStatusPill({ status }: ChildStatusPillProps) {
  const { t } = useTranslation();
  const tone =
    status === "done"
      ? "bg-[#dcfce7] text-status-emerald"
      : status === "implementing" || status === "testing"
        ? "bg-[#dbeafe] text-status-blue"
        : "bg-[#fef3c7] text-status-amber";
  return (
    <span
      className={cn(
        "inline-flex items-center gap-1 rounded-md px-1.5 py-0.5 text-[11px] font-medium",
        tone,
      )}
    >
      {status === "done" ? <CircleCheck className="size-3" aria-hidden /> : null}
      {status === "implementing" || status === "testing" ? (
        <Dot className="bg-status-blue" />
      ) : null}
      {status === "waiting" || status === "stopped" ? (
        <Clock className="size-3" aria-hidden />
      ) : null}
      {t(`initiative.child.${status}`)}
    </span>
  );
}

/** Approved contract badge. */
export function ApprovedPill() {
  const { t } = useTranslation();
  return (
    <span className="inline-flex items-center gap-1 rounded-md bg-[#dcfce7] px-1.5 py-0.5 text-[11px] font-medium text-status-emerald">
      <Check className="size-3" aria-hidden />
      {t("initiative.approved")}
    </span>
  );
}
