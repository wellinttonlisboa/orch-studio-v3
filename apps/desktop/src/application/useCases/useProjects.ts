import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useProjects() {
  const { project } = useGateways();
  return useQuery({
    queryKey: ["projects", project.kind],
    queryFn: () => project.listProjects(),
  });
}
