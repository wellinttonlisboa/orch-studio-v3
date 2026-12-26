import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useChangeMcpServer } from "@/application/useCases/mcp/useChangeMcpServer";
import { useSaveMcpServer } from "@/application/useCases/mcp/useSaveMcpServer";
import type { McpServerOverview } from "@/domain/mcp/mcp";
import { draftFromServer, inputFromDraft, isDraftComplete } from "@/domain/mcp/mcpServerDraft";
import { mcpAddress } from "@/domain/mcp/mcpServerFilter";
import { mcpServerRef } from "@/domain/mcp/mcpServerRef";
import { BrandIcon } from "@/presentation/components/BrandIcon";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { McpKeyList } from "@/presentation/features/mcp/details/McpKeyList";
import { McpSessionPanel } from "@/presentation/features/mcp/details/McpSessionPanel";
import { McpStatusNotice } from "@/presentation/features/mcp/details/McpStatusNotice";
import { McpToolList } from "@/presentation/features/mcp/details/McpToolList";
import { McpServerFields } from "@/presentation/features/mcp/McpServerFields";

type Props = {
  server: McpServerOverview;
  icon: string | null;
  checking: boolean;
  onCheck: () => void;
  onSignIn: () => void;
  onClose: () => void;
};

export function McpServerDialog({ server, icon, checking, onCheck, onSignIn, onClose }: Props) {
  const { t } = useTranslation();
  const ref = mcpServerRef(server);
  const { remove } = useChangeMcpServer(ref);
  const save = useSaveMcpServer();
  const [draft, setDraft] = useState<ReturnType<typeof draftFromServer> | null>(null);
  const [removing, setRemoving] = useState(false);

  const submit = () => {
    if (!draft) return;
    save.mutate(
      { mode: "update", ref, input: inputFromDraft(draft) },
      {
        onSuccess: () => {
          setDraft(null);
          onCheck();
        },
      },
    );
  };

  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="flex max-h-[85vh] flex-col sm:max-w-2xl">
        <DialogHeader className="flex-row items-center gap-3">
          <BrandIcon name={server.displayName} slug={icon} />
          <div className="min-w-0 space-y-1 text-left">
            <DialogTitle>{server.displayName}</DialogTitle>
            <DialogDescription className="truncate font-mono text-xs">
              {mcpAddress(server)}
            </DialogDescription>
          </div>
        </DialogHeader>
        <div className="-mx-1 min-h-0 flex-1 space-y-5 overflow-y-auto px-1">
          {draft ? (
            <McpServerFields draft={draft} fixedId onChange={setDraft} />
          ) : (
            <>
              <McpStatusNotice server={server} checking={checking} onSignIn={onSignIn} />
              {server.keys.length ? <McpKeyList server={server} onKept={onCheck} /> : null}
              {server.session ? (
                <McpSessionPanel server={server} session={server.session} onSignIn={onSignIn} />
              ) : null}
              <McpToolList server={server} />
            </>
          )}
        </div>
        {draft ? (
          <DialogFooter>
            <Button variant="outline" onClick={() => setDraft(null)}>
              {t("action.cancel")}
            </Button>
            <Button
              animatedIcon="check"
              disabled={!isDraftComplete(draft) || save.isPending}
              onClick={submit}
            >
              {t("mcp.action.saveAndCheck")}
            </Button>
          </DialogFooter>
        ) : (
          <DialogFooter>
            {removing ? (
              <Button
                variant="destructive"
                disabled={remove.isPending}
                onClick={() => remove.mutate(undefined, { onSuccess: onClose })}
              >
                {t("mcp.action.confirmRemove")}
              </Button>
            ) : (
              <Button variant="ghost" animatedIcon="trash" onClick={() => setRemoving(true)}>
                {t("mcp.action.remove")}
              </Button>
            )}
            <span className="flex-1" />
            <Button variant="outline" onClick={() => setDraft(draftFromServer(server))}>
              {t("mcp.action.edit")}
            </Button>
            <Button animatedIcon="refresh" disabled={checking} onClick={onCheck}>
              {checking ? t("mcp.action.checking") : t("mcp.action.check")}
            </Button>
          </DialogFooter>
        )}
      </DialogContent>
    </Dialog>
  );
}
