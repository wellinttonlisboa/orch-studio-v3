import type { TransportKind } from "@/application/ports/systemGateway";
import type { CheckRemedy } from "@/domain/doctor/checkRemedy";
import type { DoctorReport } from "@/domain/doctor/doctorReport";

/** Port for environment and project doctor diagnostics. */
export interface DoctorGateway {
  readonly kind: TransportKind;
  /** Checks a project and this computer or, with null, only this computer. */
  runDoctor(projectId: string | null): Promise<DoctorReport>;
  /** The same, looking for the agents again. */
  checkAgain(projectId: string | null): Promise<DoctorReport>;
  /** Does what the app can solve alone. Nothing that exists is changed. */
  repairProject(projectId: string, remedy: CheckRemedy): Promise<void>;
}
