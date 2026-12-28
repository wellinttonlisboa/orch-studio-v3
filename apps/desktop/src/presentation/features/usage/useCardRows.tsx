import { Link } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { useBoard } from "@/application/useCases/board/useBoard";
import { sumOf, tokensOf, type UsageReport } from "@/domain/usage/usageReport";
import type { UsageRow } from "@/presentation/features/usage/UsageRows";
import { useFormats } from "@/presentation/hooks/useFormats";

const LINK = "underline-offset-4 hover:underline";

/** What was worked on in a project: its cards, its conversations, and what was done outside. */
export function useCardRows(projectId: string | null, report: UsageReport): UsageRow[] {
  const { t } = useTranslation();
  const formats = useFormats();
  const board = useBoard(projectId).data;
  if (!projectId) {
    return [];
  }
  const { cards, conversations, projects } = report;
  const rows: UsageRow[] = cards.map(({ id, amount }) => {
    const card = board?.cards.find((own) => own.id === id);
    return {
      id,
      costUsd: amount.costUsd,
      tokens: tokensOf(amount),
      name: card ? (
        <Link to="/board/$cardId" params={{ cardId: id }} className={LINK}>
          {card.title}
        </Link>
      ) : (
        <span className="text-text-muted">{board ? t("usage.cards.gone") : id}</span>
      ),
    };
  });
  if (conversations.length > 0) {
    const amount = sumOf(conversations);
    rows.push({
      id: "conversations",
      costUsd: amount.costUsd,
      tokens: tokensOf(amount),
      name: (
        <Link to="/sessions" className={LINK}>
          {t("usage.cards.conversations")}{" "}
          <span className="text-text-muted">{formats.number(conversations.length)}</span>
        </Link>
      ),
    });
  }
  const outside = projects.find((own) => own.projectId === projectId)?.outsideUsd ?? 0;
  if (outside > 0) {
    rows.push({
      id: "outside",
      costUsd: outside,
      tokens: null,
      name: <span className="text-text-secondary">{t("usage.column.outside")}</span>,
    });
  }
  return rows;
}
