import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

export function useReadProjectFile(projectId: string | null, relativePath: string | null) {
  const { projectFiles } = useGateways();
  return useQuery({
    queryKey: ["project-file-preview", projectId, relativePath, projectFiles.kind],
    enabled: Boolean(projectId && relativePath && !relativePath.endsWith("/")),
    queryFn: () => projectFiles.readProjectFile(projectId as string, relativePath as string),
  });
}
