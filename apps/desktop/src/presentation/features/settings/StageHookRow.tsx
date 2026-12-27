import { useTranslation } from "react-i18next";
import { useTrustProjectCommand } from "@/application/useCases/projects/useTrustProjectCommand";
import { useDeleteStageHook } from "@/application/useCases/stageHook/useDeleteStageHook";
import { useUpsertStageHook } from "@/application/useCases/stageHook/useUpsertStageHook";
import type { StageHook } from "@/domain/stageHook/stageHook";
import { Badge } from "@/presentation/components/ui/badge";
import { CommandRow } from "@/presentation/features/settings/CommandRow";
import { useDeletedCommandToast } from "@/presentation/features/settings/useDeletedCommandToast";

type StageHookRowProps = {
  hook: StageHook;
  /** False for a general one seen from a project. */
  editable: boolean;
  onEdit: () => void;
};

export function StageHookRow({ hook, editable, onEdit }: StageHookRowProps) {
  const { t } = useTranslation();
  const save = useUpsertStageHook();
  const remove = useDeleteStageHook();
  const trust = useTrustProjectCommand(hook.projectId ?? "");
  const tellDeleted = useDeletedCommandToast();
  return (
    <CommandRow
      name={hook.name}
      command={hook.command}
      when={t(`settings.hooks.when.${hook.timing}`, { stage: t(`cardStage.${hook.stage}`) })}
      badges={
        hook.failClosed ? <Badge variant="outline">{t("settings.commands.stops")}</Badge> : null
      }
      enabled={hook.enabled}
      confirmed={hook.confirmed}
      actions={
        editable
          ? {
              onToggle: (enabled) => save.mutate({ ...hook, enabled }),
              onConfirm: () => trust.mutate(hook.command),
              onEdit,
              onDelete: () =>
                remove.mutate(hook, {
                  // Bringing back one that nobody read here would let it run.
                  onSuccess: () =>
                    hook.confirmed && tellDeleted(hook.name, () => save.mutate(hook)),
                }),
              disabled: save.isPending || remove.isPending || trust.isPending,
            }
          : undefined
      }
      testId={`settings-stage-hook-${hook.id}`}
    />
  );
}
