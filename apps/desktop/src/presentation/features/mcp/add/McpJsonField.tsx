import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { McpServerDraft } from "@/domain/mcp/mcpServerDraft";
import { parseMcpJson } from "@/domain/mcp/parseMcpJson";
import { Button } from "@/presentation/components/ui/button";
import { DialogFooter } from "@/presentation/components/ui/dialog";
import { Label } from "@/presentation/components/ui/label";
import { Textarea } from "@/presentation/components/ui/textarea";

/** Turns the block of a README into a filled form, to be read before it is added. */
export function McpJsonField({ onRead }: { onRead: (draft: McpServerDraft) => void }) {
  const { t } = useTranslation();
  const [text, setText] = useState("");
  const [refused, setRefused] = useState(false);

  const read = () => {
    const draft = parseMcpJson(text);
    setRefused(!draft);
    if (draft) onRead(draft);
  };

  return (
    <>
      <div className="flex min-h-0 flex-1 flex-col gap-2">
        <Label htmlFor="mcp-json">{t("mcp.json.label")}</Label>
        <Textarea
          id="mcp-json"
          className="min-h-0 flex-1 resize-none font-mono text-xs"
          spellCheck={false}
          aria-invalid={refused}
          value={text}
          onChange={(event) => setText(event.target.value)}
        />
        <p
          role={refused ? "alert" : undefined}
          className={refused ? "text-xs text-destructive" : "text-xs text-muted-foreground"}
        >
          {t(refused ? "mcp.json.invalid" : "mcp.json.hint")}
        </p>
      </div>
      <DialogFooter>
        <Button disabled={!text.trim()} onClick={read}>
          {t("mcp.json.read")}
        </Button>
      </DialogFooter>
    </>
  );
}
