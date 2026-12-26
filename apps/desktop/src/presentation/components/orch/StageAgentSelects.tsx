import { useTranslation } from "react-i18next";
import type { AgentProfile } from "@/domain/agentProfile/agentProfile";
import type { StageAgentChoice } from "@/domain/agentProfile/stageAgents";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/presentation/components/ui/select";

const NONE = "__none__";

type Option = { value: string; label: string };

type StageAgentSelectsProps = {
  choice: StageAgentChoice;
  onChange: (choice: StageAgentChoice) => void;
  profiles: AgentProfile[];
  clis: Option[];
  /** What runs when nothing is picked. */
  unpicked: { profile: string; cli: string };
  /** Tells the pickers of a row apart. */
  context: string;
  testId: string;
};

/** Picks an agent and, if needed, another CLI for it. */
export function StageAgentSelects({
  choice,
  onChange,
  profiles,
  clis,
  unpicked,
  context,
  testId,
}: StageAgentSelectsProps) {
  const { t } = useTranslation();
  return (
    <>
      <Picker
        label={t("stageAgents.agentFor", { stage: context })}
        value={choice.profileSlug}
        unpicked={unpicked.profile}
        options={profiles.map((own) => ({ value: own.slug, label: own.name }))}
        onChange={(profileSlug) => onChange({ ...choice, profileSlug })}
        testId={`${testId}-agent`}
      />
      <Picker
        label={t("stageAgents.cliFor", { stage: context })}
        value={choice.providerSlug}
        unpicked={unpicked.cli}
        options={clis}
        onChange={(providerSlug) => onChange({ ...choice, providerSlug })}
        testId={`${testId}-cli`}
      />
    </>
  );
}

function Picker({
  label,
  value,
  unpicked,
  options,
  onChange,
  testId,
}: {
  label: string;
  value: string | null;
  unpicked: string;
  options: Option[];
  onChange: (value: string | null) => void;
  testId: string;
}) {
  // A pick that is gone or not installed still shows, so it can be changed.
  const known = !value || options.some((option) => option.value === value);
  const shown = known ? options : [...options, { value, label: value }];
  return (
    <Select value={value ?? NONE} onValueChange={(next) => onChange(next === NONE ? null : next)}>
      <SelectTrigger size="sm" className="w-full" aria-label={label} data-testid={testId}>
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value={NONE}>{unpicked}</SelectItem>
        {shown.map((option) => (
          <SelectItem key={option.value} value={option.value}>
            {option.label}
          </SelectItem>
        ))}
      </SelectContent>
    </Select>
  );
}
