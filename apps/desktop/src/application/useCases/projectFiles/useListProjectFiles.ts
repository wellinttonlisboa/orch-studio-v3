import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { ListProjectFilesOptions } from "@/application/ports/projectFilesGateway";

export function useListProjectFiles(
  projectId: string | null,
  options: ListProjectFilesOptions = {},
) {
  const { projectFiles } = useGateways();
  const rootRelative = options.rootRelative ?? "";
  const search = options.search ?? "";
  return useQuery({
    queryKey: ["project-files", projectId, rootRelative, search, projectFiles.kind],
    enabled: Boolean(projectId),
    queryFn: () =>
      projectFiles.listProjectFiles(projectId as string, {
        rootRelative: rootRelative || undefined,
        search: search || undefined,
      }),
  });
}
