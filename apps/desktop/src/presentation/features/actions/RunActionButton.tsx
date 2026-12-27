import { useNavigate } from "@tanstack/react-router";
import { ChevronDown, Plus, Settings2 } from "lucide-react";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useActionsOfProject } from "@/application/useCases/projectAction/useActionsOfProject";
import {
  mainAction,
  newAction,
  type ProjectAction,
  type ProjectActionDraft,
} from "@/domain/projectAction/projectAction";
import { Button } from "@/presentation/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/presentation/components/ui/dropdown-menu";
import { Kbd } from "@/presentation/components/ui/kbd";
import { ActionDialog } from "@/presentation/features/actions/ActionDialog";
import { ActionGlyph } from "@/presentation/features/actions/ActionGlyph";
import { TrustActionDialog } from "@/presentation/features/actions/TrustActionDialog";
import { useActionRunner } from "@/presentation/features/actions/useActionRunner";
import { useBottomTerminals } from "@/presentation/features/bottom-panel/useBottomTerminals";
import { actionDigit, formatChordLabel } from "@/presentation/lib/keyboardChord";

/** Runs the main action of the project in use where the person is, and lists the others. */
export function RunActionButton({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const actions = useActionsOfProject(projectId);
  const { places } = useBottomTerminals();
  const { run, busy, asking } = useActionRunner(projectId);
  const [draft, setDraft] = useState<ProjectActionDraft | null>(null);
  const place = places[0] ?? { type: "project", projectId };
  const main = mainAction(actions);
  const start = (action: ProjectAction) => run(action, place);
  const create = () => setDraft(newAction(`action-${crypto.randomUUID()}`, actions));

  useEffect(() => {
    const press = (event: KeyboardEvent) => {
      const digit = actionDigit(event);
      const action = actions.find((own) => digit !== null && own.shortcut === digit);
      // A dialog in front keeps what is behind it from being used.
      if (action && !document.querySelector("[role=dialog]")) {
        event.preventDefault();
        event.stopPropagation();
        if (!busy) {
          run(action, place);
        }
      }
    };
    // Before the terminal, which would type it.
    window.addEventListener("keydown", press, { capture: true });
    return () => window.removeEventListener("keydown", press, { capture: true });
  }, [actions, busy, place, run]);

  return (
    <>
      {main ? (
        <div className="flex h-[30px] shrink-0 overflow-hidden rounded-lg border border-border-subtle bg-surface-interactive">
          <Button
            size="xs"
            variant="ghost"
            className="h-full max-w-40 rounded-none px-2.5 text-[13px] font-semibold"
            disabled={busy}
            title={main.command}
            aria-label={t("actions.run", { name: main.name })}
            data-testid="run-action"
            onClick={() => start(main)}
          >
            <ActionGlyph icon={main.icon} className="text-status-emerald" />
            <span className="truncate">{main.name}</span>
          </Button>
          <DropdownMenu>
            <DropdownMenuTrigger asChild>
              <Button
                size="icon-xs"
                variant="ghost"
                className="h-full rounded-none border-l border-border-subtle"
                aria-label={t("actions.others")}
                data-testid="run-action-menu"
              >
                <ChevronDown aria-hidden />
              </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" className="w-72">
              {actions.map((own) => (
                <DropdownMenuItem key={own.id} disabled={busy} onSelect={() => start(own)}>
                  <ActionGlyph icon={own.icon} />
                  <span className="min-w-0 flex-1 truncate">{own.name}</span>
                  {own.shortcut === null ? null : (
                    <Kbd>{formatChordLabel(`alt+${own.shortcut}`)}</Kbd>
                  )}
                </DropdownMenuItem>
              ))}
              <DropdownMenuSeparator />
              <DropdownMenuItem onSelect={create}>
                <Plus aria-hidden />
                {t("actions.new")}
              </DropdownMenuItem>
              <DropdownMenuItem
                onSelect={() =>
                  void navigate({
                    to: "/settings",
                    search: { scope: "project", section: "project", setting: "project.actions" },
                  })
                }
              >
                <Settings2 aria-hidden />
                {t("actions.editAll")}
              </DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
        </div>
      ) : (
        <Button
          size="xs"
          variant="ghost"
          className="h-[30px] px-2 text-[13px] text-text-secondary"
          title={t("actions.newText")}
          data-testid="new-action"
          onClick={create}
        >
          <Plus aria-hidden />
          <span className="hidden xl:inline">{t("actions.new")}</span>
          <span className="sr-only xl:hidden">{t("actions.new")}</span>
        </Button>
      )}
      <TrustActionDialog {...asking} />
      {draft ? (
        <ActionDialog projectId={projectId} action={draft} isNew onClose={() => setDraft(null)} />
      ) : null}
    </>
  );
}
