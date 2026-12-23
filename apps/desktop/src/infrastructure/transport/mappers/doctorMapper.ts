import type { DoctorReport } from "@/domain/doctor/doctorReport";
import type { DoctorReportDto } from "@/infrastructure/generated/bindings";

export function mapDoctorReport(dto: DoctorReportDto): DoctorReport {
  return {
    projectId: dto.project_id ?? undefined,
    overallStatus: dto.overall_status,
    passCount: dto.pass_count,
    warnCount: dto.warn_count,
    failCount: dto.fail_count,
    checks: dto.checks.map((check) => ({
      id: check.id,
      category: check.category,
      severity: check.severity,
      titleKey: check.title_key,
      detail: check.detail ?? undefined,
      subtitle: check.subtitle ?? undefined,
      remediationKey: check.remediation_key ?? undefined,
    })),
    checkedAtEpochMs: dto.checked_at_epoch_ms ?? 0,
  };
}
