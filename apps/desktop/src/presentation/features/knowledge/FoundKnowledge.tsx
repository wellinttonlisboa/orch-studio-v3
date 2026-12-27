import { useTranslation } from "react-i18next";
import { useKnowledgeSearch } from "@/application/useCases/knowledge/useKnowledgeSearch";
import type { KnownPiece } from "@/domain/knowledge/knownPiece";
import { KnownPieceRow } from "@/presentation/features/knowledge/KnownPieceRow";

type FoundKnowledgeProps = {
  projectId: string;
  text: string;
  /** Goes to where a memory or a decision is. */
  onOpen: (piece: KnownPiece) => void;
};

/** What a search found, the best first. */
export function FoundKnowledge({ projectId, text, onOpen }: FoundKnowledgeProps) {
  const { t } = useTranslation();
  const { data: found, isError, isPlaceholderData } = useKnowledgeSearch(projectId, text);
  if (isError || !found) {
    return (
      <p className="text-sm text-text-secondary">{t(isError ? "state.error" : "state.loading")}</p>
    );
  }
  if (found.length === 0) {
    return (
      <p className="text-sm text-text-secondary" role="status">
        {t("knowledge.search.nothing")}
      </p>
    );
  }
  return (
    <ul
      className="divide-y divide-border-hairline overflow-hidden rounded-xl border border-border-hairline bg-surface-elevated"
      aria-label={t("knowledge.search.found")}
      aria-busy={isPlaceholderData}
      data-testid="knowledge-found"
    >
      {found.map((piece, place) => (
        // biome-ignore lint/suspicious/noArrayIndexKey: two parts of a document may be the same
        <li key={`${piece.place}-${place}`}>
          {piece.source === "document" ? (
            <KnownPieceRow piece={piece} />
          ) : (
            <button
              type="button"
              className="block w-full hover:bg-surface-interactive/60"
              onClick={() => onOpen(piece)}
            >
              <KnownPieceRow piece={piece} />
            </button>
          )}
        </li>
      ))}
    </ul>
  );
}
