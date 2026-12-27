import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Files and folders anywhere in a project. Without words it does not look. */
export function useFindProjectFiles(projectId: string, words: string | null) {
  const { projectFiles } = useGateways();
  return useQuery({
    queryKey: ["project-files-found", projectId, words],
    enabled: words !== null,
    queryFn: () => projectFiles.findProjectFiles(projectId, words ?? ""),
    staleTime: 10_000,
    placeholderData: keepPreviousData,
  });
}
