import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useUpsertVerificationGate } from "@/application/useCases/verification/useUpsertVerificationGate";
import { CARD_WORK_STAGES, type CardWorkStage } from "@/domain/board/cardStage";
import type { UpsertVerificationGateInput } from "@/domain/verification/verificationGate";
import { CommandDialog } from "@/presentation/features/settings/CommandDialog";
import { FormField } from "@/presentation/features/settings/FormField";

type VerificationDialogProps = {
  gate: UpsertVerificationGateInput;
  isNew: boolean;
  onClose: () => void;
};

export function VerificationDialog({ gate, isNew, onClose }: VerificationDialogProps) {
  const { t } = useTranslation();
  const [draft, setDraft] = useState(gate);
  const [numbers, setNumbers] = useState({
    timeoutSecs: String(gate.timeoutSecs),
    maxAttempts: String(gate.maxAttempts),
    noProgressWindow: String(gate.noProgressWindow),
  });
  const save = useUpsertVerificationGate(gate.projectId);
  const change = (own: Partial<UpsertVerificationGateInput>) => setDraft({ ...draft, ...own });
  const next = {
    ...draft,
    name: draft.name.trim(),
    command: draft.command.trim(),
    timeoutSecs: Number(numbers.timeoutSecs),
    maxAttempts: Number(numbers.maxAttempts),
    noProgressWindow: Number(numbers.noProgressWindow),
  };
  const complete =
    next.name !== "" &&
    next.command !== "" &&
    [next.timeoutSecs, next.maxAttempts, next.noProgressWindow].every((own) => own >= 1);
  const number = (field: keyof typeof numbers) => (
    <FormField
      label={t(
        field === "timeoutSecs" ? "settings.commands.timeout" : `settings.verifications.${field}`,
      )}
      type="number"
      value={numbers[field]}
      onChange={(own) => setNumbers({ ...numbers, [field]: own })}
    />
  );
  return (
    <CommandDialog
      title={t(isNew ? "settings.verifications.new" : "settings.verifications.edit")}
      stops={{
        label: t("settings.verifications.stops"),
        value: draft.blocking,
        onChange: (blocking) => change({ blocking }),
      }}
      ready={complete && !save.isPending}
      onSave={() => save.mutate(next, { onSuccess: onClose })}
      onClose={onClose}
      testId="settings-verification-form"
    >
      <FormField
        label={t("settings.commands.name")}
        value={draft.name}
        onChange={(own) => change({ name: own })}
        testId="settings-verification-name"
      />
      <FormField
        label={t("settings.commands.command")}
        value={draft.command}
        onChange={(own) => change({ command: own })}
        mono
        testId="settings-verification-command"
      />
      <div className="grid items-end gap-3 sm:grid-cols-2">
        <FormField
          label={t("settings.commands.stage")}
          value={draft.stage}
          options={CARD_WORK_STAGES.map((value) => ({ value, label: t(`cardStage.${value}`) }))}
          onChange={(own) => change({ stage: own as CardWorkStage })}
          testId="settings-verification-stage"
        />
        {number("timeoutSecs")}
        {number("maxAttempts")}
        {number("noProgressWindow")}
      </div>
    </CommandDialog>
  );
}
