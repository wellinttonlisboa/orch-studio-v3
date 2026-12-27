import { Pencil, Trash2 } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Switch } from "@/presentation/components/ui/switch";

type CommandRowProps = {
  name: string;
  command: string;
  /** When it runs. */
  when: string;
  badges?: ReactNode;
  enabled: boolean;
  /** False for one that came with the repository and that nobody here let run yet. */
  confirmed: boolean;
  /** Without these, the row only shows the command. */
  actions?: {
    onToggle: (enabled: boolean) => void;
    onConfirm: () => void;
    onEdit: () => void;
    onDelete: () => void;
    disabled: boolean;
  };
  testId: string;
};

/** A command that the app runs. The whole text is in sight: the person decides by reading it. */
export function CommandRow({
  name,
  command,
  when,
  badges,
  enabled,
  confirmed,
  actions,
  testId,
}: CommandRowProps) {
  const { t } = useTranslation();
  return (
    <div className="flex flex-wrap items-center gap-x-3 gap-y-2 px-4 py-2.5" data-testid={testId}>
      <div className="min-w-48 flex-1">
        <p className="text-sm font-medium">{name}</p>
        <code className="block break-all whitespace-pre-wrap text-[13px] text-text-secondary">
          {command}
        </code>
        {confirmed ? null : (
          <p className="text-[13px] text-status-amber">{t("settings.commands.waiting")}</p>
        )}
      </div>
      <Badge variant="outline">{when}</Badge>
      {badges}
      {actions ? (
        <>
          <Button
            type="button"
            size="icon-sm"
            variant="ghost"
            aria-label={t("settings.commands.editOf", { name })}
            disabled={actions.disabled}
            onClick={actions.onEdit}
          >
            <Pencil aria-hidden />
          </Button>
          <Button
            type="button"
            size="icon-sm"
            variant="ghost"
            aria-label={t("settings.commands.deleteOf", { name })}
            disabled={actions.disabled}
            data-testid={`${testId}-delete`}
            onClick={actions.onDelete}
          >
            <Trash2 aria-hidden />
          </Button>
          {confirmed ? (
            <Switch
              aria-label={name}
              checked={enabled}
              disabled={actions.disabled}
              onCheckedChange={actions.onToggle}
            />
          ) : (
            <Button
              type="button"
              size="sm"
              disabled={actions.disabled}
              data-testid={`${testId}-confirm`}
              onClick={actions.onConfirm}
            >
              {t("settings.commands.confirm")}
            </Button>
          )}
        </>
      ) : enabled ? null : (
        <Badge variant="outline">{t("settings.commands.off")}</Badge>
      )}
    </div>
  );
}
