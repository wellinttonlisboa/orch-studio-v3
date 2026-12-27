import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** When a schedule would run, while the person writes it. */
export function useSchedulePreview(schedule: string) {
  const { automations } = useGateways();
  return useQuery({
    queryKey: ["automations", "schedulePreview", schedule],
    queryFn: () => automations.previewSchedule(schedule),
    enabled: schedule !== "",
    retry: false,
  });
}
