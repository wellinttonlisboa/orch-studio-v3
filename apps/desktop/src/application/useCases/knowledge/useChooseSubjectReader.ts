import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { knowledgeQueryKeys } from "@/application/useCases/knowledge/knowledgeQueryKeys";
import { settingsQueryKeys } from "@/application/useCases/settings/settingsQueryKeys";
import { vaultQueryKeys } from "@/application/useCases/vault/vaultQueryKeys";
import { isService, SERVICES, type SubjectReader } from "@/domain/knowledge/subjectReading";

type Choosing = {
  reader: SubjectReader;
  /** Key of the person for a service. Null keeps the one that is there. */
  key: string | null;
  /** The CLI, when it is one. */
  cli: string | null;
};

/** Picks who reads subjects, with what it needs: a key in the vault, or the model. */
export function useChooseSubjectReader(projectId: string | null) {
  const { knowledge, vault } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    meta: { announceFailure: true },
    mutationFn: async ({ reader, key, cli }: Choosing) => {
      if (isService(reader) && key !== null) {
        const { name, keyName } = SERVICES[reader];
        await vault.upsertSecret({
          scope: "global",
          projectId: null,
          key: keyName,
          label: name,
          description: null,
          allowedAgentProfileSlugs: [],
          value: key,
        });
      }
      const { own } = await knowledge.memorySettings(projectId);
      await knowledge.saveMemorySettings(projectId, {
        ...own,
        subjects: reader,
        subjectsCli: cli,
      });
      if (reader === "computer") {
        await knowledge.fetchModel();
      }
    },
    onSettled: () =>
      Promise.all(
        [
          knowledgeQueryKeys.settings,
          knowledgeQueryKeys.reading,
          settingsQueryKeys.projectOverrides,
          vaultQueryKeys.all,
        ].map((queryKey) => queryClient.invalidateQueries({ queryKey })),
      ),
  });
}
