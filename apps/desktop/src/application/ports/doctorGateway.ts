import type { TransportKind } from "@/application/ports/systemGateway";
import type { DoctorReport } from "@/domain/doctor/doctorReport";

/** Port for environment and project doctor diagnostics. */
export interface DoctorGateway {
  readonly kind: TransportKind;
  runDoctor(projectId?: string): Promise<DoctorReport>;
  rerunProjectDoctor(projectId: string): Promise<DoctorReport>;
}
