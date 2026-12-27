import { ChevronDown, Folder, GitBranch, Home, Plus } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { TerminalPlace } from "@/domain/terminal/terminal";
import { Button } from "@/presentation/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/presentation/components/ui/dropdown-menu";

const ICONS = { home: Home, project: Folder, card: GitBranch, conversation: GitBranch } as const;

type NewTerminalMenuProps = {
  /** The closest to the person first. */
  places: TerminalPlace[];
  busy: boolean;
  onOpen: (place: TerminalPlace) => void;
};

/** Opens a terminal where the person is, or in another folder. */
export function NewTerminalMenu({ places, busy, onOpen }: NewTerminalMenuProps) {
  const { t } = useTranslation();
  return (
    <>
      <Button
        size="icon-xs"
        variant="ghost"
        disabled={busy}
        aria-label={t("terminal.new")}
        title={t("terminal.new")}
        data-testid="terminal-new"
        onClick={() => places[0] && onOpen(places[0])}
      >
        <Plus aria-hidden />
      </Button>
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button
            size="icon-xs"
            variant="ghost"
            disabled={busy}
            aria-label={t("terminal.pickFolder")}
            title={t("terminal.pickFolder")}
          >
            <ChevronDown aria-hidden />
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="start">
          {places.map((place) => {
            const Icon = ICONS[place.type];
            return (
              <DropdownMenuItem key={place.type} onSelect={() => onOpen(place)}>
                <Icon aria-hidden />
                {t(`terminal.place.${place.type}`)}
              </DropdownMenuItem>
            );
          })}
        </DropdownMenuContent>
      </DropdownMenu>
    </>
  );
}
