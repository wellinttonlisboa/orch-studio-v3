import { Link } from "@tanstack/react-router";
import { List, MessageSquare } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { MemoryPlace } from "@/domain/knowledge/memory";
import { useFormats } from "@/presentation/hooks/useFormats";

const LINK = "min-w-0 flex-1 truncate hover:underline underline-offset-4";

/** Goes to a card or a conversation, and says when. */
export function PlaceLink({ place, at }: { place: MemoryPlace; at: number }) {
  const { t } = useTranslation();
  const formats = useFormats();
  const isCard = place.ownerKind === "card";
  const Icon = isCard ? List : MessageSquare;
  return (
    <span className="flex items-center gap-2 text-sm">
      <Icon className="size-3.5 shrink-0 text-text-secondary" aria-hidden />
      {place.title === null ? (
        <span className="flex-1 text-text-secondary">
          {t(`knowledge.memory.gone.${place.ownerKind}`)}
        </span>
      ) : isCard ? (
        <Link to="/board/$cardId" params={{ cardId: place.ownerId }} className={LINK}>
          {place.title}
        </Link>
      ) : (
        <Link to="/sessions/$sessionId" params={{ sessionId: place.ownerId }} className={LINK}>
          {place.title}
        </Link>
      )}
      <span className="shrink-0 text-[13px] text-text-secondary">{formats.day(at)}</span>
    </span>
  );
}
