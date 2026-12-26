import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useProjectsHub() {
  const { project } = useGateways();
  return useQuery({
    queryKey: ["projects", "hub", project.kind],
    queryFn: () => project.listProjectsHub(),
  });
}
