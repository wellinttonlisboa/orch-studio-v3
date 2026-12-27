import { useId } from "react";
import { useTranslation } from "react-i18next";
import type { McpRegistryInput } from "@/domain/mcp/mcpRegistry";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import { NativeSelect, NativeSelectOption } from "@/presentation/components/ui/native-select";

type Props = { input: McpRegistryInput; value: string; onChange: (value: string) => void };

/** One value that a server of the registry asks for, by the name that it was published with. */
export function McpRegistryField({ input, value, onChange }: Props) {
  const { t } = useTranslation();
  const id = useId();
  const field = { id, value, "aria-describedby": `${id}-hint` };
  return (
    <div className="space-y-2">
      <Label htmlFor={id}>
        {input.required ? input.id : t("mcp.add.optional", { label: input.id })}
      </Label>
      {input.choices.length && !input.secret ? (
        <NativeSelect {...field} onChange={(event) => onChange(event.target.value)}>
          <NativeSelectOption value="">{t("mcp.registry.choose")}</NativeSelectOption>
          {input.choices.map((choice) => (
            <NativeSelectOption key={choice} value={choice}>
              {choice}
            </NativeSelectOption>
          ))}
        </NativeSelect>
      ) : (
        <Input
          {...field}
          type={input.secret ? "password" : "text"}
          className="font-mono"
          autoComplete="off"
          spellCheck={false}
          placeholder={input.secret ? undefined : (input.default ?? undefined)}
          onChange={(event) => onChange(event.target.value)}
        />
      )}
      <div id={`${id}-hint`} className="space-y-0.5 text-xs text-muted-foreground">
        {input.description ? <p>{input.description}</p> : null}
        {input.secret ? <p>{t("mcp.registry.secretHint")}</p> : null}
      </div>
    </div>
  );
}
