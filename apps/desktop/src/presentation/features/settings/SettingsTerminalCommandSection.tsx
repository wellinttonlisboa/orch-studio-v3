import { CheckIcon, CopyIcon, TerminalIcon } from "lucide-react";
import { type ReactNode, useState } from "react";
import { Trans, useTranslation } from "react-i18next";
import { useChangeTerminalCommand } from "@/application/useCases/system/useChangeTerminalCommand";
import { useTerminalCommand } from "@/application/useCases/system/useTerminalCommand";
import { OTHER_COMMAND_NAME, type TerminalCommand } from "@/domain/system/terminalCommand";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";

const BADGE = {
  unsupported: "outline",
  not_installed: "outline",
  name_taken: "warning",
  off_path: "warning",
  ready: "success",
} as const;

const CODE = [<code key="0" />];

/** Puts the command of Code Studio in the terminal of the person. */
export function SettingsTerminalCommandSection() {
  const { t } = useTranslation();
  const query = useTerminalCommand();
  return (
    <div className="space-y-4" data-testid="settings-terminal-command">
      <div className="space-y-1">
        <h2 className="text-sm font-medium text-text-primary">
          {t("settings.terminalCommand.title")}
        </h2>
        <p className="text-sm text-text-secondary">{t("settings.terminalCommand.subtitle")}</p>
      </div>
      {query.isPending ? (
        <p role="status" className="text-sm text-text-secondary">
          {t("settings.terminalCommand.looking")}
        </p>
      ) : null}
      {query.isError ? (
        <p role="alert" className="text-sm text-destructive">
          <RequestErrorText error={query.error} />
        </p>
      ) : null}
      {query.data ? (
        <CommandCard
          key={`${query.data.name} ${query.data.state}`}
          command={query.data}
          looking={query.isFetching}
          onLook={() => void query.refetch()}
        />
      ) : null}
    </div>
  );
}

type CardProps = { command: TerminalCommand; looking: boolean; onLook: () => void };

function CommandCard({ command, looking, onLook }: CardProps) {
  const { t } = useTranslation();
  const change = useChangeTerminalCommand();
  const [other, setOther] = useState(OTHER_COMMAND_NAME);
  const { name, state, place, pathLine } = command;
  const words = {
    name,
    place,
    folder: place.slice(0, place.lastIndexOf("/")),
    other: command.otherProgram ?? "",
    version: command.version,
  };
  const remove = (
    <Button
      variant="ghost"
      size="sm"
      disabled={change.isPending}
      onClick={() => change.mutate("remove")}
    >
      {t("settings.terminalCommand.remove")}
    </Button>
  );
  const actions: Record<TerminalCommand["state"], ReactNode> = {
    unsupported: null,
    not_installed: (
      <Button
        size="sm"
        disabled={change.isPending}
        onClick={() => change.mutate({ install: name })}
      >
        {t("settings.terminalCommand.install")}
      </Button>
    ),
    name_taken: null,
    off_path: (
      <>
        <Button variant="outline" size="sm" disabled={looking} onClick={onLook}>
          {t("settings.terminalCommand.lookAgain")}
        </Button>
        {remove}
      </>
    ),
    ready: remove,
  };

  return (
    <section className="space-y-3 rounded-lg border border-border-hairline bg-surface-2 p-4">
      <div className="flex flex-wrap items-center gap-2.5">
        <TerminalIcon className="size-4 text-accent-brand-bright" aria-hidden />
        <h3 className="text-sm font-semibold text-text-primary">
          <Trans i18nKey="settings.terminalCommand.heading" values={words} components={CODE} />
        </h3>
        <Badge variant={BADGE[state]}>
          {state === "ready" ? <CheckIcon aria-hidden /> : null}
          {t(`settings.terminalCommand.state.${state}`)}
        </Badge>
        <span className="flex-1" />
        {actions[state]}
      </div>
      <p className="text-[13px] text-text-secondary">
        <Trans
          i18nKey={`settings.terminalCommand.text.${state}`}
          values={words}
          components={CODE}
        />
      </p>
      {state === "off_path" ? (
        <div className="flex items-center gap-2 rounded-md border border-border-hairline bg-surface-0 py-1 pr-1 pl-3">
          <code className="min-w-0 flex-1 overflow-x-auto text-xs whitespace-nowrap">
            {pathLine}
          </code>
          <Button
            variant="ghost"
            size="icon"
            aria-label={t("settings.terminalCommand.copy")}
            onClick={() => void navigator.clipboard.writeText(pathLine)}
          >
            <CopyIcon aria-hidden />
          </Button>
        </div>
      ) : null}
      {state === "name_taken" ? (
        <form
          className="flex flex-wrap gap-2"
          onSubmit={(event) => {
            event.preventDefault();
            change.mutate({ install: other });
          }}
        >
          <Input
            className="w-64 font-mono"
            aria-label={t("settings.terminalCommand.otherName")}
            autoComplete="off"
            spellCheck={false}
            value={other}
            onChange={(event) => setOther(event.target.value)}
          />
          <Button
            type="submit"
            variant="outline"
            disabled={!other.trim() || other.trim() === name || change.isPending}
          >
            {t("settings.terminalCommand.installAs")}
          </Button>
        </form>
      ) : null}
    </section>
  );
}
