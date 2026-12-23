import { createFileRoute } from "@tanstack/react-router";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { useDoctorReport } from "@/application/useCases/doctor/useDoctorReport";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import type { CheckCategory } from "@/domain/doctor/checkCategory";
import { Alert, AlertDescription, AlertTitle } from "@/presentation/components/ui/alert";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Card } from "@/presentation/components/ui/card";
import { PanelHeader } from "@/presentation/components/ui/panel-header";
import { Progress } from "@/presentation/components/ui/progress";
import { Separator } from "@/presentation/components/ui/separator";

export const Route = createFileRoute("/doctor")({
  component: DoctorPage,
});

const categoryOrder: CheckCategory[] = ["environment", "toolchain", "git", "workspace", "agents"];

function DoctorPage() {
  const { t } = useTranslation();
  const { activeProjectId } = useActiveProject();
  const reportQuery = useDoctorReport(activeProjectId);
  const report = reportQuery.data;

  const healthVariant = report?.overallStatus === "unhealthy" ? "destructive" : "default";

  return (
    <section className="mx-auto max-w-6xl space-y-6">
      <PanelHeader
        title={t("doctor.section.title")}
        description={t("doctor.section.subtitle")}
        actions={
          <Button
            variant="outline"
            size="sm"
            animatedIcon="refresh"
            disabled={reportQuery.isFetching}
            onClick={() => void reportQuery.refetch()}
            aria-label={t("doctor.rerun")}
          >
            {t("doctor.rerun")}
          </Button>
        }
      />
      {reportQuery.isLoading ? (
        <p className="text-sm text-muted-foreground">{t("state.loading")}</p>
      ) : null}
      {reportQuery.isError ? <p className="text-sm text-destructive">{t("state.error")}</p> : null}
      {report ? (
        <>
          <Alert variant={healthVariant}>
            <AlertTitle>{t(`doctor.health.${report.overallStatus}`)}</AlertTitle>
            <AlertDescription>
              {t("doctor.summary", {
                pass: report.passCount,
                warn: report.warnCount,
                fail: report.failCount,
              })}
            </AlertDescription>
          </Alert>
          <div className="grid gap-3 sm:grid-cols-3">
            <StatCard label={t("doctor.count.pass")} value={report.passCount} />
            <StatCard label={t("doctor.count.warn")} value={report.warnCount} />
            <StatCard label={t("doctor.count.fail")} value={report.failCount} />
          </div>
          <Progress
            value={report.checks.length === 0 ? 0 : (report.passCount / report.checks.length) * 100}
            aria-label={t("doctor.progress")}
          />
          <div className="space-y-6">
            {categoryOrder.map((category) => {
              const checks = report.checks.filter((c) => c.category === category);
              if (checks.length === 0) {
                return null;
              }
              return (
                <CategoryBlock key={category} title={t(`doctor.category.${category}`)}>
                  <ul className="space-y-2">
                    {checks.map((check) => (
                      <li
                        key={check.id}
                        className="flex flex-wrap items-start justify-between gap-2 text-sm"
                      >
                        <div className="min-w-0 space-y-1">
                          <p className="font-medium">
                            {t(check.titleKey, { detail: check.detail ?? "" })}
                          </p>
                          {check.subtitle ? (
                            <p className="text-xs text-muted-foreground">{check.subtitle}</p>
                          ) : null}
                          {check.remediationKey ? (
                            <p className="text-xs text-muted-foreground">
                              {t(check.remediationKey)}
                            </p>
                          ) : null}
                        </div>
                        <Badge
                          variant={
                            check.severity === "pass"
                              ? "default"
                              : check.severity === "warn"
                                ? "secondary"
                                : "destructive"
                          }
                          className="normal-case"
                        >
                          {t(`doctor.severity.${check.severity}`)}
                        </Badge>
                      </li>
                    ))}
                  </ul>
                </CategoryBlock>
              );
            })}
          </div>
        </>
      ) : null}
    </section>
  );
}

function StatCard({ label, value }: { label: string; value: number }) {
  return (
    <Card className="gap-4 border-border/50 bg-card px-4 py-4 shadow-sm">
      <p className="text-xs text-muted-foreground">{label}</p>
      <p className="text-2xl font-semibold tabular-nums">{value}</p>
    </Card>
  );
}

function CategoryBlock({ title, children }: { title: string; children: ReactNode }) {
  return (
    <Card className="gap-3 border-border bg-card/80 px-4 py-4 shadow-xs">
      <h3 className="text-sm font-semibold">{title}</h3>
      <Separator />
      {children}
    </Card>
  );
}
