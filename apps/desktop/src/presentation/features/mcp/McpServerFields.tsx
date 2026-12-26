import { useId } from "react";
import { useTranslation } from "react-i18next";
import type { McpServerDraft } from "@/domain/mcp/mcpServerDraft";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import { NativeSelect, NativeSelectOption } from "@/presentation/components/ui/native-select";
import { McpEntryFields } from "@/presentation/features/mcp/McpEntryFields";

type Props = {
  draft: McpServerDraft;
  /** The id names the server for agents and profiles, so it stays once it exists. */
  fixedId?: boolean;
  onChange: (draft: McpServerDraft) => void;
};

export function McpServerFields({ draft, fixedId = false, onChange }: Props) {
  const { t } = useTranslation();
  const id = useId();
  const remote = draft.kind === "http";
  const set = (change: Partial<McpServerDraft>) => onChange({ ...draft, ...change });

  return (
    <div className="space-y-4">
      <div className="grid gap-4 sm:grid-cols-2">
        <div className="space-y-2">
          <Label htmlFor={`${id}-id`}>{t("mcp.field.id")}</Label>
          <Input
            id={`${id}-id`}
            className="font-mono"
            autoComplete="off"
            spellCheck={false}
            disabled={fixedId}
            value={draft.id}
            onChange={(event) => set({ id: event.target.value })}
          />
          <p className="text-xs text-muted-foreground">{t("mcp.field.idHint")}</p>
        </div>
        <div className="space-y-2">
          <Label htmlFor={`${id}-name`}>{t("mcp.field.name")}</Label>
          <Input
            id={`${id}-name`}
            value={draft.displayName}
            onChange={(event) => set({ displayName: event.target.value })}
          />
        </div>
      </div>
      <div className="space-y-2">
        <Label htmlFor={`${id}-kind`}>{t("mcp.field.kind")}</Label>
        <NativeSelect
          id={`${id}-kind`}
          value={draft.kind}
          onChange={(event) => set({ kind: event.target.value as McpServerDraft["kind"] })}
        >
          <NativeSelectOption value="stdio">{t("mcp.field.kindStdio")}</NativeSelectOption>
          <NativeSelectOption value="http">{t("mcp.field.kindHttp")}</NativeSelectOption>
        </NativeSelect>
      </div>
      <div className="space-y-2">
        <Label htmlFor={`${id}-target`}>{t(remote ? "mcp.field.url" : "mcp.field.command")}</Label>
        <Input
          id={`${id}-target`}
          className="font-mono"
          autoComplete="off"
          spellCheck={false}
          value={remote ? draft.url : draft.commandLine}
          onChange={(event) =>
            set(remote ? { url: event.target.value } : { commandLine: event.target.value })
          }
        />
        <p className="text-xs text-muted-foreground">
          {t(remote ? "mcp.field.urlHint" : "mcp.field.commandHint")}
        </p>
      </div>
      <McpEntryFields
        remote={remote}
        entries={draft.entries}
        onChange={(entries) => set({ entries })}
      />
    </div>
  );
}
