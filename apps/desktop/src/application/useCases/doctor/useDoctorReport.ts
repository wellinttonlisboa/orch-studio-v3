import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";

export function useDoctorReport(projectId?: string | null) {
  const { doctor } = useGateways();
  return useQuery({
    queryKey: ["doctor-report", doctor.kind, projectId ?? "global"],
    queryFn: () => doctor.runDoctor(projectId ?? undefined),
  });
}
