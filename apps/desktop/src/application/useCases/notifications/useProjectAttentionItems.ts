import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useProjectAttentionItems(projectId: string | null) {
  const { notifications } = useGateways();
  return useQuery({
    queryKey: ["project-attention", projectId, notifications.kind],
    enabled: Boolean(projectId),
    queryFn: () => notifications.listProjectAttentionItems(projectId as string),
    refetchInterval: 30_000,
    // Who looks at something else is who has to be told.
    refetchIntervalInBackground: true,
  });
}
