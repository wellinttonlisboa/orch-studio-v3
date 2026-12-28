import { useTranslation } from "react-i18next";
import {
  useChangeSubjectReading,
  useSubjectReading,
} from "@/application/useCases/knowledge/useSubjectReading";
import { Button } from "@/presentation/components/ui/button";
import { SettingRow } from "@/presentation/features/settings/SettingRow";
import type { SettingsLevel } from "@/presentation/features/settings/settingsLevel";
import { useFormats } from "@/presentation/hooks/useFormats";

/** The model of this computer, while it takes space. */
export function LocalModelSetting({ level }: { level: SettingsLevel }) {
  const { t } = useTranslation();
  const formats = useFormats();
  const model = useSubjectReading(null).data?.model;
  const change = useChangeSubjectReading();
  if (level.projectId !== null || !model || model.state === "missing") {
    return null;
  }
  return (
    <SettingRow
      level={level}
      setting="memory.model"
      title={t("settings.memory.model")}
      text={
        model.state === "ready"
          ? t("settings.memory.modelText", { size: formats.size(model.bytes) })
          : model.state === "failed" && model.failure
            ? t([`errors.${model.failure}`, "errors.unexpected"], { subject: "" })
            : t("knowledge.subjects.coming", {
                done: formats.size(model.doneBytes),
                size: formats.size(model.bytes),
              })
      }
    >
      {model.state === "failed" ? (
        <Button
          size="sm"
          variant="outline"
          disabled={change.isPending}
          onClick={() => change.mutate("fetchModel")}
        >
          {t("knowledge.subjects.retry")}
        </Button>
      ) : null}
      <Button
        size="sm"
        variant="ghost"
        disabled={change.isPending}
        onClick={() => change.mutate("removeModel")}
      >
        {t(model.state === "coming" ? "settings.memory.modelStop" : "action.delete")}
      </Button>
    </SettingRow>
  );
}
