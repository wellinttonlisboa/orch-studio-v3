import type { DoctorCheck } from "@/domain/doctor/doctorCheck";
import { waitingChecks } from "@/domain/doctor/healthFacts";

/** How many Doctor findings still wait: each fail or warn, the same count as the Inbox. */
export function healthIssuesOf(checks: DoctorCheck[]): number {
  return waitingChecks(checks).length;
}
