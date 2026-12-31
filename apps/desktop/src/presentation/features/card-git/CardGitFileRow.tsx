import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { CardGitFile } from "@/domain/cardGit/cardGitFile";
import { Checkbox } from "@/presentation/components/ui/checkbox";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/presentation/components/ui/dropdown-menu";
import { cn } from "@/presentation/lib/cn";

type CardGitFileRowProps = {
  file: CardGitFile;
  selected: boolean;
  onSelect: () => void;
  onToggle: () => void;
  onDiscard?: () => void;
};

/** One file in the staged, unstaged, or untracked list. */
export function CardGitFileRow({
  file,
  selected,
  onSelect,
  onToggle,
  onDiscard,
}: CardGitFileRowProps) {
  const { t } = useTranslation();
  const [menuOpen, setMenuOpen] = useState(false);
  const name = file.path.split("/").at(-1) ?? file.path;
  const staged = file.area === "staged";
  const letter =
    file.area === "untracked" ? t("cardGit.letter.untracked") : t("cardGit.letter.modified");

  return (
    <li
      className={cn(
        "flex items-center gap-2 px-2 py-1 text-xs",
        selected && "bg-surface-interactive",
      )}
      onContextMenu={(event) => {
        if (!onDiscard) {
          return;
        }
        event.preventDefault();
        setMenuOpen(true);
      }}
    >
      <Checkbox
        checked={staged}
        onCheckedChange={() => onToggle()}
        aria-label={
          staged
            ? t("cardGit.unstageFile", { path: file.path })
            : t("cardGit.stageFile", { path: file.path })
        }
      />
      <button type="button" className="min-w-0 flex-1 truncate text-left" onClick={onSelect}>
        {name}
      </button>
      <span className="font-mono text-status-emerald">
        {t("board.card.additions", { count: file.additions })}
      </span>
      <span className="font-mono text-status-rose">
        {t("board.card.deletions", { count: file.deletions })}
      </span>
      <span className="w-3 text-center font-mono text-text-secondary">{letter}</span>
      {onDiscard ? (
        <DropdownMenu open={menuOpen} onOpenChange={setMenuOpen}>
          <DropdownMenuTrigger
            className="sr-only"
            aria-label={t("cardGit.discardFileAction", { path: file.path })}
          >
            {t("cardGit.discard")}
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end">
            <DropdownMenuItem variant="destructive" onClick={onDiscard}>
              {t("cardGit.discard")}
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      ) : null}
    </li>
  );
}
