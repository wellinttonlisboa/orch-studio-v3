import { useTranslation } from "react-i18next";
import { useTrustProjectCommand } from "@/application/useCases/projects/useTrustProjectCommand";
import { useDeleteVerificationGate } from "@/application/useCases/verification/useDeleteVerificationGate";
import { useUpsertVerificationGate } from "@/application/useCases/verification/useUpsertVerificationGate";
import type { VerificationGate } from "@/domain/verification/verificationGate";
import { Badge } from "@/presentation/components/ui/badge";
import { CommandRow } from "@/presentation/features/settings/CommandRow";
import { useDeletedToast } from "@/presentation/features/settings/useDeletedToast";

type VerificationRowProps = { gate: VerificationGate; onEdit: () => void };

export function VerificationRow({ gate, onEdit }: VerificationRowProps) {
  const { t } = useTranslation();
  const save = useUpsertVerificationGate(gate.projectId);
  const remove = useDeleteVerificationGate(gate.projectId);
  const trust = useTrustProjectCommand(gate.projectId);
  const deleteCommand = useDeletedToast();
  return (
    <CommandRow
      name={gate.name}
      command={gate.command}
      when={t(`cardStage.${gate.stage}`)}
      badges={
        gate.blocking ? <Badge variant="outline">{t("settings.commands.stops")}</Badge> : null
      }
      enabled={gate.enabled}
      confirmed={gate.confirmed}
      actions={{
        onToggle: (enabled) => save.mutate({ ...gate, enabled }),
        onConfirm: () => trust.mutate(gate.command),
        onEdit,
        onDelete: () =>
          void deleteCommand({
            told: t("settings.commands.deleted", { name: gate.name }),
            remove: () => remove.mutateAsync({ gateId: gate.id, stage: gate.stage }),
            restore: gate.confirmed ? () => save.mutate(gate) : null,
          }),
        disabled: save.isPending || remove.isPending || trust.isPending,
      }}
      testId={`settings-verification-${gate.id}`}
    />
  );
}
