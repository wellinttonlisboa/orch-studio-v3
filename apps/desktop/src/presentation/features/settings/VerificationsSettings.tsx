import { Plus } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useVerificationGates } from "@/application/useCases/verification/useVerificationGates";
import type { UpsertVerificationGateInput } from "@/domain/verification/verificationGate";
import { Button } from "@/presentation/components/ui/button";
import { SettingGroup } from "@/presentation/features/settings/SettingGroup";
import { VerificationDialog } from "@/presentation/features/settings/VerificationDialog";
import { VerificationRow } from "@/presentation/features/settings/VerificationRow";

function newGate(projectId: string): UpsertVerificationGateInput {
  return {
    id: `gate-${crypto.randomUUID()}`,
    projectId,
    stage: "implement",
    name: "",
    command: "",
    maxAttempts: 3,
    noProgressWindow: 2,
    timeoutSecs: 120,
    enabled: true,
    blocking: true,
    rubricCriteria: [],
  };
}

type VerificationsSettingsProps = { projectId: string; prepared: boolean };

/** Commands that must pass before a stage ends. */
export function VerificationsSettings({ projectId, prepared }: VerificationsSettingsProps) {
  const { t } = useTranslation();
  const [open, setOpen] = useState<{ gate: UpsertVerificationGateInput; isNew: boolean } | null>(
    null,
  );
  const gates = useVerificationGates(projectId).data ?? [];
  return (
    <div data-testid="settings-verifications">
      <SettingGroup
        title={t("settings.commands.ofProject")}
        place="team"
        actions={
          <Button
            type="button"
            size="sm"
            variant="outline"
            disabled={!prepared}
            data-testid="settings-verification-add"
            onClick={() => setOpen({ gate: newGate(projectId), isNew: true })}
          >
            <Plus aria-hidden />
            {t("settings.verifications.add")}
          </Button>
        }
      >
        {gates.map((gate) => (
          <VerificationRow
            key={gate.id}
            gate={gate}
            onEdit={() => setOpen({ gate, isNew: false })}
          />
        ))}
        {gates.length === 0 ? (
          <p className="px-4 py-3 text-sm text-text-secondary">
            {t("settings.verifications.empty")}
          </p>
        ) : null}
      </SettingGroup>
      {open ? <VerificationDialog {...open} onClose={() => setOpen(null)} /> : null}
    </div>
  );
}
