import { Brain, ChevronDown, ChevronRight } from "lucide-react";
import { useId, useState } from "react";
import { useTranslation } from "react-i18next";
import type { KnownPiece } from "@/domain/knowledge/knownPiece";
import { KnownPieceRow } from "@/presentation/features/knowledge/KnownPieceRow";

type RecalledKnowledgeProps = {
  pieces: KnownPiece[];
  /** Only the last message shows them without being asked. */
  last: boolean;
};

/** What the agent was reminded of with a message. */
export function RecalledKnowledge({ pieces, last }: RecalledKnowledgeProps) {
  const { t } = useTranslation();
  const id = useId();
  const [asked, setAsked] = useState<boolean | null>(null);
  const open = asked ?? last;
  const Chevron = open ? ChevronDown : ChevronRight;
  return (
    <div
      className="overflow-hidden rounded-xl border border-border-hairline bg-surface-elevated"
      data-testid="sessions-recalled"
    >
      <button
        type="button"
        className="flex w-full items-center gap-2 px-3.5 py-2 text-left text-sm font-medium hover:bg-surface-interactive/60"
        aria-expanded={open}
        aria-controls={id}
        onClick={() => setAsked(!open)}
      >
        <Brain className="size-3.5 shrink-0 text-accent-brand-bright" aria-hidden />
        <span className="flex-1">{t("sessions.recalled", { count: pieces.length })}</span>
        <Chevron className="size-3.5 text-text-secondary" aria-hidden />
      </button>
      <ul
        id={id}
        hidden={!open}
        className="divide-y divide-border-hairline border-t border-border-hairline"
      >
        {pieces.map((piece) => (
          <li key={`${piece.source}-${piece.place}-${piece.heading}-${piece.text}`}>
            <KnownPieceRow piece={piece} />
          </li>
        ))}
      </ul>
    </div>
  );
}
