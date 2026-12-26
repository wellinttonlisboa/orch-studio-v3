import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useAttentionSettings } from "@/application/useCases/settings/useAttentionSettings";
import { useUpdateAttentionSettings } from "@/application/useCases/settings/useUpdateAttentionSettings";
import type { AttentionSettings } from "@/domain/settings/attentionSettings";
import { Button } from "@/presentation/components/ui/button";
import { Checkbox } from "@/presentation/components/ui/checkbox";
import { Label } from "@/presentation/components/ui/label";

export function SettingsAttentionSection() {
  const { t } = useTranslation();
  const query = useAttentionSettings();
  const save = useUpdateAttentionSettings();
  const [draft, setDraft] = useState<AttentionSettings | null>(null);

  useEffect(() => {
    if (query.data) {
      setDraft(query.data);
    }
  }, [query.data]);

  if (!draft) {
    return (
      <p className="text-sm text-text-secondary" data-testid="settings-attention">
        {t("settings.loading")}
      </p>
    );
  }

  return (
    <div
      className="space-y-4 rounded-lg border border-border-hairline bg-surface-2 p-4"
      data-testid="settings-attention"
    >
      <div className="space-y-1">
        <h2 className="text-sm font-medium text-text-primary">
          {t("settings.attentionPreferences.title")}
        </h2>
        <p className="text-sm text-text-secondary">{t("settings.attentionPreferences.subtitle")}</p>
      </div>
      <div className="space-y-3">
        {(
          [
            ["notifyOnNeedsYou", "settings.attentionPreferences.notifyNeedsYou"],
            ["notifyOnGateFailure", "settings.attentionPreferences.notifyGateFailure"],
            ["notifyOnAutomationFailure", "settings.attentionPreferences.notifyAutomationFailure"],
          ] as const
        ).map(([field, labelKey]) => (
          <div key={field} className="flex items-center gap-2 text-sm">
            <Checkbox
              id={`attention-${field}`}
              checked={draft[field]}
              onCheckedChange={(checked) => setDraft({ ...draft, [field]: checked === true })}
              data-testid={`settings-attention-${field}`}
            />
            <Label htmlFor={`attention-${field}`}>{t(labelKey)}</Label>
          </div>
        ))}
      </div>
      <Button
        size="sm"
        disabled={save.isPending}
        data-testid="settings-attention-save"
        onClick={() => save.mutate(draft)}
      >
        {t("settings.attentionPreferences.save")}
      </Button>
    </div>
  );
}
