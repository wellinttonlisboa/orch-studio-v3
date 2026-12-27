import { Plus } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useStageHooks } from "@/application/useCases/stageHook/useStageHooks";
import type { UpsertStageHookInput } from "@/domain/stageHook/stageHook";
import { Button } from "@/presentation/components/ui/button";
import { SettingGroup } from "@/presentation/features/settings/SettingGroup";
import { StageHookDialog } from "@/presentation/features/settings/StageHookDialog";
import { StageHookRow } from "@/presentation/features/settings/StageHookRow";
import type { SettingsLevel } from "@/presentation/features/settings/settingsLevel";

function newHook(projectId: string | null): UpsertStageHookInput {
  return {
    id: `hook-${crypto.randomUUID()}`,
    projectId,
    stage: "implement",
    timing: "pre_stage",
    name: "",
    command: "",
    timeoutSecs: 60,
    failClosed: true,
    enabled: true,
  };
}

/** Commands that run before or after a stage. The general ones run in every project. */
export function StageHooksSettings({ level }: { level: SettingsLevel }) {
  const { t } = useTranslation();
  const { projectId } = level;
  const [open, setOpen] = useState<{ hook: UpsertStageHookInput; isNew: boolean } | null>(null);
  const hooks = useStageHooks({ projectId }).data ?? [];
  const own = hooks.filter((hook) => hook.projectId === projectId);
  const general = projectId === null ? [] : hooks.filter((hook) => hook.projectId === null);
  return (
    <div className="space-y-6" data-testid="settings-stage-hooks">
      <SettingGroup
        title={t(projectId === null ? "settings.hooks.title" : "settings.commands.ofProject")}
        place={projectId === null ? "computer" : "team"}
        actions={
          <Button
            type="button"
            size="sm"
            variant="outline"
            disabled={!level.prepared}
            data-testid="settings-stage-hook-add"
            onClick={() => setOpen({ hook: newHook(projectId), isNew: true })}
          >
            <Plus aria-hidden />
            {t("settings.hooks.add")}
          </Button>
        }
      >
        {own.map((hook) => (
          <StageHookRow
            key={hook.id}
            hook={hook}
            editable
            onEdit={() => setOpen({ hook, isNew: false })}
          />
        ))}
        {own.length === 0 ? (
          <p className="px-4 py-3 text-sm text-text-secondary">{t("settings.hooks.empty")}</p>
        ) : null}
      </SettingGroup>
      {general.length > 0 ? (
        <SettingGroup title={t("settings.commands.ofGeneral")} place="computer">
          {general.map((hook) => (
            <StageHookRow key={hook.id} hook={hook} editable={false} onEdit={() => undefined} />
          ))}
        </SettingGroup>
      ) : null}
      {open ? <StageHookDialog {...open} onClose={() => setOpen(null)} /> : null}
    </div>
  );
}
