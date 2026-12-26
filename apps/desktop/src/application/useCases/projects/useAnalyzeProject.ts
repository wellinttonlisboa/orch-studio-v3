import { useMutation } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useAnalyzeProject() {
  const { project } = useGateways();
  return useMutation({
    mutationFn: (path: string) => project.analyzeProject(path),
  });
}
