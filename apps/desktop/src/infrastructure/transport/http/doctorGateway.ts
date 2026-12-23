import type { DoctorGateway } from "@/application/ports/doctorGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { DoctorReportDto } from "@/infrastructure/generated/bindings";
import { apiUrl, getJson, resolveApiBaseUrl } from "@/infrastructure/transport/http/client";
import { mapDoctorReport } from "@/infrastructure/transport/mappers/doctorMapper";

export function createHttpDoctorGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): DoctorGateway {
  return {
    kind,
    async runDoctor(projectId) {
      const path = projectId
        ? `/api/v3/projects/${encodeURIComponent(projectId)}/doctor`
        : "/api/v3/doctor";
      const dto = await getJson<DoctorReportDto>(apiUrl(path, baseUrl));
      return mapDoctorReport(dto);
    },
  };
}
