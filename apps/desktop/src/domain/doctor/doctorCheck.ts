import type { CheckCategory } from "@/domain/doctor/checkCategory";
import type { CheckRemedy } from "@/domain/doctor/checkRemedy";
import type { CheckSeverity } from "@/domain/doctor/checkSeverity";

/** A single environment or project diagnostic check. */
export interface DoctorCheck {
  id: string;
  category: CheckCategory;
  severity: CheckSeverity;
  /** What was found, as a path, a branch, a version, or a line. */
  detail?: string;
  subtitle?: string;
  remedy?: CheckRemedy;
}
