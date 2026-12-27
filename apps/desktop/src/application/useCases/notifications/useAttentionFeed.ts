import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** What needs the person in every project. */
export function useAttentionFeed() {
  const { notifications } = useGateways();
  return useQuery({
    queryKey: ["attention", notifications.kind],
    queryFn: () => notifications.listAttentionFeed(),
    refetchInterval: 30_000,
    // Who looks at something else is who has to be told.
    refetchIntervalInBackground: true,
  });
}
