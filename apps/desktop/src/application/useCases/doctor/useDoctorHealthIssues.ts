import { useQueries } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { doctorReportQueryKey } from "@/application/useCases/doctor/doctorReportQueryKey";
import { healthIssuesOf } from "@/domain/doctor/healthIssuesOf";

/** Doctor fail and warn counts of the given projects, from the same reports as the Inbox. */
export function useDoctorHealthIssues(projectIds: string[]) {
  const { doctor } = useGateways();
  const reports = useQueries({
    queries: projectIds.map((projectId) => ({
      queryKey: doctorReportQueryKey(projectId),
      queryFn: () => doctor.runDoctor(projectId),
    })),
  });
  return (projectId: string): number | null => {
    const index = projectIds.indexOf(projectId);
    const report = index >= 0 ? reports[index] : undefined;
    if (!report?.data) {
      return null;
    }
    return healthIssuesOf(report.data.checks);
  };
}
