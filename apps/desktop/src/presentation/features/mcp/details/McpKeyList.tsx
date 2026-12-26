import { type FormEvent, useState } from "react";
import { useTranslation } from "react-i18next";
import { useChangeMcpServer } from "@/application/useCases/mcp/useChangeMcpServer";
import type { McpKey, McpServerOverview } from "@/domain/mcp/mcp";
import { mcpServerRef } from "@/domain/mcp/mcpServerRef";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";

type Props = { server: McpServerOverview; onKept: () => void };

/** Credentials the server reads; values are only written, never shown. */
export function McpKeyList({ server, onKept }: Props) {
  const { t } = useTranslation();
  return (
    <section className="space-y-2">
      <h3 className="text-sm font-medium">{t("mcp.keys.title")}</h3>
      <ul className="divide-y rounded-lg border">
        {server.keys.map((key) => (
          <McpKeyRow key={key.entry} server={server} item={key} onKept={onKept} />
        ))}
      </ul>
      <p className="text-xs text-muted-foreground">{t("mcp.keys.hint")}</p>
    </section>
  );
}

function McpKeyRow({ server, item, onKept }: Props & { item: McpKey }) {
  const { t } = useTranslation();
  const { keepSecret } = useChangeMcpServer(mcpServerRef(server));
  const [value, setValue] = useState("");
  const [replacing, setReplacing] = useState(false);

  const submit = (event: FormEvent) => {
    event.preventDefault();
    keepSecret.mutate(
      { entry: item.entry, value },
      {
        onSuccess: () => {
          setValue("");
          setReplacing(false);
          onKept();
        },
      },
    );
  };

  return (
    <li className="flex items-center gap-3 px-3 py-2">
      <span className="min-w-0 flex-1 truncate font-mono text-xs">{item.entry}</span>
      {item.kept && !replacing ? (
        <>
          <Badge variant="secondary">{t("mcp.keys.kept")}</Badge>
          <Button variant="ghost" size="xs" onClick={() => setReplacing(true)}>
            {t("mcp.keys.replace")}
          </Button>
        </>
      ) : (
        <form className="flex flex-1 items-center gap-2" onSubmit={submit}>
          <Input
            type="password"
            autoComplete="off"
            className="h-8 font-mono text-xs"
            aria-label={t("mcp.keys.value", { name: item.entry })}
            placeholder={t("mcp.keys.paste")}
            value={value}
            onChange={(event) => setValue(event.target.value)}
          />
          <Button type="submit" size="sm" disabled={!value.trim() || keepSecret.isPending}>
            {t("action.save")}
          </Button>
        </form>
      )}
    </li>
  );
}
