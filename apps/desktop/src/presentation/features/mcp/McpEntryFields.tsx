import { XIcon } from "lucide-react";
import { useTranslation } from "react-i18next";
import { type McpDraftEntry, newDraftEntry } from "@/domain/mcp/mcpServerDraft";
import { Button } from "@/presentation/components/ui/button";
import { Checkbox } from "@/presentation/components/ui/checkbox";
import { Input } from "@/presentation/components/ui/input";

type Props = {
  remote: boolean;
  entries: McpDraftEntry[];
  onChange: (entries: McpDraftEntry[]) => void;
};

/** Environment variables of a program, or headers of a remote server. */
export function McpEntryFields({ remote, entries, onChange }: Props) {
  const { t } = useTranslation();
  const change = (key: string, part: Partial<McpDraftEntry>) =>
    onChange(entries.map((entry) => (entry.key === key ? { ...entry, ...part } : entry)));

  return (
    <fieldset className="space-y-2">
      <legend className="text-sm font-medium">
        {t(remote ? "mcp.entry.headers" : "mcp.entry.variables")}
      </legend>
      {entries.map((entry) => (
        <div key={entry.key} className="flex flex-wrap items-center gap-2">
          <Input
            className="w-44 font-mono text-xs"
            autoComplete="off"
            spellCheck={false}
            aria-label={t("mcp.entry.name")}
            placeholder={t("mcp.entry.name")}
            value={entry.name}
            onChange={(event) => change(entry.key, { name: event.target.value })}
          />
          <Input
            className="min-w-40 flex-1 font-mono text-xs"
            type={entry.secret ? "password" : "text"}
            autoComplete="off"
            spellCheck={false}
            aria-label={t("mcp.entry.valueOf", { name: entry.name })}
            placeholder={t(entry.kept ? "mcp.entry.keptValue" : "mcp.entry.value")}
            value={entry.value}
            onChange={(event) => change(entry.key, { value: event.target.value })}
          />
          {/* biome-ignore lint/a11y/noLabelWithoutControl: the checkbox inside is the control */}
          <label className="flex items-center gap-1.5 text-xs">
            <Checkbox
              checked={entry.secret}
              onCheckedChange={(checked) =>
                change(entry.key, { secret: checked === true, kept: null })
              }
            />
            {t("mcp.entry.secret")}
          </label>
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label={t("mcp.entry.remove", { name: entry.name })}
            onClick={() => onChange(entries.filter((other) => other.key !== entry.key))}
          >
            <XIcon aria-hidden="true" />
          </Button>
        </div>
      ))}
      <Button
        variant="outline"
        size="sm"
        animatedIcon="plus"
        onClick={() => onChange([...entries, newDraftEntry()])}
      >
        {t(remote ? "mcp.entry.addHeader" : "mcp.entry.addVariable")}
      </Button>
      <p className="text-xs text-muted-foreground">{t("mcp.entry.hint")}</p>
    </fieldset>
  );
}
