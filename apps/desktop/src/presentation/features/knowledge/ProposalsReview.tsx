import { useTranslation } from "react-i18next";
import { useDecideProposals } from "@/application/useCases/knowledge/useDecideProposals";
import { useMemoryProposals } from "@/application/useCases/knowledge/useMemoryProposals";
import { Button } from "@/presentation/components/ui/button";
import { ProposalRow } from "@/presentation/features/knowledge/ProposalRow";

/** What agents learned and nobody kept yet. */
export function ProposalsReview({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const proposals = useMemoryProposals(projectId).data ?? [];
  const decide = useDecideProposals(projectId);
  // A person looks at each one that says the opposite of a memory.
  const agreeing = proposals.filter((own) => own.replaces === null);
  if (proposals.length === 0) {
    return null;
  }
  return (
    <section
      className="space-y-2"
      aria-label={t("knowledge.proposals.title")}
      data-testid="knowledge-proposals"
    >
      <header className="flex min-h-8 flex-wrap items-center gap-x-2.5">
        <h3 className="text-sm font-semibold">{t("knowledge.proposals.title")}</h3>
        <span className="text-[13px] text-text-secondary">{t("knowledge.proposals.text")}</span>
        {agreeing.length > 1 ? (
          <Button
            size="sm"
            variant="ghost"
            className="ml-auto"
            disabled={decide.isPending}
            onClick={() => decide.mutate({ type: "keep", ids: agreeing.map((own) => own.id) })}
          >
            {t("knowledge.proposals.keepAll", { count: agreeing.length })}
          </Button>
        ) : null}
      </header>
      <ul className="divide-y divide-border-hairline overflow-hidden rounded-xl border border-status-amber/40 bg-surface-elevated">
        {proposals.map((own) => (
          <li key={own.id}>
            <ProposalRow
              projectId={projectId}
              proposal={own}
              withPlace
              actions={
                <>
                  <Button
                    size="sm"
                    variant="ghost"
                    disabled={decide.isPending}
                    onClick={() => decide.mutate({ type: "discard", ids: [own.id] })}
                  >
                    {t(
                      own.replaces ? "knowledge.proposals.keepOld" : "knowledge.proposals.discard",
                    )}
                  </Button>
                  <Button
                    size="sm"
                    variant="outline"
                    disabled={decide.isPending}
                    onClick={() => decide.mutate({ type: "keep", ids: [own.id] })}
                  >
                    {t(own.replaces ? "knowledge.proposals.replace" : "knowledge.memory.keep")}
                  </Button>
                </>
              }
            />
          </li>
        ))}
      </ul>
    </section>
  );
}
