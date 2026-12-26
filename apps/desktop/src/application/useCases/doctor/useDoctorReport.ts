import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

type UseDoctorReportOptions = {
  enabled?: boolean;
};

export function useDoctorReport(projectId?: string | null, options?: UseDoctorReportOptions) {
  const { doctor } = useGateways();
  const enabled = options?.enabled ?? true;
  return useQuery({
    queryKey: ["doctor-report", doctor.kind, projectId ?? "global"],
    queryFn: () => doctor.runDoctor(projectId ?? undefined),
    enabled: enabled && (projectId ? Boolean(projectId) : true),
  });
}
