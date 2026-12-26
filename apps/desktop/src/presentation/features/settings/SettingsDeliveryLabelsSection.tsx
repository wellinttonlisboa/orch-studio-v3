import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import {
  useDeleteLabelGroup,
  useLabelGroups,
  useUpsertLabelGroup,
} from "@/application/useCases/board/useLabelGroups";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import type { CardLabelChip } from "@/domain/board/cardLabel";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";

function newId(): string {
  return crypto.randomUUID();
}

export function SettingsDeliveryLabelsSection() {
  const { t } = useTranslation();
  const { activeProjectId } = useActiveProject();
  const groupsQuery = useLabelGroups(activeProjectId);
  const upsert = useUpsertLabelGroup(activeProjectId);
  const remove = useDeleteLabelGroup(activeProjectId);

  const [draftName, setDraftName] = useState("");
  const [draftSwatch, setDraftSwatch] = useState("#6b7280");

  const sortedGroups = useMemo(
    () => [...(groupsQuery.data ?? [])].sort((a, b) => a.ordinal - b.ordinal),
    [groupsQuery.data],
  );

  const addGroup = () => {
    const name = draftName.trim();
    if (!name) {
      return;
    }
    const label: CardLabelChip = { id: newId(), name, swatch: draftSwatch };
    void upsert.mutateAsync({
      id: newId(),
      name,
      projectId: activeProjectId,
      ordinal: sortedGroups.length,
      labels: [label],
    });
    setDraftName("");
  };

  return (
    <div
      className="space-y-4 rounded-lg border border-border-hairline bg-surface-2 p-4"
      data-testid="settings-delivery-labels"
    >
      <div>
        <h2 className="text-sm font-medium text-text-primary">
          {t("settings.delivery.labels.title")}
        </h2>
        <p className="text-sm text-text-secondary">{t("settings.delivery.labels.description")}</p>
      </div>

      {!activeProjectId ? (
        <p className="text-sm text-text-muted">{t("settings.delivery.labels.noProject")}</p>
      ) : groupsQuery.isLoading ? (
        <p className="text-sm text-text-secondary">{t("settings.loading")}</p>
      ) : (
        <ul className="space-y-3">
          {sortedGroups.map((group) => (
            <li
              key={group.id}
              className="space-y-2 rounded-md border border-border-hairline px-3 py-2"
              data-testid={`settings-label-group-${group.id}`}
            >
              <div className="flex items-center justify-between gap-2">
                <span className="text-sm font-medium">{group.name}</span>
                <Button
                  type="button"
                  size="sm"
                  variant="ghost"
                  className="text-destructive"
                  disabled={remove.isPending}
                  onClick={() => void remove.mutateAsync(group.id)}
                >
                  {t("settings.delivery.labels.deleteGroup")}
                </Button>
              </div>
              <ul className="flex flex-wrap gap-2">
                {group.labels.map((label) => (
                  <li
                    key={label.id}
                    className="flex items-center gap-2 rounded border border-border-hairline px-2 py-1 text-xs"
                  >
                    <span
                      className="size-2.5 rounded-full"
                      style={{ backgroundColor: label.swatch }}
                      aria-hidden
                    />
                    {label.name}
                  </li>
                ))}
              </ul>
            </li>
          ))}
        </ul>
      )}

      {activeProjectId ? (
        <div className="grid gap-3 sm:grid-cols-[1fr_auto_auto] sm:items-end">
          <div className="space-y-2">
            <Label htmlFor="settings-label-name">{t("settings.delivery.labels.newName")}</Label>
            <Input
              id="settings-label-name"
              data-testid="settings-label-name"
              value={draftName}
              onChange={(event) => setDraftName(event.target.value)}
              placeholder={t("settings.delivery.labels.newNamePlaceholder")}
            />
          </div>
          <div className="space-y-2">
            <Label htmlFor="settings-label-swatch">{t("settings.delivery.labels.swatch")}</Label>
            <Input
              id="settings-label-swatch"
              data-testid="settings-label-swatch"
              type="color"
              className="h-9 w-20 px-1"
              value={draftSwatch}
              onChange={(event) => setDraftSwatch(event.target.value)}
            />
          </div>
          <Button
            type="button"
            data-testid="settings-label-add"
            disabled={upsert.isPending}
            onClick={addGroup}
          >
            {t("settings.delivery.labels.addGroup")}
          </Button>
        </div>
      ) : null}
    </div>
  );
}
