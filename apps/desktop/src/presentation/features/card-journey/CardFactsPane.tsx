import { useTranslation } from "react-i18next";
import { useLabelGroups } from "@/application/useCases/board/useLabelGroups";
import { useUpdateCard } from "@/application/useCases/board/useUpdateCard";
import type { BoardCard } from "@/domain/board/card";
import { CARD_SIZE_ORDER, type CardSize } from "@/domain/board/cardSize";
import { EntityPicker } from "@/presentation/components/common/EntityPicker";
import { Pane } from "@/presentation/components/ui/pane";
import { Segmented } from "@/presentation/components/ui/segmented";

type CardFactsPaneProps = { projectId: string; card: BoardCard };

const BEFORE_THE_CODE = ["specify", "plan", "tasks"];

/** The size of the card, which tells what is approved on the way, and its labels. */
export function CardFactsPane({ projectId, card }: CardFactsPaneProps) {
  const { t } = useTranslation();
  const update = useUpdateCard(projectId, card.id);
  const groups = useLabelGroups(projectId).data ?? [];
  const labels = groups.flatMap((group) =>
    group.labels.map((own) => ({ id: own.id, label: own.name, subtitle: group.name })),
  );
  const { title } = card;
  return (
    <Pane title={t("cardJourney.pane.card")} data-testid="card-facts">
      <div className="space-y-3">
        <div className="space-y-1.5">
          <p className="text-[13px] text-text-secondary">{t("board.card.size.label")}</p>
          {BEFORE_THE_CODE.includes(card.stage) ? (
            <Segmented
              label={t("board.card.size.label")}
              options={CARD_SIZE_ORDER.map((value) => ({
                value,
                label: t(`board.card.size.${value}`),
              }))}
              value={card.cardSize}
              onChange={(cardSize: CardSize) => update.mutate({ title, cardSize })}
              data-testid="card-size"
            />
          ) : (
            <p className="text-[13px]">{t(`board.card.size.${card.cardSize}`)}</p>
          )}
          <p className="text-xs text-text-muted">{t(`board.card.sizeText.${card.cardSize}`)}</p>
        </div>
        <div className="space-y-1.5">
          <p className="text-[13px] text-text-secondary">{t("cardJourney.labels.title")}</p>
          {labels.length === 0 ? (
            <p className="text-xs text-text-muted">{t("cardJourney.labels.empty")}</p>
          ) : (
            <EntityPicker
              mode="multiple"
              value={card.labelIds}
              onValueChange={(labelIds) => update.mutate({ title, labelIds })}
              items={labels}
              placeholder={t("cardJourney.labels.pick")}
              searchPlaceholder={t("board.toolbar.labelSearch")}
              emptyLabel={t("board.toolbar.labelEmpty")}
              data-testid="card-labels"
            />
          )}
        </div>
      </div>
    </Pane>
  );
}
