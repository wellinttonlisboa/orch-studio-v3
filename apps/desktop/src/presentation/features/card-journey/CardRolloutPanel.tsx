import { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useCardArtifact } from "@/application/useCases/cardOrchestration/useCardArtifact";
import { useCardRollout } from "@/application/useCases/cardOrchestration/useCardRollout";
import { useCompleteCardRelease } from "@/application/useCases/cardOrchestration/useCompleteCardRelease";
import { usePromoteCardToProduction } from "@/application/useCases/cardOrchestration/usePromoteCardToProduction";
import { useRecordCardDeployment } from "@/application/useCases/cardOrchestration/useRecordCardDeployment";
import { useUpdateCardRolloutValidation } from "@/application/useCases/cardOrchestration/useUpdateCardRolloutValidation";
import type { RolloutDeployment, RolloutValidationItem } from "@/domain/board/cardRollout";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/presentation/components/ui/card";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import { PanelHeader } from "@/presentation/components/ui/panel-header";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/presentation/components/ui/tabs";
import { Textarea } from "@/presentation/components/ui/textarea";

type CardRolloutPanelProps = {
  projectId: string;
  cardId: string;
};

type DeploymentDraft = {
  version: string;
  featureFlag: string;
  rolloutPercentage: string;
  pipelineUrl: string;
  status: RolloutDeployment["status"];
  notes: string;
};

function defaultDraft(dep: RolloutDeployment | null): DeploymentDraft {
  return {
    version: dep?.version ?? "",
    featureFlag: dep?.featureFlag ?? "",
    rolloutPercentage: String(dep?.rolloutPercentage ?? 100),
    pipelineUrl: dep?.pipelineUrl ?? "",
    status: dep?.status ?? "deployed",
    notes: dep?.notes ?? "",
  };
}

function ValidationRow({
  item,
  disabled,
  onToggle,
}: {
  item: RolloutValidationItem;
  disabled: boolean;
  onToggle: (status: RolloutValidationItem["status"], evidenceNote: string) => void;
}) {
  const { t } = useTranslation();
  const [note, setNote] = useState(item.evidenceNote);
  useEffect(() => {
    setNote(item.evidenceNote);
  }, [item.evidenceNote]);
  const groupLabel =
    item.kind === "regression"
      ? t("cardRollout.validation.group.regression")
      : t("cardRollout.validation.group.criterion");
  return (
    <div className="space-y-2 rounded-md border p-3" data-testid={`rollout-validation-${item.id}`}>
      <div className="flex flex-wrap items-center gap-2">
        <Badge variant="outline">{groupLabel}</Badge>
        <span className="font-mono text-xs">{item.code}</span>
        <span className="text-sm font-medium">
          {item.label || t(`cardRollout.validation.name.${item.kind}`)}
        </span>
        <Badge variant={item.status === "passed" ? "default" : "secondary"}>
          {t(`cardRollout.validation.status.${item.status}`)}
        </Badge>
      </div>
      <Textarea
        value={note}
        onChange={(event) => setNote(event.target.value)}
        placeholder={t("cardRollout.validation.evidencePlaceholder")}
        rows={2}
        aria-label={t("cardRollout.validation.evidenceAria", { code: item.code })}
      />
      <div className="flex flex-wrap gap-2">
        <Button
          type="button"
          size="sm"
          variant={item.status === "passed" ? "default" : "outline"}
          disabled={disabled}
          onClick={() => onToggle("passed", note)}
        >
          {t("cardRollout.validation.pass")}
        </Button>
        <Button
          type="button"
          size="sm"
          variant={item.status === "failed" ? "destructive" : "outline"}
          disabled={disabled}
          onClick={() => onToggle("failed", note)}
        >
          {t("cardRollout.validation.fail")}
        </Button>
      </div>
    </div>
  );
}

