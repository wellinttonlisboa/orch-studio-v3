import { type FormEvent, useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import { RequestErrorText } from "@/presentation/features/mcp/RequestErrorText";
import { CopyField } from "@/presentation/features/mcp/signIn/CopyField";

type Props = {
  link: string;
  error: unknown;
  pending: boolean;
  onFinish: (address: string) => void;
};

/** The browser of another computer cannot come back here, so its last address is pasted. */
export function McpOtherComputer({ link, error, pending, onFinish }: Props) {
  const { t } = useTranslation();
  const [address, setAddress] = useState("");

  const submit = (event: FormEvent) => {
    event.preventDefault();
    onFinish(address);
  };

  return (
    <details className="rounded-lg border p-3 text-sm">
      <summary className="cursor-pointer font-medium">{t("mcp.signIn.other.title")}</summary>
      <form className="mt-3 space-y-3" onSubmit={submit}>
        <p className="text-xs text-muted-foreground">{t("mcp.signIn.other.text")}</p>
        <CopyField label={t("mcp.signIn.other.link")} value={link} />
        <div className="space-y-2">
          <Label htmlFor="mcp-landed">{t("mcp.signIn.other.address")}</Label>
          <Input
            id="mcp-landed"
            className="font-mono text-xs"
            autoComplete="off"
            value={address}
            onChange={(event) => setAddress(event.target.value)}
          />
          {error ? (
            <p role="alert" className="text-xs text-destructive">
              <RequestErrorText error={error} />
            </p>
          ) : null}
        </div>
        <Button type="submit" size="sm" disabled={!address.trim() || pending}>
          {t("mcp.action.finish")}
        </Button>
      </form>
    </details>
  );
}
