import { Link } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { useBoard } from "@/application/useCases/board/useBoard";
import { measureOf, sumOf, type UsageMetric, type UsageReport } from "@/domain/usage/usageReport";
import { type UsageBar, UsageBars } from "@/presentation/features/usage/UsageBars";
import { useFormats } from "@/presentation/hooks/useFormats";

type ProjectUsageBarsProps = {
  projectId: string;
  report: UsageReport;
  metric: UsageMetric;
};

const LINK = "underline-offset-4 hover:underline";

/** What was worked on in a project: its cards, its conversations, and the stages. */
export function ProjectUsageBars({ projectId, report, metric }: ProjectUsageBarsProps) {
  const { t } = useTranslation();
  const formats = useFormats();
  const board = useBoard(projectId).data;
  const write = metric === "cost" ? formats.usd : formats.compact;
  const { cards, conversations, stages } = report;

  const work: UsageBar[] = cards.map(({ id, amount }) => {
    const card = board?.cards.find((own) => own.id === id);
    return {
      id,
      value: measureOf(amount, metric),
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
    work.push({
      id: "conversations",
      value: measureOf(sumOf(conversations), metric),
      name: (
        <Link to="/sessions" className={LINK}>
          {t("usage.cards.conversations")}{" "}
          <span className="text-text-muted">{formats.number(conversations.length)}</span>
        </Link>
      ),
    });
  }
  const largestFirst = (left: UsageBar, right: UsageBar) => right.value - left.value;
  const byStage = stages.map(({ id, amount }) => ({
    id,
    value: measureOf(amount, metric),
    name: t(`cardStage.${id}`),
  }));
  return (
    <>
      <UsageBars
        title={t("usage.cards.title")}
        bars={work.sort(largestFirst)}
        none={t("usage.cards.none")}
        write={write}
        data-testid="usage-by-card"
      />
      <UsageBars
        title={t("usage.stages.title")}
        bars={byStage.sort(largestFirst)}
        none={t("usage.stages.none")}
        write={write}
        data-testid="usage-by-stage"
      />
    </>
  );
}
