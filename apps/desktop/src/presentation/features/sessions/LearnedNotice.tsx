import { Brain } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useDecideProposals } from "@/application/useCases/knowledge/useDecideProposals";
import { isNearlyFull } from "@/domain/agentRun/contextWindow";
import type { MemoryProposal } from "@/domain/knowledge/memoryProposal";
import { Button } from "@/presentation/components/ui/button";
import { Checkbox } from "@/presentation/components/ui/checkbox";
import { ProposalRow } from "@/presentation/features/knowledge/ProposalRow";
import type { ConversationContext } from "@/presentation/features/sessions/conversationContext";

type LearnedNoticeProps = {
  projectId: string;
  proposals: MemoryProposal[];
  context: ConversationContext | null;
  /** They stay in the page of the memory. */
  onLater: () => void;
};

/** What the conversation taught, to keep before its agent forgets. */
export function LearnedNotice({ projectId, proposals, context, onLater }: LearnedNoticeProps) {
  const { t } = useTranslation();
  const decide = useDecideProposals(projectId);
  // One that takes the place of a memory is only kept when a person says so.
  const [changed, setChanged] = useState<Record<string, boolean>>({});
  const isPicked = (own: MemoryProposal) => changed[own.id] ?? own.replaces === null;
  const picked = proposals.filter(isPicked).map((own) => own.id);
  const keep = { type: "keep", ids: picked } as const;
  const nearly = context !== null && isNearlyFull(context.now);
  const sumUp = nearly && context.ready ? context.sumUp : null;
  const ready = picked.length > 0 && !decide.isPending;
  return (
    <section
      className="flex max-h-[45vh] flex-col overflow-hidden rounded-xl border border-status-amber/40 bg-surface-elevated"
      aria-label={t("sessions.learned.title")}
      data-testid="sessions-learned"
    >
      <header className="flex items-start gap-2.5 border-b border-border-hairline px-3.5 py-2.5">
        <Brain className="mt-0.5 size-4 shrink-0 text-status-amber" aria-hidden />
        <div>
          <p className="text-sm font-semibold">
            {t(nearly ? "sessions.learned.nearlyTitle" : "sessions.learned.title")}
          </p>
          <p className="text-[13px] text-text-secondary">{t("sessions.learned.text")}</p>
        </div>
      </header>
      <ul className="min-h-0 divide-y divide-border-hairline overflow-y-auto">
        {proposals.map((own) => (
          <li key={own.id}>
            <ProposalRow
              projectId={projectId}
              proposal={own}
              mark={
                <Checkbox
                  className="mt-0.5"
                  aria-label={t("sessions.learned.pick", { text: own.text })}
                  checked={isPicked(own)}
                  onCheckedChange={(next) => setChanged({ ...changed, [own.id]: next === true })}
                />
              }
            />
          </li>
        ))}
      </ul>
      <footer className="flex flex-wrap items-center gap-2 border-t border-border-hairline px-3.5 py-2.5">
        {sumUp ? (
          <Button
            size="sm"
            disabled={!ready}
            onClick={() => decide.mutate(keep, { onSuccess: sumUp })}
          >
            {t("sessions.learned.keepAndSumUp", { count: picked.length })}
          </Button>
        ) : null}
        <Button
          size="sm"
          variant={sumUp ? "outline" : "default"}
          disabled={!ready}
          onClick={() => decide.mutate(keep)}
        >
          {sumUp
            ? t("sessions.learned.onlyKeep")
            : t("sessions.learned.keep", { count: picked.length })}
        </Button>
        <Button size="sm" variant="ghost" className="ml-auto" onClick={onLater}>
          {t("sessions.learned.later")}
        </Button>
      </footer>
    </section>
  );
}