function DeploymentEditor({
  title,
  draft,
  onChange,
  onSave,
  isSaving,
  testId,
}: {
  title: string;
  draft: DeploymentDraft;
  onChange: (next: DeploymentDraft) => void;
  onSave: () => void;
  isSaving: boolean;
  testId: string;
}) {
  const { t } = useTranslation();
  return (
    <Card data-testid={testId}>
      <CardHeader>
        <CardTitle className="text-base">{title}</CardTitle>
      </CardHeader>
      <CardContent className="grid gap-3 sm:grid-cols-2">
        <div className="space-y-1 text-sm">
          <span>{t("cardRollout.deployment.version")}</span>
          <Input
            value={draft.version}
            onChange={(event) => onChange({ ...draft, version: event.target.value })}
            placeholder={t("cardRollout.deployment.versionPlaceholder")}
            aria-label={t("cardRollout.deployment.version")}
          />
        </div>
        <div className="space-y-1 text-sm">
          <span>{t("cardRollout.deployment.featureFlag")}</span>
          <Input
            value={draft.featureFlag}
            onChange={(event) => onChange({ ...draft, featureFlag: event.target.value })}
            placeholder={t("cardRollout.deployment.featureFlagPlaceholder")}
            aria-label={t("cardRollout.deployment.featureFlag")}
          />
        </div>
        <div className="space-y-1 text-sm">
          <span>{t("cardRollout.deployment.rolloutPercentage")}</span>
          <Input
            type="number"
            min={0}
            max={100}
            value={draft.rolloutPercentage}
            onChange={(event) => onChange({ ...draft, rolloutPercentage: event.target.value })}
            aria-label={t("cardRollout.deployment.rolloutPercentage")}
          />
        </div>
        <div className="space-y-1 text-sm sm:col-span-2">
          <span>{t("cardRollout.deployment.pipelineUrl")}</span>
          <Input
            value={draft.pipelineUrl}
            onChange={(event) => onChange({ ...draft, pipelineUrl: event.target.value })}
            placeholder={t("cardRollout.deployment.pipelineUrlPlaceholder")}
            aria-label={t("cardRollout.deployment.pipelineUrl")}
          />
        </div>
        <div className="space-y-1 text-sm sm:col-span-2">
          <span>{t("cardRollout.deployment.notes")}</span>
          <Textarea
            value={draft.notes}
            onChange={(event) => onChange({ ...draft, notes: event.target.value })}
            rows={2}
            aria-label={t("cardRollout.deployment.notes")}
          />
        </div>
        <div className="sm:col-span-2">
          <Button type="button" disabled={isSaving} onClick={onSave}>
            {t("cardRollout.deployment.save")}
          </Button>
        </div>
      </CardContent>
    </Card>
  );
}

