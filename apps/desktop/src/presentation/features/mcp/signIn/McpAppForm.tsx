import { type FormEvent, useState } from "react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import { CopyField } from "@/presentation/features/mcp/signIn/CopyField";

type Props = {
  name: string;
  redirect: string;
  setupUrl: string | null;
  pending: boolean;
  onSubmit: (app: { clientId: string; clientSecret: string }) => void;
};

/** For services that only sign in apps the person registers with them. */
export function McpAppForm({ name, redirect, setupUrl, pending, onSubmit }: Props) {
  const { t } = useTranslation();
  const { externalLinks } = useGateways();
  const [clientId, setClientId] = useState("");
  const [clientSecret, setClientSecret] = useState("");

  const submit = (event: FormEvent) => {
    event.preventDefault();
    onSubmit({ clientId, clientSecret });
  };

  return (
    <form className="space-y-4" onSubmit={submit}>
      <p className="text-sm text-muted-foreground">{t("mcp.app.text", { name })}</p>
      {setupUrl ? (
        <Button variant="outline" size="sm" onClick={() => void externalLinks.open(setupUrl)}>
          {t("mcp.app.open", { name })}
        </Button>
      ) : null}
      <CopyField label={t("mcp.app.redirect")} value={redirect} />
      <div className="space-y-2">
        <Label htmlFor="mcp-app-id">{t("mcp.app.clientId")}</Label>
        <Input
          id="mcp-app-id"
          className="font-mono"
          autoComplete="off"
          spellCheck={false}
          value={clientId}
          onChange={(event) => setClientId(event.target.value)}
        />
      </div>
      <div className="space-y-2">
        <Label htmlFor="mcp-app-secret">{t("mcp.app.clientSecret")}</Label>
        <Input
          id="mcp-app-secret"
          type="password"
          className="font-mono"
          autoComplete="off"
          value={clientSecret}
          onChange={(event) => setClientSecret(event.target.value)}
        />
        <p className="text-xs text-muted-foreground">{t("mcp.keys.hint")}</p>
      </div>
      <Button type="submit" disabled={!clientId.trim() || pending}>
        {t("mcp.action.signIn")}
      </Button>
    </form>
  );
}
