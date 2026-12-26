import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Loads a cached support bundle snapshot for the Settings observability panel. */
export function useSupportBundlePreview() {
  const { supportBundle } = useGateways();
  return useQuery({
    queryKey: ["supportBundle", "preview", supportBundle.kind],
    queryFn: () => supportBundle.fetchSupportBundle(),
    staleTime: 60_000,
  });
}
