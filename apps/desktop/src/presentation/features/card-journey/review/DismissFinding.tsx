import { useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";
import { Popover, PopoverContent, PopoverTrigger } from "@/presentation/components/ui/popover";

type DismissFindingProps = { busy: boolean; onDismiss: (reason: string) => void };

/** Leaves a finding out, always with the reason, which the next review reads. */
export function DismissFinding({ busy, onDismiss }: DismissFindingProps) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  const [reason, setReason] = useState("");
  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger asChild>
        <Button size="sm" variant="ghost" disabled={busy}>
          {t("cardReview.dismiss.action")}
        </Button>
      </PopoverTrigger>
      <PopoverContent align="end" className="w-80">
        <form
          className="space-y-3"
          onSubmit={(event) => {
            event.preventDefault();
            onDismiss(reason.trim());
            setOpen(false);
          }}
        >
          <Input
            value={reason}
            onChange={(event) => setReason(event.target.value)}
            aria-label={t("cardReview.dismiss.reason")}
            placeholder={t("cardReview.dismiss.reason")}
          />
          <Button type="submit" size="sm" disabled={reason.trim() === ""}>
            {t("cardReview.dismiss.action")}
          </Button>
        </form>
      </PopoverContent>
    </Popover>
  );
}
