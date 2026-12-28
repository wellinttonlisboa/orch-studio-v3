import { useNavigate } from "@tanstack/react-router";
import { Search } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useMemories } from "@/application/useCases/knowledge/useMemories";
import { useSaveMemory } from "@/application/useCases/knowledge/useSaveMemory";
import type { KnownPiece } from "@/domain/knowledge/knownPiece";
import {
  comesFrom,
  MEMORY_ORIGINS,
  type Memory,
  type MemoryOriginFilter,
  NEW_MEMORY,
} from "@/domain/knowledge/memory";
import { Input } from "@/presentation/components/ui/input";
import { Segmented } from "@/presentation/components/ui/segmented";
import { FoundKnowledge } from "@/presentation/features/knowledge/FoundKnowledge";
import { MemoryDetail } from "@/presentation/features/knowledge/MemoryDetail";
import { MemoryDialog } from "@/presentation/features/knowledge/MemoryDialog";
import { MemoryRow } from "@/presentation/features/knowledge/MemoryRow";
import { NoMemories } from "@/presentation/features/knowledge/NoMemories";
import { ProposalsReview } from "@/presentation/features/knowledge/ProposalsReview";
import { SubjectReadingSection } from "@/presentation/features/knowledge/SubjectReadingSection";
import { UnansweredSearches } from "@/presentation/features/knowledge/UnansweredSearches";
import { useSettledValue } from "@/presentation/hooks/useSettledValue";
import { cn } from "@/presentation/lib/cn";

type MemoryTabProps = {
  projectId: string;
  hasDocuments: boolean;
  /** Whether the form of a new one is open. The button of the page opens it too. */
  writing: boolean;
  onWriting: (open: boolean) => void;
  onDecisions: () => void;
  onDocuments: () => void;
};

/** What the agents of the project know, and a search in all of it. */
export function MemoryTab(props: MemoryTabProps) {
  const { projectId, hasDocuments, writing, onWriting, onDecisions, onDocuments } = props;
  const { t } = useTranslation();
  const { data: memories, isError } = useMemories(projectId);
  const navigate = useNavigate();
  const save = useSaveMemory(projectId);
  const [text, setText] = useState("");
  const [origin, setOrigin] = useState<MemoryOriginFilter>("all");
  const settled = useSettledValue(text).trim();
  const searched = text.trim() === "" ? "" : settled;
  const [pickedId, setPickedId] = useState<string | null>(null);
  const [editing, setEditing] = useState<Memory | null>(null);
  const own = memories?.find((one) => one.id === pickedId) ?? null;
  const picked = searched === "" ? own : null;

  const learned = memories?.some((one) => one.origin !== null) ?? false;
  const shown = memories?.filter((one) => comesFrom(one, origin)) ?? [];

  const closeForm = () => {
    setEditing(null);
    onWriting(false);
  };
  const open = (piece: KnownPiece) => {
    if (piece.source === "decision") {
      onDecisions();
    } else if (piece.source === "card") {
      navigate({ to: "/board/$cardId", params: { cardId: piece.place } });
    } else {
      setPickedId(piece.place);
      setText("");
    }
  };

  return (
    <div className={cn("grid items-start gap-4", picked && "lg:grid-cols-[minmax(0,1fr)_340px]")}>
      <div className="min-w-0 space-y-4">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="relative w-full max-w-md">
            <Search
              className="pointer-events-none absolute top-1/2 left-3 size-3.5 -translate-y-1/2 text-text-secondary"
              aria-hidden
            />
            <Input
              className="pl-8"
              aria-label={t("knowledge.search.label")}
              placeholder={t("knowledge.search.label")}
              value={text}
              onChange={(event) => setText(event.target.value)}
              data-testid="knowledge-search"
            />
          </div>
          {learned && searched === "" ? (
            <Segmented<MemoryOriginFilter>
              label={t("knowledge.origin")}
              value={origin}
              onChange={setOrigin}
              options={MEMORY_ORIGINS.map((value) => ({
                value,
                label: t(`knowledge.origin.${value}`),
              }))}
              data-testid="memory-origin"
            />
          ) : null}
        </div>
        {searched === "" ? (
          <>
            <SubjectReadingSection
              projectId={projectId}
              hasKnowledge={(memories?.length ?? 0) > 0 || hasDocuments}
            />
            <ProposalsReview projectId={projectId} />
          </>
        ) : null}
        {searched !== "" ? (
          <FoundKnowledge projectId={projectId} text={searched} onOpen={open} />
        ) : isError || !memories ? (
          <p className="text-sm text-text-secondary">
            {t(isError ? "state.error" : "state.loading")}
          </p>
        ) : memories.length === 0 ? (
          <NoMemories onDocuments={onDocuments} onWrite={() => onWriting(true)} />
        ) : shown.length === 0 ? (
          <p className="text-sm text-text-secondary">{t("knowledge.origin.none")}</p>
        ) : (
          <ul className="divide-y divide-border-hairline overflow-hidden rounded-xl border border-border-hairline bg-surface-elevated">
            {shown.map((memory) => (
              <li key={memory.id}>
                <MemoryRow
                  memory={memory}
                  picked={memory.id === pickedId}
                  onPick={() => setPickedId(memory.id === pickedId ? null : memory.id)}
                />
              </li>
            ))}
          </ul>
        )}
        {searched === "" ? <UnansweredSearches projectId={projectId} /> : null}
      </div>
      {picked ? (
        <MemoryDetail
          projectId={projectId}
          memory={picked}
          onEdit={() => setEditing(picked)}
          onClose={() => setPickedId(null)}
        />
      ) : null}
      {writing || editing ? (
        <MemoryDialog
          title={t(editing ? "knowledge.memory.edit" : "knowledge.memory.new")}
          memory={editing ?? NEW_MEMORY}
          saving={save.isPending}
          onSave={(words, owner = NEW_MEMORY.owner) =>
            save.mutate(
              { id: editing?.id ?? null, memory: { ...words, owner } },
              {
                onSuccess: (saved) => {
                  closeForm();
                  setOrigin("all");
                  setPickedId(saved);
                },
              },
            )
          }
          onClose={closeForm}
        />
      ) : null}
    </div>
  );
}
