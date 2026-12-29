import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { doctorReportQueryKey } from "@/application/useCases/doctor/doctorReportQueryKey";

/** Health of a project and of this computer or, with null, only of this computer. */
export function useDoctorReport(projectId: string | null) {
  const { doctor } = useGateways();
  return useQuery({
    queryKey: doctorReportQueryKey(projectId),
    queryFn: () => doctor.runDoctor(projectId),
  });
}
