import { type FormEvent, useState } from "react";
import { useTranslation } from "react-i18next";
import { useDeleteLabelGroup } from "@/application/useCases/board/useDeleteLabelGroup";
import { useLabelGroups } from "@/application/useCases/board/useLabelGroups";
import { useUpsertLabelGroup } from "@/application/useCases/board/useUpsertLabelGroup";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";
import { LabelGroupList } from "@/presentation/features/settings/LabelGroupList";
import { SettingGroup } from "@/presentation/features/settings/SettingGroup";
import type { SettingsLevel } from "@/presentation/features/settings/settingsLevel";

const FIRST_COLOR = "#6b7280";

/** Groups and colors that filter the cards. The general ones are in every project. */
export function LabelsSettings({ level }: { level: SettingsLevel }) {
  const { t } = useTranslation();
  const { projectId, prepared } = level;
  const groups = useLabelGroups(projectId).data ?? [];
  const save = useUpsertLabelGroup(projectId);
  const remove = useDeleteLabelGroup(projectId);
  const [name, setName] = useState("");
  const [swatch, setSwatch] = useState(FIRST_COLOR);
  const own = groups.filter((group) => group.projectId === projectId);
  const general = projectId === null ? [] : groups.filter((group) => group.projectId === null);

  const add = (event: FormEvent) => {
    event.preventDefault();
    const text = name.trim();
    if (!text) {
      return;
    }
    save.mutate(
      {
        id: crypto.randomUUID(),
        name: text,
        projectId,
        ordinal: own.length,
        labels: [{ id: crypto.randomUUID(), name: text, swatch }],
      },
      { onSuccess: () => setName("") },
    );
  };

  return (
    <div className="space-y-6" data-testid="settings-delivery-labels">
      <SettingGroup
        title={t(projectId === null ? "settings.sections.labels" : "settings.labels.ofProject")}
        place={projectId === null ? "computer" : "team"}
      >
        <LabelGroupList groups={own} onDelete={remove.mutate} disabled={!prepared} />
        <form className="flex flex-wrap items-center gap-2 px-4 py-2.5" onSubmit={add}>
          <Input
            className="h-8 w-56"
            aria-label={t("settings.labels.newName")}
            placeholder={t("settings.labels.newNamePlaceholder")}
            value={name}
            disabled={!prepared}
            onChange={(event) => setName(event.target.value)}
            data-testid="settings-label-name"
          />
          <Input
            type="color"
            className="h-8 w-14 px-1"
            aria-label={t("settings.labels.swatch")}
            value={swatch}
            disabled={!prepared}
            onChange={(event) => setSwatch(event.target.value)}
            data-testid="settings-label-swatch"
          />
          <Button
            type="submit"
            size="sm"
            variant="outline"
            disabled={!prepared || save.isPending || name.trim() === ""}
            data-testid="settings-label-add"
          >
            {t("settings.labels.add")}
          </Button>
        </form>
      </SettingGroup>
      {general.length > 0 ? (
        <SettingGroup title={t("settings.labels.ofGeneral")} place="computer">
          <LabelGroupList groups={general} />
        </SettingGroup>
      ) : null}
    </div>
  );
}
