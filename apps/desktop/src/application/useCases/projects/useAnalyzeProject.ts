import { useMutation } from "@tanstack/react-query";
import { useGateways } from "@/app/composition";

export function useAnalyzeProject() {
  const { project } = useGateways();
  return useMutation({
    mutationFn: (path: string) => project.analyzeProject(path),
  });
}
