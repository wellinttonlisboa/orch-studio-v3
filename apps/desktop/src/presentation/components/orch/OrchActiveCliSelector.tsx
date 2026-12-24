import { useTranslation } from "react-i18next";
import type { DetectedAgent } from "@/domain/agent/detectedAgent";
import { Label } from "@/presentation/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/presentation/components/ui/select";
import { cn } from "@/presentation/lib/cn";

const SHELL_VALUE = "__shell__";

type OrchActiveCliSelectorProps = {
  value: string | null;
  onValueChange: (cliProvider: string | null) => void;
  agents: DetectedAgent[];
  className?: string;
  id?: string;
};

export function OrchActiveCliSelector({
  value,
  onValueChange,
  agents,
  className,
  id = "orch-active-cli",
}: OrchActiveCliSelectorProps) {
  const { t } = useTranslation();
  const installed = agents.filter((agent) => agent.installed);
  const selectValue = value && value !== "shell" ? value : SHELL_VALUE;

  return (
    <div className={cn("space-y-1.5", className)}>
      <Label htmlFor={id} className="text-xs font-medium text-muted-foreground">
        {t("terminal.workspace.cliLabel")}
      </Label>
      <Select
        value={selectValue}
        onValueChange={(next) => onValueChange(next === SHELL_VALUE ? null : next)}
      >
        <SelectTrigger id={id} className="h-8 w-full min-w-[12rem]" data-testid="orch-active-cli">
          <SelectValue placeholder={t("terminal.workspace.cliShell")} />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value={SHELL_VALUE}>{t("terminal.workspace.cliShell")}</SelectItem>
          {installed.map((agent) => (
            <SelectItem key={agent.kind} value={agent.kind}>
              {agent.displayName}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </div>
  );
}
