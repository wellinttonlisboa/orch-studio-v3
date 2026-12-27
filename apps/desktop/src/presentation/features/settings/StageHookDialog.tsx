import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useUpsertStageHook } from "@/application/useCases/stageHook/useUpsertStageHook";
import { CARD_WORK_STAGES, type CardWorkStage } from "@/domain/board/cardStage";
import type { HookTiming } from "@/domain/stageHook/hookTiming";
import type { UpsertStageHookInput } from "@/domain/stageHook/stageHook";
import { CommandDialog } from "@/presentation/features/settings/CommandDialog";
import { FormField } from "@/presentation/features/settings/FormField";

const TIMINGS: HookTiming[] = ["pre_stage", "post_stage"];

type StageHookDialogProps = {
  hook: UpsertStageHookInput;
  isNew: boolean;
  onClose: () => void;
};

export function StageHookDialog({ hook, isNew, onClose }: StageHookDialogProps) {
  const { t } = useTranslation();
  const [draft, setDraft] = useState(hook);
  const [seconds, setSeconds] = useState(String(hook.timeoutSecs));
  const save = useUpsertStageHook();
  const change = (own: Partial<UpsertStageHookInput>) => setDraft({ ...draft, ...own });
  const name = draft.name.trim();
  const command = draft.command.trim();
  const timeoutSecs = Number(seconds);
  return (
    <CommandDialog
      title={t(isNew ? "settings.hooks.new" : "settings.hooks.edit")}
      stops={{
        label: t("settings.hooks.stops"),
        value: draft.failClosed,
        onChange: (failClosed) => change({ failClosed }),
      }}
      ready={name !== "" && command !== "" && timeoutSecs >= 1 && !save.isPending}
      onSave={() => save.mutate({ ...draft, name, command, timeoutSecs }, { onSuccess: onClose })}
      onClose={onClose}
      testId="settings-stage-hook-form"
    >
      <FormField
        label={t("settings.commands.name")}
        value={draft.name}
        onChange={(own) => change({ name: own })}
        testId="settings-stage-hook-name"
      />
      <FormField
        label={t("settings.commands.command")}
        value={draft.command}
        onChange={(own) => change({ command: own })}
        mono
        testId="settings-stage-hook-command"
      />
      <div className="grid items-end gap-3 sm:grid-cols-3">
        <FormField
          label={t("settings.hooks.timing")}
          value={draft.timing}
          options={TIMINGS.map((value) => ({ value, label: t(`settings.hooks.timing.${value}`) }))}
          onChange={(own) => change({ timing: own as HookTiming })}
        />
        <FormField
          label={t("settings.commands.stage")}
          value={draft.stage}
          options={CARD_WORK_STAGES.map((value) => ({ value, label: t(`cardStage.${value}`) }))}
          onChange={(own) => change({ stage: own as CardWorkStage })}
        />
        <FormField
          label={t("settings.commands.timeout")}
          type="number"
          value={seconds}
          onChange={setSeconds}
        />
      </div>
    </CommandDialog>
  );
}
