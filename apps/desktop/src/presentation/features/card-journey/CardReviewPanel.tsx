import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useCardArtifact } from "@/application/useCases/cardOrchestration/useCardArtifact";
import { useCardReviewReport } from "@/application/useCases/cardOrchestration/useCardReviewReport";
import { useRunCardReviewChecks } from "@/application/useCases/cardOrchestration/useRunCardReviewChecks";
import { useSubmitCardVerdict } from "@/application/useCases/cardOrchestration/useSubmitCardVerdict";
import { useTriggerCardAutoFix } from "@/application/useCases/cardOrchestration/useTriggerCardAutoFix";
import type {
  ArchitecturalLayer,
  ReviewFinding,
  ReviewFindingSeverity,
} from "@/domain/board/cardReview";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/presentation/components/ui/card";
import { PanelHeader } from "@/presentation/components/ui/panel-header";
import { ScrollArea } from "@/presentation/components/ui/scroll-area";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/presentation/components/ui/select";
import { StatusPill } from "@/presentation/components/ui/status-pill";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/presentation/components/ui/tabs";
import { Textarea } from "@/presentation/components/ui/textarea";

const LAYER_ORDER: ArchitecturalLayer[] = [
  "domain",
  "application",
  "infrastructure",
  "presentation",
  "other",
];

const SEVERITY_ORDER: ReviewFindingSeverity[] = ["blocker", "major", "minor", "nit"];

type CardReviewPanelProps = {
  projectId: string;
  cardId: string;
};

