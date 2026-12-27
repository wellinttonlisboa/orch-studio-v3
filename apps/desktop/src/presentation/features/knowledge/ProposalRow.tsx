import { Pencil } from "lucide-react";
import { type ReactNode, useState } from "react";
import { useTranslation } from "react-i18next";
import { useDecideProposals } from "@/application/useCases/knowledge/useDecideProposals";
import type { MemoryProposal } from "@/domain/knowledge/memoryProposal";
import { Button } from "@/presentation/components/ui/button";
import { KindLabel } from "@/presentation/features/knowledge/KindLabel";
import { MemoryDialog } from "@/presentation/features/knowledge/MemoryDialog";

type ProposalRowProps = {
  projectId: string;
  proposal: MemoryProposal;
  /** Before it, to pick it. */
  mark?: ReactNode;
  /** Whether it says where the agent learned it. */
  withPlace?: boolean;
  actions?: ReactNode;
};

/** Something that an agent learned, for a person to read, correct, and decide. */
export function ProposalRow({
  projectId,
  proposal,
  mark,
  withPlace = false,
  actions,
}: ProposalRowProps) {
  const { t } = useTranslation();
  const decide = useDecideProposals(projectId);
  const [editing, setEditing] = useState(false);
  const { id, kind, text, origin, replaces } = proposal;
  return (
    <div
      className="flex flex-wrap items-start gap-x-3 gap-y-2 px-3.5 py-2.5"
      data-testid={`proposal-${id}`}
    >
      {mark}
      <KindLabel piece={{ source: "memory", kind }} className="w-20 shrink-0 leading-5" />
      <div className="min-w-52 flex-1 space-y-0.5">
        <p className="text-sm break-words">{text}</p>
        {replaces ? (
          <p className="text-[13px] text-status-amber">
            {t("knowledge.proposals.replaces", { text: replaces.text })}
          </p>
        ) : null}
        {withPlace ? (
          <p className="text-[13px] text-text-secondary">
            {origin.title === null
              ? t(`knowledge.memory.gone.${origin.ownerKind}`)
              : t(`knowledge.proposals.from.${origin.ownerKind}`, { title: origin.title })}
          </p>
        ) : null}
      </div>
      <div className="ml-auto flex items-center gap-1.5">
        <Button
          size="icon-xs"
          variant="ghost"
          aria-label={t("knowledge.proposals.correct", { text })}
          disabled={decide.isPending}
          onClick={() => setEditing(true)}
        >
          <Pencil aria-hidden />
        </Button>
        {actions}
      </div>
      {editing ? (
        <MemoryDialog
          title={t("knowledge.memory.edit")}
          memory={{ kind, text }}
          saving={decide.isPending}
          onSave={(words) =>
            decide.mutate({ type: "correct", id, words }, { onSuccess: () => setEditing(false) })
          }
          onClose={() => setEditing(false)}
        />
      ) : null}
    </div>
  );
}
