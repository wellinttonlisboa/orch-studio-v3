import type { KnownPiece } from "@/domain/knowledge/knownPiece";
import { KnownPieceRow } from "@/presentation/features/knowledge/KnownPieceRow";

/** What an agent found in what is known about the project. */
export function FoundPieces({ pieces }: { pieces: KnownPiece[] }) {
  return (
    <ul
      className="divide-y divide-border-hairline overflow-hidden rounded-lg border border-border-hairline"
      data-testid="agent-found"
    >
      {pieces.map((piece, place) => (
        // biome-ignore lint/suspicious/noArrayIndexKey: two parts of a document may be the same
        <li key={`${piece.place}-${place}`}>
          <KnownPieceRow piece={piece} />
        </li>
      ))}
    </ul>
  );
}
