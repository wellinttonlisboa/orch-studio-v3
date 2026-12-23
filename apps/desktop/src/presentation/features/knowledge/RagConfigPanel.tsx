import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import type { RagConfig } from "@/domain/rag/rag";
import { Button } from "@/presentation/components/ui/button";
import { Checkbox } from "@/presentation/components/ui/checkbox";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";

type Props = {
  config: RagConfig;
  disabled: boolean;
  saving: boolean;
  onSave: (config: RagConfig) => void;
};

export function RagConfigPanel({ config, disabled, saving, onSave }: Props) {
  const { t } = useTranslation();
  const [draft, setDraft] = useState(config);

  useEffect(() => {
    setDraft(config);
  }, [config]);

  return (
    <div className="space-y-4 rounded-lg border border-border-hairline bg-surface-1 p-4">
      <div className="flex items-center gap-2">
        <Checkbox
          id="rag-enabled"
          checked={draft.enabled}
          disabled={disabled}
          onCheckedChange={(checked) =>
            setDraft((prev) => ({ ...prev, enabled: checked === true }))
          }
        />
        <Label htmlFor="rag-enabled">{t("rag.config.enabled")}</Label>
      </div>
      <div className="grid gap-3 sm:grid-cols-2">
        <div className="space-y-2">
          <Label htmlFor="rag-chunk-size">{t("rag.config.chunkSize")}</Label>
          <Input
            id="rag-chunk-size"
            type="number"
            min={128}
            disabled={disabled}
            value={draft.chunkSize}
            onChange={(e) =>
              setDraft((prev) => ({ ...prev, chunkSize: Number(e.target.value) || prev.chunkSize }))
            }
          />
        </div>
        <div className="space-y-2">
          <Label htmlFor="rag-chunk-overlap">{t("rag.config.chunkOverlap")}</Label>
          <Input
            id="rag-chunk-overlap"
            type="number"
            min={0}
            disabled={disabled}
            value={draft.chunkOverlap}
            onChange={(e) =>
              setDraft((prev) => ({
                ...prev,
                chunkOverlap: Number(e.target.value) || prev.chunkOverlap,
              }))
            }
          />
        </div>
      </div>
      <div className="space-y-2">
        <Label htmlFor="rag-include">{t("rag.config.includeGlobs")}</Label>
        <Input
          id="rag-include"
          disabled={disabled}
          value={draft.includeGlobs.join(", ")}
          placeholder={t("rag.config.globsPlaceholder")}
          onChange={(e) =>
            setDraft((prev) => ({
              ...prev,
              includeGlobs: e.target.value
                .split(",")
                .map((s) => s.trim())
                .filter(Boolean),
            }))
          }
        />
      </div>
      <div className="space-y-2">
        <Label htmlFor="rag-exclude">{t("rag.config.excludeGlobs")}</Label>
        <Input
          id="rag-exclude"
          disabled={disabled}
          value={draft.excludeGlobs.join(", ")}
          placeholder={t("rag.config.globsPlaceholder")}
          onChange={(e) =>
            setDraft((prev) => ({
              ...prev,
              excludeGlobs: e.target.value
                .split(",")
                .map((s) => s.trim())
                .filter(Boolean),
            }))
          }
        />
      </div>
      <Button
        size="sm"
        disabled={disabled || saving}
        animatedIcon="check"
        onClick={() => onSave(draft)}
      >
        {t("rag.config.save")}
      </Button>
    </div>
  );
}
