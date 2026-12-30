import { ChevronDown, Workflow } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { RequestWorkType } from "@/domain/requestQueue/queuedRequest";
import { Popover, PopoverContent, PopoverTrigger } from "@/presentation/components/ui/popover";
import { cn } from "@/presentation/lib/cn";

const TYPES: RequestWorkType[] = ["card", "chat", "quick_task", "initiative"];

type RequestWorkTypePickerProps = {
  value: RequestWorkType;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onPick: (value: RequestWorkType) => void;
};

/** Work type chip: Card, Chat, or Quick task. */
export function RequestWorkTypePicker({
  value,
  open,
  onOpenChange,
  onPick,
}: RequestWorkTypePickerProps) {
  const { t } = useTranslation();
  return (
    <Popover open={open} onOpenChange={onOpenChange}>
      <PopoverTrigger asChild>
        <button
          type="button"
          className="inline-flex h-8 items-center gap-1.5 rounded-lg border border-border-hairline bg-surface-elevated px-2 text-xs font-medium"
          aria-label={t("missionControl.request.workType")}
        >
          {value === "initiative" ? (
            <Workflow className="size-3.5 text-accent-brand-bright" aria-hidden />
          ) : null}
          {t(`missionControl.request.type.${value}`)}
          <ChevronDown className="size-3 text-text-muted" aria-hidden />
        </button>
      </PopoverTrigger>
      <PopoverContent align="start" side="top" className="w-56 p-1">
        {TYPES.map((own) => (
          <button
            key={own}
            type="button"
            className={cn(
              "flex w-full flex-col rounded-lg px-2.5 py-2 text-left",
              own === value ? "bg-accent-muted" : "hover:bg-surface-interactive",
            )}
            onClick={() => {
              onPick(own);
              onOpenChange(false);
            }}
          >
            <span className="text-xs font-semibold">{t(`missionControl.request.type.${own}`)}</span>
            <span className="text-[11px] text-text-muted">
              {t(`missionControl.request.typeHint.${own}`)}
            </span>
          </button>
        ))}
      </PopoverContent>
    </Popover>
  );
}
