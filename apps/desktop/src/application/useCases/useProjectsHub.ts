import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";

export function useProjectsHub() {
  const { project } = useGateways();
  return useQuery({
    queryKey: ["projects", "hub", project.kind],
    queryFn: () => project.listProjectsHub(),
  });
}
