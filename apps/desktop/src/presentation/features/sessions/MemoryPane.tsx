import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import { Pane } from "@/presentation/components/ui/pane";

type MemoryPaneProps = {
  /** How many things its agent was reminded of. */
  recalled: number;
  /** How many wait for a person. */
  waiting: number;
  ready: boolean;
  onLearn: () => void;
  /** Shows what waits. */
  onReview: () => void;
};

/** What goes between a conversation and the memory of the project. */
export function MemoryPane({ recalled, waiting, ready, onLearn, onReview }: MemoryPaneProps) {
  const { t } = useTranslation();
  return (
    <Pane title={t("sessions.memory.title")} data-testid="memory-pane">
      <div className="space-y-2">
        <p className="text-[13px] text-text-secondary">
          {t("sessions.memory.recalled", { count: recalled })}
        </p>
        {waiting > 0 ? (
          <Button size="sm" variant="outline" onClick={onReview}>
            {t("sessions.memory.review", { count: waiting })}
          </Button>
        ) : (
          <Button size="sm" variant="outline" disabled={!ready} onClick={onLearn}>
            {t("sessions.memory.learn")}
          </Button>
        )}
      </div>
    </Pane>
  );
}
