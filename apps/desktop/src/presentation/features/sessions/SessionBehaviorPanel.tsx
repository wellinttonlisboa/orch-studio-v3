import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import {
  useSessionBehavior,
  useUpdateSessionBehavior,
} from "@/application/useCases/sessionDurable/useSessionBehavior";
import type { SessionBehavior, SessionInputMode } from "@/domain/sessionDurable/sessionDurable";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/presentation/components/ui/select";

type SessionBehaviorPanelProps = {
  sessionId: string;
};

export function SessionBehaviorPanel({ sessionId }: SessionBehaviorPanelProps) {
  const { t } = useTranslation();
  const behaviorQuery = useSessionBehavior(sessionId);
  const updateBehavior = useUpdateSessionBehavior(sessionId);
  const [draft, setDraft] = useState<SessionBehavior | null>(null);

  useEffect(() => {
    if (behaviorQuery.data) {
      setDraft(behaviorQuery.data);
    }
  }, [behaviorQuery.data]);

  if (!draft) {
    return null;
  }

  return (
    <form
      className="flex flex-wrap items-end gap-3 border-b border-border-hairline px-4 py-3 text-xs"
      data-testid="session-behavior-panel"
      onSubmit={(event) => {
        event.preventDefault();
        void updateBehavior.mutateAsync(draft);
      }}
    >
      <div className="space-y-1">
        <Label htmlFor="session-quiet-after">{t("settings.delivery.quietAfter")}</Label>
        <Input
          id="session-quiet-after"
          type="number"
          min={1}
          className="h-8 w-28 tabular-nums"
          value={draft.quietAfterSecs}
          onChange={(event) =>
            setDraft((prev) =>
              prev ? { ...prev, quietAfterSecs: Number(event.target.value) || 0 } : prev,
            )
          }
        />
      </div>
      <div className="space-y-1">
        <Label htmlFor="session-input-mode">{t("settings.delivery.inputMode")}</Label>
        <Select
          value={draft.inputMode}
          onValueChange={(value) =>
            setDraft((prev) => (prev ? { ...prev, inputMode: value as SessionInputMode } : prev))
          }
        >
          <SelectTrigger id="session-input-mode" className="h-8 w-36">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="steer">{t("settings.delivery.inputMode.steer")}</SelectItem>
            <SelectItem value="queue">{t("settings.delivery.inputMode.queue")}</SelectItem>
          </SelectContent>
        </Select>
      </div>
      <Button type="submit" size="sm" disabled={updateBehavior.isPending}>
        {t("settings.delivery.saveBehavior")}
      </Button>
      <p className="text-text-muted">{t("settings.delivery.perSessionHint")}</p>
    </form>
  );
}
