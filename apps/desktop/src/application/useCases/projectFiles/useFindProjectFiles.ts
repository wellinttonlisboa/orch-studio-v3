import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Files and folders where a conversation works, or in the project. Without words it does not look. */
export function useFindProjectFiles(projectId: string, words: string | null, sessionId?: string) {
  const { projectFiles } = useGateways();
  return useQuery({
    queryKey: ["project-files-found", projectId, words, sessionId ?? null],
    enabled: words !== null,
    queryFn: () => projectFiles.findProjectFiles(projectId, words ?? "", sessionId),
    staleTime: 10_000,
    placeholderData: keepPreviousData,
  });
}
