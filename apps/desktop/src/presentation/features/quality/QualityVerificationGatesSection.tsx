import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useDeleteVerificationGate } from "@/application/useCases/verification/useDeleteVerificationGate";
import { useUpsertVerificationGate } from "@/application/useCases/verification/useUpsertVerificationGate";
import { useVerificationGates } from "@/application/useCases/verification/useVerificationGates";
import { CARD_JOURNEY_STEP_ORDER, type CardJourneyStep } from "@/domain/board/cardJourneyStep";
import {
  OrchEntityPicker,
  type OrchEntityPickerItem,
} from "@/presentation/components/orch/OrchEntityPicker";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Checkbox } from "@/presentation/components/ui/checkbox";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import { PanelHeader } from "@/presentation/components/ui/panel-header";

type QualityVerificationGatesSectionProps = {
  projectId: string | null;
};

function newGateId(): string {
  return `gate-${crypto.randomUUID()}`;
}

const defaultDraft = {
  id: newGateId(),
  name: "",
  command: "",
  maxAttempts: 3,
  noProgressWindow: 2,
  timeoutSecs: 120,
  enabled: true,
  blocking: true,
};

export function QualityVerificationGatesSection({
  projectId,
}: QualityVerificationGatesSectionProps) {
  const { t } = useTranslation();
  const [stage, setStage] = useState<CardJourneyStep>("implement");
  const [editingId, setEditingId] = useState<string | null>(null);
  const [draft, setDraft] = useState(defaultDraft);

  const gatesQuery = useVerificationGates(projectId, stage);
  const upsert = useUpsertVerificationGate(projectId);
  const remove = useDeleteVerificationGate(projectId);

  const stepItems: OrchEntityPickerItem[] = useMemo(
    () =>
      CARD_JOURNEY_STEP_ORDER.map((step) => ({
        id: step,
        label: t(`cardJourney.steps.${step}`),
      })),
    [t],
  );

  const gates = gatesQuery.data ?? [];

  const resetDraft = () => {
    setEditingId(null);
    setDraft({ ...defaultDraft, id: newGateId() });
  };

  const loadGate = (gateId: string) => {
    const gate = gates.find((g) => g.id === gateId);
    if (!gate) {
      return;
    }
    setEditingId(gate.id);
    setDraft({
      id: gate.id,
      name: gate.name,
      command: gate.command,
      maxAttempts: gate.maxAttempts,
      noProgressWindow: gate.noProgressWindow,
      timeoutSecs: gate.timeoutSecs,
      enabled: gate.enabled,
      blocking: gate.blocking,
    });
  };

  const onSave = () => {
    if (!projectId || !draft.name.trim() || !draft.command.trim()) {
      return;
    }
    void upsert
      .mutateAsync({
        id: draft.id,
        projectId,
        stage,
        name: draft.name.trim(),
        command: draft.command.trim(),
        maxAttempts: draft.maxAttempts,
        noProgressWindow: draft.noProgressWindow,
        timeoutSecs: draft.timeoutSecs,
        enabled: draft.enabled,
        blocking: draft.blocking,
        rubricCriteria: [],
      })
      .then(() => resetDraft());
  };

  if (!projectId) {
    return <p className="text-sm text-text-secondary">{t("quality.verification.noProject")}</p>;
  }

  return (
    <section
      className="space-y-4 rounded-lg border border-border-hairline bg-surface-2 p-4"
      data-testid="quality-verification-gates"
    >
      <PanelHeader
        title={t("quality.verification.title")}
        description={t("quality.verification.subtitle")}
      />
      <div className="max-w-md space-y-2">
        <Label>{t("quality.verification.stage")}</Label>
        <OrchEntityPicker
          mode="single"
          items={stepItems}
          value={stage}
          onValueChange={(id) => {
            if (id) {
              setStage(id as CardJourneyStep);
              resetDraft();
            }
          }}
          placeholder={t("quality.verification.stagePlaceholder")}
          searchPlaceholder={t("quality.verification.stageSearch")}
          emptyLabel={t("quality.verification.stageEmpty")}
          data-testid="quality-verification-stage-picker"
        />
      </div>

      {gatesQuery.isLoading ? (
        <p className="text-sm text-text-secondary">{t("state.loading")}</p>
      ) : gates.length === 0 ? (
        <p className="text-sm text-text-muted">{t("quality.verification.empty")}</p>
      ) : (
        <ul className="space-y-2">
          {gates.map((gate) => (
            <li
              key={gate.id}
              className="flex flex-wrap items-center justify-between gap-2 rounded-md border border-border-hairline px-3 py-2 text-sm"
              data-testid={`quality-verification-gate-${gate.id}`}
            >
              <div className="flex min-w-0 flex-wrap items-center gap-2">
                <span className="font-medium">{gate.name}</span>
                {!gate.enabled ? (
                  <Badge variant="outline">{t("quality.verification.disabled")}</Badge>
                ) : null}
                {gate.blocking ? (
                  <Badge variant="secondary">{t("quality.verification.blocking")}</Badge>
                ) : null}
                <span className="font-mono text-xs text-text-muted">{gate.command}</span>
              </div>
              <div className="flex gap-2">
                <Button
                  type="button"
                  size="sm"
                  variant="outline"
                  data-testid={`quality-verification-gate-edit-${gate.id}`}
                  onClick={() => loadGate(gate.id)}
                >
                  {t("quality.verification.edit")}
                </Button>
                <Button
                  type="button"
                  size="sm"
                  variant="ghost"
                  className="text-destructive"
                  disabled={remove.isPending}
                  data-testid={`quality-verification-gate-delete-${gate.id}`}
                  onClick={() => void remove.mutateAsync({ gateId: gate.id, stage })}
                >
                  {t("quality.verification.delete")}
                </Button>
              </div>
            </li>
          ))}
        </ul>
      )}

      <div className="space-y-3 rounded-md border border-border-hairline p-3">
        <h3 className="text-sm font-medium">
          {editingId ? t("quality.verification.formEdit") : t("quality.verification.formNew")}
        </h3>
        <div className="grid gap-3 md:grid-cols-2">
          <div className="space-y-2">
            <Label htmlFor="verification-gate-name">{t("quality.verification.name")}</Label>
            <Input
              id="verification-gate-name"
              value={draft.name}
              onChange={(e) => setDraft({ ...draft, name: e.target.value })}
              data-testid="quality-verification-gate-name"
            />
          </div>
          <div className="space-y-2 md:col-span-2">
            <Label htmlFor="verification-gate-command">{t("quality.verification.command")}</Label>
            <Input
              id="verification-gate-command"
              value={draft.command}
              onChange={(e) => setDraft({ ...draft, command: e.target.value })}
              className="font-mono text-xs"
              data-testid="quality-verification-gate-command"
            />
          </div>
          <div className="space-y-2">
            <Label htmlFor="verification-gate-max-attempts">
              {t("quality.verification.maxAttempts")}
            </Label>
            <Input
              id="verification-gate-max-attempts"
              type="number"
              min={1}
              value={draft.maxAttempts}
              onChange={(e) => setDraft({ ...draft, maxAttempts: Number(e.target.value) || 1 })}
              data-testid="quality-verification-gate-max-attempts"
            />
          </div>
          <div className="space-y-2">
            <Label htmlFor="verification-gate-no-progress">
              {t("quality.verification.noProgressWindow")}
            </Label>
            <Input
              id="verification-gate-no-progress"
              type="number"
              min={1}
              value={draft.noProgressWindow}
              onChange={(e) =>
                setDraft({ ...draft, noProgressWindow: Number(e.target.value) || 1 })
              }
              data-testid="quality-verification-gate-no-progress"
            />
          </div>
          <div className="space-y-2">
            <Label htmlFor="verification-gate-timeout">{t("quality.verification.timeout")}</Label>
            <Input
              id="verification-gate-timeout"
              type="number"
              min={1}
              value={draft.timeoutSecs}
              onChange={(e) => setDraft({ ...draft, timeoutSecs: Number(e.target.value) || 1 })}
              data-testid="quality-verification-gate-timeout"
            />
          </div>
          <hr className="md:col-span-2 border-border-hairline" />
          <div className="flex items-center gap-2 text-sm">
            <Checkbox
              id="verification-gate-enabled"
              checked={draft.enabled}
              onCheckedChange={(checked) => setDraft({ ...draft, enabled: checked === true })}
              data-testid="quality-verification-gate-enabled"
            />
            <Label htmlFor="verification-gate-enabled">{t("quality.verification.enabled")}</Label>
          </div>
          <div className="flex items-center gap-2 text-sm">
            <Checkbox
              id="verification-gate-blocking"
              checked={draft.blocking}
              onCheckedChange={(checked) => setDraft({ ...draft, blocking: checked === true })}
              data-testid="quality-verification-gate-blocking"
            />
            <Label htmlFor="verification-gate-blocking">
              {t("quality.verification.blockingToggle")}
            </Label>
          </div>
        </div>
        <div className="flex flex-wrap gap-2">
          <Button
            type="button"
            size="sm"
            disabled={upsert.isPending || !draft.name.trim() || !draft.command.trim()}
            data-testid="quality-verification-gate-save"
            onClick={onSave}
          >
            {t("quality.verification.save")}
          </Button>
          {editingId ? (
            <Button type="button" size="sm" variant="ghost" onClick={resetDraft}>
              {t("quality.verification.cancel")}
            </Button>
          ) : null}
        </div>
      </div>
    </section>
  );
}
