import { ChevronDown } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import { CliLogo } from "@/presentation/components/CliLogo";
import { Button } from "@/presentation/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuTrigger,
} from "@/presentation/components/ui/dropdown-menu";
import { useCliName } from "@/presentation/hooks/useCliName";

type AgentPickerProps = {
  value: string;
  onChange: (providerSlug: string) => void;
  open: boolean;
  onOpenChange: (open: boolean) => void;
};

/** Which installed CLI answers. */
export function AgentPicker({ value, onChange, open, onOpenChange }: AgentPickerProps) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const installed = (useDetectedAgents().data?.agents ?? []).filter((agent) => agent.installed);
  return (
    <DropdownMenu open={open} onOpenChange={onOpenChange}>
      <DropdownMenuTrigger asChild>
        <Button
          type="button"
          size="sm"
          variant="outline"
          aria-label={t("sessions.pickAgent", { name: cliName(value) })}
        >
          {value ? <CliLogo slug={value} className="size-5 rounded-[5px]" /> : null}
          {value ? cliName(value) : t("sessions.noAgent")}
          <ChevronDown aria-hidden />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="start">
        <DropdownMenuRadioGroup value={value} onValueChange={onChange}>
          {installed.map((agent) => (
            <DropdownMenuRadioItem key={agent.kind} value={agent.kind}>
              <CliLogo slug={agent.kind} className="size-5 rounded-[5px]" />
              {agent.displayName}
            </DropdownMenuRadioItem>
          ))}
        </DropdownMenuRadioGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
