import type { CheckCategory } from "@/domain/doctor/checkCategory";
import type { CheckSeverity } from "@/domain/doctor/checkSeverity";

/** A single environment or project diagnostic check. */
export interface DoctorCheck {
  id: string;
  category: CheckCategory;
  severity: CheckSeverity;
  titleKey: string;
  detail?: string;
  subtitle?: string;
  remediationKey?: string;
}
