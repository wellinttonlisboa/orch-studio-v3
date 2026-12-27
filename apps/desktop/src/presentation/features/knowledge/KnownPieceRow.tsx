import { useTranslation } from "react-i18next";
import type { KnownPiece } from "@/domain/knowledge/knownPiece";
import { KindLabel } from "@/presentation/features/knowledge/KindLabel";

/** A part of what is known, and where it is from. */
export function KnownPieceRow({ piece }: { piece: KnownPiece }) {
  const { t } = useTranslation();
  const isDocument = piece.source === "document";
  return (
    <div className="@container">
      <div className="grid gap-x-3 gap-y-0.5 px-3.5 py-2.5 text-left @lg:grid-cols-[88px_minmax(0,1fr)_auto]">
        <KindLabel piece={piece} className="leading-5" />
        <div className="min-w-0">
          {piece.heading ? <p className="truncate text-sm font-medium">{piece.heading}</p> : null}
          <p className="line-clamp-3 text-sm break-words whitespace-pre-line">{piece.text}</p>
        </div>
        <span className="max-w-64 truncate text-[13px] leading-5 text-text-secondary">
          {isDocument ? piece.place : t(`knowledge.source.${piece.source}`)}
        </span>
      </div>
    </div>
  );
}