export function CardReviewPanel({ projectId, cardId }: CardReviewPanelProps) {
  const { t } = useTranslation();
  const reportQuery = useCardReviewReport(projectId, cardId);
  const runChecks = useRunCardReviewChecks(projectId, cardId);
  const submitVerdict = useSubmitCardVerdict(projectId, cardId);
  const triggerAutoFix = useTriggerCardAutoFix(projectId, cardId);
  const reviewMd = useCardArtifact(projectId, cardId, "review.md");
  const [severityFilter, setSeverityFilter] = useState<ReviewFindingSeverity | "all">("all");
  const [verdictNotes, setVerdictNotes] = useState("");

  const report = reportQuery.data;

  /** What the app itself found has a name in every language; what an agent wrote stays as it is. */
  const findingTitle = ({ id, message }: ReviewFinding) => {
    const level = /^test-(unit|integration|e2e)$/.exec(id)?.[1];
    if (level) {
      return t("cardReview.finding.tests", { level: t(`cardReview.testLevel.${level}`) });
    }
    if (id.startsWith("scan-command-")) {
      return t("cardReview.finding.scan");
    }
    return id.startsWith("scan-gate-") ? t("cardReview.finding.gate", { name: message }) : message;
  };

  const findingsBySeverity = useMemo(() => {
    if (!report) {
      return new Map<ReviewFindingSeverity, number>();
    }
    const counts = new Map<ReviewFindingSeverity, number>();
    for (const severity of SEVERITY_ORDER) {
      counts.set(
        severity,
        report.findings.filter((f) => !f.resolved && f.severity === severity).length,
      );
    }
    return counts;
  }, [report]);

  const filteredFindings = useMemo(() => {
    if (!report) {
      return [];
    }
    return report.findings.filter((f) => {
      if (f.resolved) {
        return false;
      }
      return severityFilter === "all" ? true : f.severity === severityFilter;
    });
  }, [report, severityFilter]);

  const diffsByLayer = useMemo(() => {
    const map = new Map<ArchitecturalLayer, NonNullable<typeof report>["fileDiffs"]>();
    if (!report) {
      return map;
    }
    for (const layer of LAYER_ORDER) {
      map.set(
        layer,
        report.fileDiffs.filter((d) => d.layer === layer),
      );
    }
    return map;
  }, [report]);

  if (reportQuery.isLoading) {
    return <p className="text-sm">{t("state.loading")}</p>;
  }

  if (!report) {
    return <p className="text-sm text-destructive">{t("cardReview.loadError")}</p>;
  }

  const passRateLabel = `${Math.round(report.testPassRate * 100)}%`;
  const canApprove =
    report.testsCollected &&
    report.scanCollected &&
    report.openBlockers === 0 &&
    report.openMajors === 0;

  return (
    <div className="space-y-4" data-testid="card-review-panel">
      <Card>
        <CardHeader>
          <PanelHeader title={t("cardReview.overview.title")} />
        </CardHeader>
        <CardContent className="space-y-3">
          <div className="flex flex-wrap items-center gap-2">
            <StatusPill column={report.gate4Approved ? "done" : "waiting"}>
              {t(`cardReview.verdict.${report.verdict}`)}
            </StatusPill>
            <Badge variant="secondary">
              {t("cardReview.overview.passRate", { rate: passRateLabel })}
            </Badge>
            <Badge variant="outline">
              {t("cardReview.overview.autoFix", {
                current: report.autoFix.iteration,
                max: report.autoFix.maxIterations,
              })}
            </Badge>
          </div>
          <div className="flex flex-wrap gap-2 text-xs text-text-secondary">
            {SEVERITY_ORDER.map((severity) => (
              <span key={severity}>
                {t(`cardReview.severity.${severity}`)}: {findingsBySeverity.get(severity) ?? 0}
              </span>
            ))}
          </div>
          <div className="flex flex-wrap gap-2">
            <Button
              type="button"
              size="sm"
              disabled={runChecks.isPending}
              data-testid="card-review-run-checks"
              onClick={() => void runChecks.mutateAsync()}
            >
              {t("cardReview.actions.runChecks")}
            </Button>
            <Button
              type="button"
              size="sm"
              variant="outline"
              disabled={reviewMd.isFetching}
              data-testid="card-review-refresh-md"
              onClick={() => void reviewMd.refetch()}
            >
              {t("cardReview.actions.refreshMarkdown")}
            </Button>
          </div>
        </CardContent>
      </Card>

      <Tabs defaultValue="findings">
        <TabsList>
          <TabsTrigger value="diffs">{t("cardReview.tabs.diffs")}</TabsTrigger>
          <TabsTrigger value="findings" data-testid="card-review-tab-findings">
            {t("cardReview.tabs.findings")}
          </TabsTrigger>
          <TabsTrigger value="tests">{t("cardReview.tabs.tests")}</TabsTrigger>
          <TabsTrigger value="traceability" data-testid="card-review-tab-traceability">
            {t("cardReview.tabs.traceability")}
          </TabsTrigger>
          <TabsTrigger value="gate4">{t("cardReview.tabs.gate4")}</TabsTrigger>
        </TabsList>

        <TabsContent value="diffs" className="space-y-3">
          {LAYER_ORDER.map((layer) => {
            const rows = diffsByLayer.get(layer) ?? [];
            if (rows.length === 0) {
              return null;
            }
            return (
              <div key={layer} className="space-y-2">
                <h3 className="text-sm font-medium">{t(`cardReview.layer.${layer}`)}</h3>
                {rows.map((diff) => (
                  <details key={diff.path} className="rounded-md border px-3 py-2 text-sm">
                    <summary className="flex cursor-pointer list-none items-center justify-between">
                      <span className="font-mono">{diff.path}</span>
                      <span className="text-text-muted">
                        +{diff.additions} / -{diff.deletions}
                      </span>
                    </summary>
                    <pre className="mt-2 max-h-48 overflow-auto rounded-md bg-muted p-2 text-xs">
                      {diff.diffExcerpt || t("cardReview.diffs.emptyExcerpt")}
                    </pre>
                  </details>
                ))}
              </div>
            );
          })}
        </TabsContent>

        <TabsContent value="findings" className="space-y-3">
          <Select
            value={severityFilter}
            onValueChange={(value) => setSeverityFilter(value as ReviewFindingSeverity | "all")}
          >
            <SelectTrigger className="w-48" aria-label={t("cardReview.findings.filterLabel")}>
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="all">{t("cardReview.findings.filterAll")}</SelectItem>
              {SEVERITY_ORDER.map((severity) => (
                <SelectItem key={severity} value={severity}>
                  {t(`cardReview.severity.${severity}`)}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
          <ul className="space-y-2">
            {filteredFindings.map((finding) => (
              <li key={finding.id} className="rounded-md border px-3 py-2 text-sm">
                <div className="flex flex-wrap items-center gap-2">
                  <Badge variant="destructive">
                    {t(`cardReview.severity.${finding.severity}`)}
                  </Badge>
                  <span>{findingTitle(finding)}</span>
                </div>
                {finding.id.startsWith("scan-command-") ? (
                  <pre className="mt-2 max-h-48 overflow-auto rounded-md bg-muted p-2 text-xs">
                    {finding.message}
                  </pre>
                ) : null}
                {finding.filePath ? (
                  <p className="mt-1 font-mono text-xs text-text-muted">{finding.filePath}</p>
                ) : null}
              </li>
            ))}
            {filteredFindings.length === 0 ? (
              <li className="text-sm text-text-secondary">{t("cardReview.findings.empty")}</li>
            ) : null}
          </ul>
        </TabsContent>

        <TabsContent value="tests" className="space-y-3">
          {report.testResults.map((row) => (
            <Card key={row.level}>
              <CardHeader className="pb-2">
                <CardTitle className="text-sm">{t(`cardReview.testLevel.${row.level}`)}</CardTitle>
              </CardHeader>
              <CardContent className="text-sm text-text-secondary">
                <p>
                  {t(
                    row.passed + row.failed === 0
                      ? "cardReview.tests.noCommand"
                      : row.failed > 0
                        ? "cardReview.tests.failed"
                        : "cardReview.tests.passed",
                  )}
                </p>
                {row.outputExcerpt ? (
                  <pre className="mt-2 max-h-32 overflow-auto rounded-md bg-muted p-2 text-xs">
                    {row.outputExcerpt}
                  </pre>
                ) : null}
              </CardContent>
            </Card>
          ))}
        </TabsContent>

        <TabsContent value="traceability">
          <ScrollArea className="h-64 rounded-md border">
            <table className="w-full text-left text-sm">
              <thead className="border-b bg-muted/50">
                <tr>
                  <th className="p-2">{t("cardReview.traceability.criterion")}</th>
                  <th className="p-2">{t("cardReview.traceability.testCase")}</th>
                  <th className="p-2">{t("cardReview.traceability.task")}</th>
                  <th className="p-2">{t("cardReview.traceability.finding")}</th>
                </tr>
              </thead>
              <tbody>
                {report.traceability.map((row) => (
                  <tr key={row.criterionId} className="border-b">
                    <td className="p-2 font-mono">{row.criterionId}</td>
                    <td className="p-2 font-mono">{row.testCaseId ?? "—"}</td>
                    <td className="p-2 font-mono">{row.taskId ?? "—"}</td>
                    <td className="p-2 font-mono">{row.findingId ?? "—"}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </ScrollArea>
        </TabsContent>

        <TabsContent value="gate4" className="space-y-3">
          <p className="text-sm text-text-secondary">{t("cardReview.gate4.description")}</p>
          {report.openBlockers > 0 || report.openMajors > 0 ? (
            <Button
              type="button"
              size="sm"
              variant="secondary"
              disabled={
                triggerAutoFix.isPending || report.autoFix.iteration >= report.autoFix.maxIterations
              }
              onClick={() => triggerAutoFix.mutate()}
            >
              {t("cardReview.actions.triggerAutoFix")}
            </Button>
          ) : null}
          <Textarea
            value={verdictNotes}
            onChange={(event) => setVerdictNotes(event.target.value)}
            placeholder={t("cardReview.gate4.notesPlaceholder")}
            aria-label={t("cardReview.gate4.notesLabel")}
          />
          <div className="flex flex-wrap gap-2">
            <Button
              type="button"
              size="sm"
              disabled={!canApprove || submitVerdict.isPending}
              data-testid="card-review-approve-verdict"
              onClick={() =>
                void submitVerdict.mutateAsync({ verdict: "approved", notes: verdictNotes })
              }
            >
              {t("cardReview.actions.approveGate4")}
            </Button>
            <Button
              type="button"
              size="sm"
              variant="outline"
              disabled={submitVerdict.isPending}
              onClick={() =>
                void submitVerdict.mutateAsync({
                  verdict: "changes_requested",
                  notes: verdictNotes,
                })
              }
            >
              {t("cardReview.actions.requestChanges")}
            </Button>
          </div>
        </TabsContent>
      </Tabs>

      {report.hasReviewMarkdown && reviewMd.data?.content ? (
        <Card>
          <CardHeader>
            <CardTitle className="text-sm">{t("cardReview.markdown.title")}</CardTitle>
          </CardHeader>
          <CardContent>
            <pre className="max-h-48 overflow-auto whitespace-pre-wrap text-xs">
              {reviewMd.data.content}
            </pre>
          </CardContent>
        </Card>
      ) : null}
    </div>
  );
}
