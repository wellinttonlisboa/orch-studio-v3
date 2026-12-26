import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";

export function useLabelGroups(projectId: string | null) {
  const { labelGroups } = useGateways();
  return useQuery({
    queryKey: ["labelGroups", projectId, labelGroups.kind],
    queryFn: () => labelGroups.listLabelGroups(projectId),
  });
}
