import { type FormEvent, useState } from "react";
import { useTranslation } from "react-i18next";
import type { McpCatalogEntry } from "@/domain/mcp/mcp";
import { Button } from "@/presentation/components/ui/button";
import { DialogFooter } from "@/presentation/components/ui/dialog";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";

type Props = {
  entry: McpCatalogEntry;
  pending: boolean;
  onBack: () => void;
  onSubmit: (values: Record<string, string>) => void;
};

/** The values a recommended server asks for. */
export function McpCatalogValues({ entry, pending, onBack, onSubmit }: Props) {
  const { t } = useTranslation();
  const [values, setValues] = useState<Record<string, string>>({});
  const complete = entry.inputs.every((input) => !input.required || values[input.id]?.trim());

  const submit = (event: FormEvent) => {
    event.preventDefault();
    onSubmit(values);
  };

  return (
    <form className="flex flex-1 flex-col gap-4" onSubmit={submit}>
      <div className="flex-1 space-y-4">
        {entry.inputs.map((input) => {
          const label = t(`mcp.catalogInput.${entry.id}.${input.id}`);
          return (
            <div key={input.id} className="space-y-2">
              <Label htmlFor={`mcp-value-${input.id}`}>
                {input.required ? label : t("mcp.add.optional", { label })}
              </Label>
              <Input
                id={`mcp-value-${input.id}`}
                type={input.secret ? "password" : "text"}
                className="font-mono"
                autoComplete="off"
                spellCheck={false}
                value={values[input.id] ?? ""}
                onChange={(event) => setValues({ ...values, [input.id]: event.target.value })}
              />
              {input.secret ? (
                <p className="text-xs text-muted-foreground">{t("mcp.keys.hint")}</p>
              ) : null}
            </div>
          );
        })}
      </div>
      <DialogFooter>
        <Button variant="outline" onClick={onBack}>
          {t("mcp.action.back")}
        </Button>
        <Button type="submit" animatedIcon="plus" disabled={!complete || pending}>
          {t("mcp.action.addAndCheck")}
        </Button>
      </DialogFooter>
    </form>
  );
}
