import type { DoctorGateway } from "@/application/ports/doctorGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import { commands } from "@/infrastructure/generated/bindings";
import { mapDoctorReport } from "@/infrastructure/transport/mappers/doctorMapper";

export function createTauriDoctorGateway(kind: TransportKind): DoctorGateway {
  return {
    kind,
    async runDoctor(projectId) {
      const dto = projectId
        ? await commands.runProjectDoctor(projectId)
        : await commands.runDoctor();
      return mapDoctorReport(dto);
    },
  };
}
