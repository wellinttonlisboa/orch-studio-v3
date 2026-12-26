import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useLabelGroups(projectId: string | null) {
  const { labelGroups } = useGateways();
  return useQuery({
    queryKey: ["labelGroups", projectId, labelGroups.kind],
    queryFn: () => labelGroups.listLabelGroups(projectId),
  });
}
