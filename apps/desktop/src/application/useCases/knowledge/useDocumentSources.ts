import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { knowledgeQueryKeys } from "@/application/useCases/knowledge/knowledgeQueryKeys";

const SOON_MS = 2_000;

/** The chosen documents. Looks again while some of them are being read. */
export function useDocumentSources(projectId: string | null) {
  const { knowledge } = useGateways();
  return useQuery({
    queryKey: [...knowledgeQueryKeys.documents(projectId), knowledge.kind],
    enabled: projectId !== null,
    queryFn: () => knowledge.documentSources(projectId as string),
    refetchInterval: ({ state: { data } }) =>
      data?.sources.some((own) => own.waiting > 0) ? SOON_MS : false,
  });
}
