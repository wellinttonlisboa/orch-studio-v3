import type { DoctorCheck } from "@/domain/doctor/doctorCheck";
import type { DoctorHealthStatus } from "@/domain/doctor/doctorHealthStatus";

/** Full doctor diagnostics result. */
export interface DoctorReport {
  projectId?: string;
  overallStatus: DoctorHealthStatus;
  passCount: number;
  warnCount: number;
  failCount: number;
  checks: DoctorCheck[];
  checkedAtEpochMs: number;
}
