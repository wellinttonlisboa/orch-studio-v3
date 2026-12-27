import { useTranslation } from "react-i18next";
import type { KnownPiece } from "@/domain/knowledge/knownPiece";
import { cn } from "@/presentation/lib/cn";

const TONES: Record<string, string> = {
  decision: "text-accent-brand-bright",
  how_to: "text-status-blue",
  caution: "text-status-amber",
};

/** What a piece of knowledge is, in one word. */
export function KindLabel({
  piece,
  className,
}: {
  piece: Pick<KnownPiece, "source" | "kind">;
  className?: string;
}) {
  const { t } = useTranslation();
  const own = piece.kind ?? piece.source;
  return (
    <span className={cn("text-[13px] font-medium text-text-secondary", TONES[own], className)}>
      {t(`knowledge.kind.${own}`)}
    </span>
  );
}
