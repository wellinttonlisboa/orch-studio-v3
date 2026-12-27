import { GitBranch, Monitor, Pencil, Trash2 } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useDeleteProjectAction } from "@/application/useCases/projectAction/useDeleteProjectAction";
import { useSaveProjectAction } from "@/application/useCases/projectAction/useSaveProjectAction";
import { useTrustProjectCommand } from "@/application/useCases/projects/useTrustProjectCommand";
import type { ProjectAction } from "@/domain/projectAction/projectAction";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Kbd } from "@/presentation/components/ui/kbd";
import { ActionGlyph } from "@/presentation/features/actions/ActionGlyph";
import { useDeletedToast } from "@/presentation/features/settings/useDeletedToast";
import { formatChordLabel } from "@/presentation/lib/keyboardChord";

type ProjectActionRowProps = {
  projectId: string;
  action: ProjectAction;
  /** The one of the button. */
  main: boolean;
  onEdit: () => void;
};

/** An action. The whole command is in sight: the person decides by reading it. */
export function ProjectActionRow({ projectId, action, main, onEdit }: ProjectActionRowProps) {
  const { t } = useTranslation();
  const save = useSaveProjectAction(projectId);
  const remove = useDeleteProjectAction(projectId);
  const trust = useTrustProjectCommand(projectId);
  const deleteCommand = useDeletedToast();
  const busy = save.isPending || remove.isPending || trust.isPending;
  const { name, command, owner, shortcut, trusted } = action;
  const Owner = owner === "team" ? GitBranch : Monitor;
  return (
    <div
      className="flex flex-wrap items-center gap-x-3 gap-y-2 px-4 py-2.5"
      data-testid={`project-action-${action.id}`}
    >
      <ActionGlyph icon={action.icon} className="size-4 text-accent-brand-bright" />
      <div className="min-w-48 flex-1">
        <p className="flex flex-wrap items-center gap-2 text-sm font-medium">
          {name}
          {main ? <Badge variant="outline">{t("actions.badge.main")}</Badge> : null}
          {action.onNewCopy ? (
            <Badge variant="outline">{t("actions.badge.onNewCopy")}</Badge>
          ) : null}
        </p>
        <code className="block text-[13px] break-all whitespace-pre-wrap text-text-secondary">
          {command}
        </code>
        {trusted ? null : (
          <p className="text-[13px] text-status-amber">{t("settings.commands.waiting")}</p>
        )}
      </div>
      {shortcut === null ? null : <Kbd>{formatChordLabel(`alt+${shortcut}`)}</Kbd>}
      <span className="flex w-24 items-center gap-1.5 text-[13px] text-text-secondary">
        <Owner className="size-3" aria-hidden />
        {t(`actions.of.${owner}`)}
      </span>
      {trusted ? null : (
        <Button size="sm" disabled={busy} onClick={() => trust.mutate(command)}>
          {t("settings.commands.confirm")}
        </Button>
      )}
      <Button
        size="icon-sm"
        variant="ghost"
        aria-label={t("settings.commands.editOf", { name })}
        disabled={busy}
        onClick={onEdit}
      >
        <Pencil aria-hidden />
      </Button>
      <Button
        size="icon-sm"
        variant="ghost"
        aria-label={t("settings.commands.deleteOf", { name })}
        disabled={busy}
        onClick={() =>
          void deleteCommand({
            told: t("settings.commands.deleted", { name }),
            remove: () => remove.mutateAsync(action.id),
            restore: trusted ? () => save.mutate(action) : null,
          })
        }
      >
        <Trash2 aria-hidden />
      </Button>
    </div>
  );
}
