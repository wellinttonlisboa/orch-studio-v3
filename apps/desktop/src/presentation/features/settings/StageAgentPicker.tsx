import { ChevronDown } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { AgentProfile } from "@/domain/agentProfile/agentProfile";
import type { StageAgentChoice, StageAgentRow } from "@/domain/agentProfile/stageAgents";
import { StageAgentSelects } from "@/presentation/components/common/StageAgentSelects";
import { Button } from "@/presentation/components/ui/button";
import { Popover, PopoverContent, PopoverTrigger } from "@/presentation/components/ui/popover";
import { useCliName } from "@/presentation/hooks/useCliName";

type StageAgentPickerProps = {
  row: StageAgentRow;
  /** Name of the stage. */
  stage: string;
  profiles: AgentProfile[];
  clis: { value: string; label: string }[];
  isProject: boolean;
  disabled: boolean;
  onChange: (choice: StageAgentChoice) => void;
};

/** Shows who works in a stage, and opens the choice of the agent and of its CLI. */
export function StageAgentPicker({
  row,
  stage,
  profiles,
  clis,
  isProject,
  disabled,
  onChange,
}: StageAgentPickerProps) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const { agent } = row;
  const name = agent
    ? t("stageAgents.agentOnCli", {
        agent: agent.profileName ?? t("stageAgents.readOnly"),
        cli: cliName(agent.providerSlug),
      })
    : t("stageAgents.pick");
  return (
    <Popover>
      <PopoverTrigger asChild>
        <Button
          type="button"
          size="sm"
          variant="outline"
          className="w-64 justify-between font-normal"
          aria-label={t("stageAgents.pickFor", { stage, name })}
          disabled={disabled}
          data-testid={`stage-agents-${row.stage}`}
        >
          <span className="truncate">{name}</span>
          <ChevronDown className="opacity-50" aria-hidden />
        </Button>
      </PopoverTrigger>
      <PopoverContent align="end" className="w-64 space-y-2 p-3">
        <StageAgentSelects
          choice={row}
          onChange={({ profileSlug, providerSlug }) => onChange({ profileSlug, providerSlug })}
          profiles={profiles}
          clis={clis}
          unpicked={{
            profile: isProject ? t("stageAgents.sameAsGlobal") : t("stageAgents.automatic"),
            cli: t("stageAgents.agentCli"),
          }}
          context={stage}
          testId={`stage-agents-${row.stage}`}
        />
      </PopoverContent>
    </Popover>
  );
}
