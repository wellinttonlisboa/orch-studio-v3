import { Plus, Search, SquareTerminal, Trash2 } from "lucide-react";
import { useCallback, useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useCardGitStatus } from "@/application/useCases/cardGit/useCardGitStatus";
import { useCloseTerminal } from "@/application/useCases/terminal/useCloseTerminal";
import { useOpenTerminal } from "@/application/useCases/terminal/useOpenTerminal";
import { useTerminals } from "@/application/useCases/terminal/useTerminals";
import { useAdditionalRoots } from "@/application/useCases/worktree/useAdditionalRoots";
import { ShellEmptyState } from "@/presentation/components/common/ShellEmptyState";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";
import { ChatIdePtyScreen } from "@/presentation/features/chat-ide/ChatIdePtyScreen";
import { ptyShellName, ptyWorktreePath } from "@/presentation/features/chat-ide/ptyHeader";
import { useChatIdeTerminalStore } from "@/stores/chatIdeTerminalStore";
import { useEditorSplitStore } from "@/stores/editorSplitStore";

type ChatIdeTerminalPaneProps = {
  projectId: string;
  cardId: string;
  onChat: () => void;
};

/** Real PTY of a card worktree, shown when Chat | Terminal is Terminal. */
export function ChatIdeTerminalPane({ projectId, cardId, onChat }: ChatIdeTerminalPaneProps) {
  const { t } = useTranslation();
  const status = useCardGitStatus(projectId, cardId).data;
  const roots = useAdditionalRoots(projectId).data ?? [];
  const terminals = useTerminals(projectId, true) ?? [];
  const open = useOpenTerminal();
  const close = useCloseTerminal();
  const split = useEditorSplitStore((s) => s.split);
  const claim = useChatIdeTerminalStore((s) => s.claim);
  const [activeId, setActiveId] = useState<string | null>(null);
  const [search, setSearch] = useState("");
  const [searchOpen, setSearchOpen] = useState(false);
  const [size, setSize] = useState({ cols: 80, rows: 24 });
  const cardTerminals = useMemo(
    () =>
      terminals.filter(
        (own) => own.place.type === "card" && own.place.cardId === cardId && !own.ended,
      ),
    [cardId, terminals],
  );
  const active = cardTerminals.find((own) => own.id === activeId) ?? cardTerminals[0] ?? null;
  const worktree = ptyWorktreePath(status?.path, cardId);
  const branch = status?.branch ?? "";
  const shell = ptyShellName(active?.shell);
  const title = t("chatIde.pty.title", { shell, path: worktree, branch });
  const readOnly = roots.filter((root) => root.readOnly);

  useEffect(() => {
    for (const own of cardTerminals) {
      claim(own.id);
    }
  }, [cardTerminals, claim]);

  useEffect(() => {
    if (cardTerminals.length > 0 || open.isPending) {
      return;
    }
    open.mutate(
      { place: { type: "card", projectId, cardId } },
      {
        onSuccess: (opened) => {
          claim(opened.id);
          setActiveId(opened.id);
        },
      },
    );
  }, [cardId, cardTerminals.length, claim, open.isPending, open.mutate, projectId]);

  const onSize = useCallback((cols: number, rows: number) => setSize({ cols, rows }), []);

  return (
    <div className="flex min-h-0 flex-1 flex-col bg-surface-canvas" data-testid="chat-ide-pty">
      <div className="flex h-8 shrink-0 items-center justify-between border-b border-border-hairline px-3 text-[11.5px] text-text-muted">
        <div className="flex min-w-0 items-center gap-2">
          <span className="size-1.5 rounded-full bg-status-emerald" />
          <span className="truncate font-mono text-text-primary">{title}</span>
          {readOnly.map((root) => (
            <span key={root.id} className="truncate text-[10.5px]">
              {t("chatIde.pty.readOnly", { label: root.label })}
            </span>
          ))}
        </div>
        <div className="flex items-center gap-1">
          <Button
            type="button"
            size="xs"
            variant="ghost"
            className="text-text-muted hover:bg-surface-interactive hover:text-text-primary"
            aria-label={t("chatIde.pty.search")}
            data-testid="chat-ide-pty-search"
            onClick={() => setSearchOpen((own) => !own)}
          >
            <Search className="size-3" aria-hidden />
          </Button>
          <Button
            type="button"
            size="xs"
            variant="ghost"
            className="text-text-muted hover:bg-surface-interactive hover:text-text-primary"
            aria-label={t("chatIde.pty.add")}
            data-testid="chat-ide-pty-add"
            onClick={() =>
              open.mutate(
                { place: { type: "card", projectId, cardId } },
                { onSuccess: (opened) => setActiveId(opened.id) },
              )
            }
          >
            <Plus className="size-3" aria-hidden />
          </Button>
          <Button
            type="button"
            size="xs"
            variant="ghost"
            className="text-text-muted hover:bg-surface-interactive hover:text-text-primary"
            aria-label={t("ide.layout.split")}
            data-testid="chat-ide-pty-split"
            onClick={() => split(cardId, "right", { kind: "diff", cardId, path: null })}
          >
            {t("ide.layout.splitShort")}
          </Button>
          <Button
            type="button"
            size="xs"
            variant="ghost"
            className="text-text-muted hover:bg-surface-interactive hover:text-text-primary"
            aria-label={t("chatIde.pty.close")}
            data-testid="chat-ide-pty-trash"
            disabled={!active}
            onClick={() => {
              if (active) {
                close.mutate(active.id);
              }
            }}
          >
            <Trash2 className="size-3" aria-hidden />
          </Button>
        </div>
      </div>
      {searchOpen ? (
        <div className="border-b border-border-hairline px-3 py-1">
          <Input
            value={search}
            onChange={(event) => setSearch(event.target.value)}
            placeholder={t("chatIde.pty.searchPlaceholder")}
            aria-label={t("chatIde.pty.search")}
            data-testid="chat-ide-pty-search-input"
          />
        </div>
      ) : null}
      {cardTerminals.length > 1 ? (
        <div className="flex gap-1 px-3 py-1">
          {cardTerminals.map((own, index) => (
            <Button
              key={own.id}
              type="button"
              size="xs"
              variant={own.id === active?.id ? "default" : "outline"}
              onClick={() => setActiveId(own.id)}
            >
              {t("chatIde.pty.nth", { n: index + 1 })}
            </Button>
          ))}
        </div>
      ) : null}
      {active ? (
        <ChatIdePtyScreen terminalId={active.id} title={title} search={search} onSize={onSize} />
      ) : (
        <ShellEmptyState
          testId="chat-ide-pty-empty"
          icon={SquareTerminal}
          title={t("chatIde.pty.emptyTitle")}
          description={t("chatIde.pty.empty")}
          tiles={[
            {
              id: "open",
              label: t("chatIde.pty.add"),
              icon: Plus,
              testId: "chat-ide-pty-empty-open",
              onSelect: () =>
                open.mutate(
                  { place: { type: "card", projectId, cardId } },
                  { onSuccess: (opened) => setActiveId(opened.id) },
                ),
            },
          ]}
        />
      )}
      <div className="flex h-7 shrink-0 items-center justify-between border-t border-border-hairline px-3 text-[10.5px] text-text-muted">
        <span data-testid="chat-ide-pty-footer">
          {t("chatIde.pty.footer", { cols: size.cols, rows: size.rows })}
        </span>
        <button type="button" className="text-accent-brand" onClick={onChat}>
          {t("chatIde.pty.switchChat")}
        </button>
      </div>
    </div>
  );
}
