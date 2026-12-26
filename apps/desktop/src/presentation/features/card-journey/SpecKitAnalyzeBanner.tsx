import { useTranslation } from "react-i18next";
import {
  useAnalyzeSpecKit,
  useSpecKitAnalyzeReport,
} from "@/application/useCases/specKit/useAnalyzeSpecKit";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { StatusPill } from "@/presentation/components/ui/status-pill";

type SpecKitAnalyzeBannerProps = {
  projectId: string;
  cardId: string;
};

export function SpecKitAnalyzeBanner({ projectId, cardId }: SpecKitAnalyzeBannerProps) {
  const { t } = useTranslation();
  const analyze = useAnalyzeSpecKit(projectId, cardId);
  const reportQuery = useSpecKitAnalyzeReport(projectId, cardId);
  const report = reportQuery.data;

  return (
    <section className="space-y-2 rounded-md border border-border-hairline bg-surface-2 p-3">
      <div className="flex flex-wrap items-center gap-2">
        <span className="text-sm font-medium">{t("specKit.analyze.title")}</span>
        {report ? (
          <StatusPill status={report.passed ? "done" : "with_you"}>
            {report.passed ? t("specKit.analyze.passed") : t("specKit.analyze.failed")}
          </StatusPill>
        ) : (
          <Badge variant="outline">{t("specKit.analyze.notRun")}</Badge>
        )}
        <Button
          type="button"
          size="sm"
          variant="secondary"
          disabled={analyze.isPending}
          data-testid="spec-kit-analyze-run"
          onClick={() => void analyze.mutateAsync()}
        >
          {t("specKit.analyze.run")}
        </Button>
      </div>
      {report ? (
        <ul className="space-y-1 text-xs" data-testid="spec-kit-analyze-findings">
          {report.unresolvedClarifications > 0 ? (
            <li className="text-amber-400 tabular-nums">
              {t("specKit.analyze.clarifications", {
                count: report.unresolvedClarifications,
              })}
            </li>
          ) : null}
          {report.findings.map((finding) => (
            <li key={`${finding.code}-${finding.message}`} className="text-text-secondary">
              <span className="font-mono text-[10px] uppercase">{finding.severity}</span>{" "}
              <span className="font-mono">{finding.code}</span> — {finding.message}
            </li>
          ))}
          {report.findings.length === 0 && report.passed ? (
            <li className="text-text-muted">{t("specKit.analyze.noFindings")}</li>
          ) : null}
        </ul>
      ) : null}
    </section>
  );
}
