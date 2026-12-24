import { CheckIcon, ChevronsUpDownIcon, TerminalIcon } from "lucide-react";
import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import type { DetectedAgent } from "@/domain/agent/detectedAgent";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import {
  Command,
  CommandEmpty,
  CommandInput,
  CommandItem,
  CommandList,
} from "@/presentation/components/ui/command";
import { Label } from "@/presentation/components/ui/label";
import { Popover, PopoverContent, PopoverTrigger } from "@/presentation/components/ui/popover";
import { cn } from "@/presentation/lib/cn";

const SHELL_TOKEN = "__shell__";

type OrchActiveCliSelectorProps = {
  value: string | null;
  onValueChange: (cliProvider: string | null) => void;
  agents: DetectedAgent[];
  className?: string;
  id?: string;
  label?: string;
};

export function OrchActiveCliSelector({
  value,
  onValueChange,
  agents,
  className,
  id = "orch-active-cli",
  label,
}: OrchActiveCliSelectorProps) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  const installed = useMemo(() => agents.filter((agent) => agent.installed), [agents]);

  const selectedLabel = useMemo(() => {
    if (!value || value === "shell") {
      return t("terminal.workspace.cliShell");
    }
    const match = installed.find((agent) => agent.kind === value);
    return match?.displayName ?? value;
  }, [installed, t, value]);

  const selectCli = (token: string) => {
    onValueChange(token === SHELL_TOKEN ? null : token);
    setOpen(false);
  };

  return (
    <div className={cn("space-y-1.5", className)}>
      <Label htmlFor={id} className="text-xs font-medium text-muted-foreground">
        {label ?? t("terminal.workspace.cliLabel")}
      </Label>
      <Popover open={open} onOpenChange={setOpen}>
        <PopoverTrigger asChild>
          <Button
            id={id}
            type="button"
            variant="outline"
            role="combobox"
            aria-expanded={open}
            data-testid="orch-active-cli"
            className="h-8 w-full min-w-[12rem] justify-between gap-2 font-normal"
          >
            <span className="flex min-w-0 items-center gap-2">
              <TerminalIcon className="size-3.5 shrink-0 opacity-70" />
              <span className="truncate">{selectedLabel}</span>
            </span>
            <ChevronsUpDownIcon className="size-3.5 shrink-0 opacity-60" />
          </Button>
        </PopoverTrigger>
        <PopoverContent
          className="w-[min(18rem,var(--radix-popover-trigger-width))] p-0"
          align="start"
        >
          <Command>
            <CommandInput
              placeholder={t("terminal.workspace.cliSearchPlaceholder")}
              aria-label={t("terminal.workspace.cliSearchPlaceholder")}
            />
            <CommandList className="max-h-56">
              <CommandEmpty>{t("terminal.workspace.cliEmpty")}</CommandEmpty>
              <CommandItem value={SHELL_TOKEN} onSelect={() => selectCli(SHELL_TOKEN)}>
                <span className="flex size-5 items-center justify-center">
                  <span className="size-2 rounded-full bg-status-emerald" aria-hidden />
                </span>
                <TerminalIcon className="size-4 opacity-70" />
                <span className="flex-1">{t("terminal.workspace.cliShell")}</span>
                <CheckIcon
                  className={cn(
                    "size-4",
                    !value || value === "shell" ? "opacity-100" : "opacity-0",
                  )}
                />
              </CommandItem>
              {installed.map((agent) => (
                <CommandItem
                  key={agent.kind}
                  value={agent.kind}
                  onSelect={() => selectCli(agent.kind)}
                >
                  <span className="flex size-5 items-center justify-center">
                    <span className="size-2 rounded-full bg-status-emerald" aria-hidden />
                  </span>
                  <span className="min-w-0 flex-1 truncate font-medium">{agent.displayName}</span>
                  {agent.version ? (
                    <Badge variant="outline" className="shrink-0 font-mono text-[10px] font-normal">
                      {agent.version}
                    </Badge>
                  ) : null}
                  <CheckIcon
                    className={cn("size-4", value === agent.kind ? "opacity-100" : "opacity-0")}
                  />
                </CommandItem>
              ))}
            </CommandList>
          </Command>
        </PopoverContent>
      </Popover>
    </div>
  );
}
