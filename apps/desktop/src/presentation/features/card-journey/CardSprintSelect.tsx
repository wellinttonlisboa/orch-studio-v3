import { useTranslation } from "react-i18next";
import { useMoveCardToSprint } from "@/application/useCases/sprints/useMoveCardToSprint";
import { useSprints } from "@/application/useCases/sprints/useSprints";
import { sprintOfCard } from "@/domain/sprints/cardSprint";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/presentation/components/ui/select";
import { useErrorText } from "@/presentation/hooks/useErrorText";

const NONE = "none";

type CardSprintSelectProps = {
  projectId: string;
  cardId: string;
};

/** The sprint of the card, among the ones of the project and the ones of every project. */
export function CardSprintSelect({ projectId, cardId }: CardSprintSelectProps) {
  const { t } = useTranslation();
  const errorText = useErrorText();
  const own = useSprints("project", projectId).data ?? [];
  const shared = useSprints("global", null).data ?? [];
  const move = useMoveCardToSprint(projectId, cardId);
  const sprints = [...own, ...shared];
  const current = sprintOfCard(sprints, projectId, cardId);
  const open = sprints.filter((sprint) => sprint.status !== "archived" || sprint === current);
  const keyOf = (sprint: { scope: string; id: string }) => `${sprint.scope}:${sprint.id}`;

  if (open.length === 0) {
    return <p className="text-xs text-text-secondary">{t("cardJourney.sprint.empty")}</p>;
  }
  return (
    <div className="space-y-2">
      <Select
        value={current ? keyOf(current) : NONE}
        disabled={move.isPending}
        onValueChange={(key) =>
          move.mutate({ from: current, to: open.find((sprint) => keyOf(sprint) === key) ?? null })
        }
      >
        <SelectTrigger
          className="w-full"
          aria-label={t("cardJourney.pane.sprint")}
          data-testid="card-sprint"
        >
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value={NONE}>{t("cardJourney.sprint.none")}</SelectItem>
          {open.map((sprint) => (
            <SelectItem key={keyOf(sprint)} value={keyOf(sprint)}>
              {sprint.scope === "global"
                ? t("cardJourney.sprint.shared", { name: sprint.name })
                : sprint.name}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
      {move.isError ? <p className="text-xs text-destructive">{errorText(move.error)}</p> : null}
    </div>
  );
}