export function CardRolloutPanel({ projectId, cardId }: CardRolloutPanelProps) {
  const { t } = useTranslation();
  const rolloutQuery = useCardRollout(projectId, cardId);
  const recordDeployment = useRecordCardDeployment(projectId, cardId);
  const updateValidation = useUpdateCardRolloutValidation(projectId, cardId);
  const [postmortem, setPostmortem] = useState("");
  const promote = usePromoteCardToProduction(projectId, cardId);
  const completeRelease = useCompleteCardRelease(projectId, cardId);

  const rollout = rolloutQuery.data;
  const releaseMd = useCardArtifact(projectId, cardId, "release.md", {
    enabled: Boolean(rollout?.hasReleaseMarkdown),
  });
  const postmortemMd = useCardArtifact(projectId, cardId, "postmortem.md", {
    enabled: Boolean(rollout?.hasPostmortemMarkdown),
  });

  const [homologDraft, setHomologDraft] = useState<DeploymentDraft>(defaultDraft(null));
  const [productionDraft, setProductionDraft] = useState<DeploymentDraft>(defaultDraft(null));

  useEffect(() => {
    if (rollout) {
      setHomologDraft(defaultDraft(rollout.homolog));
      setProductionDraft(defaultDraft(rollout.production));
    }
  }, [rollout]);

  const criterionItems = useMemo(
    () => rollout?.validations.filter((item) => item.kind === "criterion") ?? [],
    [rollout],
  );
  const regressionItems = useMemo(
    () => rollout?.validations.filter((item) => item.kind === "regression") ?? [],
    [rollout],
  );

  const homologReady = useMemo(() => {
    if (!rollout?.homolog) {
      return false;
    }
    const deployed = rollout.homolog.status === "deployed" || rollout.homolog.status === "verified";
    const validations =
      rollout.validations.length > 0 &&
      rollout.validations.every((item) => item.status === "passed");
    return deployed && validations;
  }, [rollout]);

  const productionReady = Boolean(
    rollout?.production &&
      (rollout.production.status === "deployed" || rollout.production.status === "verified"),
  );

  const releaseCompleted = Boolean(rollout?.releaseNotesGenerated || rollout?.hasReleaseMarkdown);

  if (rolloutQuery.isLoading) {
    return <p className="text-sm">{t("state.loading")}</p>;
  }

  if (!rollout) {
    return <p className="text-sm text-destructive">{t("cardRollout.loadError")}</p>;
  }

  const buildDeploymentPayload = (
    draft: DeploymentDraft,
    environment: "homolog" | "production",
  ) => {
    const pct = Number.parseInt(draft.rolloutPercentage, 10);
    const pipeline = draft.pipelineUrl.trim();
    return {
      environment,
      version: draft.version,
      featureFlag: draft.featureFlag,
      rolloutPercentage: Number.isFinite(pct) ? pct : 0,
      pipelineUrl: pipeline.length > 0 ? pipeline : undefined,
      status: draft.status,
      notes: draft.notes,
    };
  };

  const saveHomolog = () => {
    recordDeployment.mutate(buildDeploymentPayload(homologDraft, "homolog"));
  };

  const saveProduction = () => {
    recordDeployment.mutate(buildDeploymentPayload(productionDraft, "production"));
  };

  return (
    <div className="space-y-4" data-testid="card-rollout-panel">
      <PanelHeader title={t("cardRollout.title")} description={t("cardRollout.description")} />
      {recordDeployment.isError ? (
        <p className="text-sm text-destructive" role="alert">
          <RequestErrorText
            error={recordDeployment.error}
            fallback="cardRollout.errors.recordDeployment"
          />
        </p>
      ) : null}
      {updateValidation.isError ? (
        <p className="text-sm text-destructive" role="alert">
          <RequestErrorText
            error={updateValidation.error}
            fallback="cardRollout.errors.updateValidation"
          />
        </p>
      ) : null}
      <Tabs defaultValue="homolog">
        <TabsList>
          <TabsTrigger value="homolog" data-testid="rollout-tab-homolog">
            {t("cardRollout.tabs.homolog")}
          </TabsTrigger>
          <TabsTrigger value="production" data-testid="rollout-tab-production">
            {t("cardRollout.tabs.production")}
          </TabsTrigger>
        </TabsList>
        <TabsContent value="homolog" className="space-y-4">
          <DeploymentEditor
            title={t("cardRollout.homolog.deploymentTitle")}
            draft={homologDraft}
            onChange={setHomologDraft}
            onSave={saveHomolog}
            isSaving={recordDeployment.isPending}
            testId="rollout-homolog-deployment"
          />
          <Card>
            <CardHeader>
              <CardTitle className="text-base">
                {t("cardRollout.homolog.validationTitle")}
              </CardTitle>
            </CardHeader>
            <CardContent className="space-y-3">
              {criterionItems.map((item) => (
                <ValidationRow
                  key={item.id}
                  item={item}
                  disabled={updateValidation.isPending}
                  onToggle={(status, evidenceNote) =>
                    updateValidation.mutate({
                      validationId: item.id,
                      status,
                      evidenceNote,
                    })
                  }
                />
              ))}
              {regressionItems.map((item) => (
                <ValidationRow
                  key={item.id}
                  item={item}
                  disabled={updateValidation.isPending}
                  onToggle={(status, evidenceNote) =>
                    updateValidation.mutate({
                      validationId: item.id,
                      status,
                      evidenceNote,
                    })
                  }
                />
              ))}
            </CardContent>
          </Card>
          <Button
            type="button"
            data-testid="rollout-promote-production"
            disabled={!homologReady || promote.isPending}
            onClick={() => promote.mutate()}
          >
            {t("cardRollout.homolog.promote")}
          </Button>
        </TabsContent>
        <TabsContent value="production" className="space-y-4">
          <DeploymentEditor
            title={t("cardRollout.production.deploymentTitle")}
            draft={productionDraft}
            onChange={setProductionDraft}
            onSave={saveProduction}
            isSaving={recordDeployment.isPending}
            testId="rollout-production-deployment"
          />
          <Card>
            <CardHeader>
              <CardTitle className="text-base">
                {t("cardRollout.production.releaseTitle")}
              </CardTitle>
            </CardHeader>
            <CardContent className="space-y-3 text-sm">
              <div className="flex flex-wrap items-center gap-2">
                <Badge
                  variant={rollout.hasReleaseMarkdown ? "default" : "outline"}
                  data-testid="rollout-release-badge"
                >
                  {t("cardRollout.production.releaseBadge")}
                </Badge>
                {rollout.hasPostmortemMarkdown ? (
                  <Badge>{t("cardRollout.production.postmortemBadge")}</Badge>
                ) : null}
              </div>
              {releaseMd.data?.content ? (
                <pre
                  className="max-h-48 overflow-auto rounded-md bg-muted p-3 text-xs whitespace-pre-wrap"
                  data-testid="rollout-release-preview"
                >
                  {releaseMd.data.content}
                </pre>
              ) : (
                <p className="text-text-secondary">{t("cardRollout.production.releaseEmpty")}</p>
              )}
              {postmortemMd.data?.content ? (
                <pre className="max-h-40 overflow-auto rounded-md bg-muted p-3 text-xs whitespace-pre-wrap">
                  {postmortemMd.data.content}
                </pre>
              ) : null}
            </CardContent>
          </Card>
          {releaseCompleted ? null : (
            <div className="space-y-1.5">
              <Label htmlFor="rollout-postmortem">{t("cardRollout.postmortem.label")}</Label>
              <Textarea
                id="rollout-postmortem"
                rows={3}
                value={postmortem}
                placeholder={t("cardRollout.postmortem.placeholder")}
                data-testid="rollout-postmortem"
                onChange={(event) => setPostmortem(event.target.value)}
              />
            </div>
          )}
          <Button
            type="button"
            data-testid="rollout-complete-release"
            disabled={!productionReady || releaseCompleted || completeRelease.isPending}
            onClick={() => completeRelease.mutate(postmortem.trim() || undefined)}
          >
            {t("cardRollout.production.complete")}
          </Button>
        </TabsContent>
      </Tabs>
    </div>
  );
}
