import type { DoctorGateway } from "@/application/ports/doctorGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { DoctorReportDto, RepairProjectBody } from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  getJson,
  postJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import { mapDoctorReport } from "@/infrastructure/transport/mappers/doctorMapper";

export function createHttpDoctorGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): DoctorGateway {
  const url = (projectId: string | null) => {
    const path =
      projectId === null ? "/api/doctor" : `/api/projects/${encodeURIComponent(projectId)}/doctor`;
    return apiUrl(path, baseUrl);
  };
  return {
    kind,
    async runDoctor(projectId) {
      return mapDoctorReport(await getJson<DoctorReportDto>(url(projectId)));
    },
    async checkAgain(projectId) {
      return mapDoctorReport(await postJson<DoctorReportDto>(url(projectId), {}));
    },
    async repairProject(projectId, remedy) {
      const body: RepairProjectBody = { remedy };
      await postJson<void>(`${url(projectId)}/repairs`, body);
    },
  };
}
