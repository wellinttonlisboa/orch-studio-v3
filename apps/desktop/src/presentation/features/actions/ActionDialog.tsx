import { useId, useState } from "react";
import { useTranslation } from "react-i18next";
import { useSaveProjectAction } from "@/application/useCases/projectAction/useSaveProjectAction";
import {
  ACTION_ICONS,
  type ActionOwner,
  type ProjectActionDraft,
  SHORTCUT_DIGITS,
} from "@/domain/projectAction/projectAction";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { Label } from "@/presentation/components/ui/label";
import { Segmented } from "@/presentation/components/ui/segmented";
import { Switch } from "@/presentation/components/ui/switch";
import { ActionGlyph } from "@/presentation/features/actions/ActionGlyph";
import { FormField } from "@/presentation/features/settings/FormField";
import { formatChordLabel } from "@/presentation/lib/keyboardChord";

const NO_SHORTCUT = "none";
const OWNERS: ActionOwner[] = ["team", "person"];

type ActionDialogProps = {
  projectId: string;
  action: ProjectActionDraft;
  isNew: boolean;
  onClose: () => void;
};

/** Form of an action. */
export function ActionDialog({ projectId, action, isNew, onClose }: ActionDialogProps) {
  const { t } = useTranslation();
  const id = useId();
  const save = useSaveProjectAction(projectId);
  const [draft, setDraft] = useState(action);
  const change = (own: Partial<ProjectActionDraft>) => setDraft({ ...draft, ...own });
  const name = draft.name.trim();
  const command = draft.command.trim();
  const ready = name !== "" && command !== "" && !save.isPending;
  const choices = [
    { key: "main", label: t("actions.main"), text: t("actions.mainText") },
    { key: "onNewCopy", label: t("actions.onNewCopy"), text: t("actions.onNewCopyText") },
  ] as const;
  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent aria-describedby={undefined} data-testid="action-form">
        <form
          className="space-y-4"
          onSubmit={(event) => {
            event.preventDefault();
            if (ready) {
              save.mutate({ ...draft, name, command }, { onSuccess: onClose });
            }
          }}
        >
          <DialogHeader>
            <DialogTitle>{t(isNew ? "actions.new" : "actions.edit")}</DialogTitle>
          </DialogHeader>
          <div className="grid items-start gap-3 sm:grid-cols-[minmax(0,1fr)_9rem]">
            <FormField
              label={t("settings.commands.name")}
              value={draft.name}
              onChange={(own) => change({ name: own })}
              testId="action-name"
            />
            <FormField
              label={t("actions.shortcut")}
              value={draft.shortcut === null ? NO_SHORTCUT : String(draft.shortcut)}
              options={[
                { value: NO_SHORTCUT, label: t("actions.noShortcut") },
                ...SHORTCUT_DIGITS.map((digit) => ({
                  value: String(digit),
                  label: formatChordLabel(`alt+${digit}`),
                })),
              ]}
              onChange={(own) => change({ shortcut: own === NO_SHORTCUT ? null : Number(own) })}
            />
          </div>
          <fieldset className="flex gap-1.5" aria-label={t("actions.icon")}>
            {ACTION_ICONS.map((icon) => (
              <Button
                key={icon}
                type="button"
                size="icon-sm"
                variant={icon === draft.icon ? "secondary" : "ghost"}
                aria-label={t(`actions.icon.${icon}`)}
                aria-pressed={icon === draft.icon}
                className={icon === draft.icon ? "ring-1 ring-accent-brand" : undefined}
                onClick={() => change({ icon })}
              >
                <ActionGlyph icon={icon} />
              </Button>
            ))}
          </fieldset>
          <FormField
            label={t("settings.commands.command")}
            value={draft.command}
            onChange={(own) => change({ command: own })}
            mono
            testId="action-command"
          />
          {choices.map(({ key, label, text }) => (
            <div key={key} className="flex items-start gap-3">
              <Switch
                id={`${id}-${key}`}
                className="mt-0.5"
                aria-describedby={`${id}-${key}-text`}
                checked={draft[key]}
                onCheckedChange={(own) => change({ [key]: own })}
              />
              <div className="space-y-0.5">
                <Label htmlFor={`${id}-${key}`}>{label}</Label>
                <p id={`${id}-${key}-text`} className="text-[13px] text-text-secondary">
                  {text}
                </p>
              </div>
            </div>
          ))}
          <div className="flex flex-wrap items-center gap-3">
            <div className="flex-1 space-y-0.5">
              <p className="text-sm font-medium">{t("actions.owner")}</p>
              <p className="text-[13px] text-text-secondary">
                {t(`actions.ownerText.${draft.owner}`)}
              </p>
            </div>
            <Segmented<ActionOwner>
              label={t("actions.owner")}
              value={draft.owner}
              onChange={(owner) => change({ owner })}
              options={OWNERS.map((value) => ({ value, label: t(`actions.owner.${value}`) }))}
              data-testid="action-owner"
            />
          </div>
          <DialogFooter>
            <Button type="button" variant="outline" onClick={onClose}>
              {t("common.cancel")}
            </Button>
            <Button type="submit" disabled={!ready} data-testid="action-save">
              {t(isNew ? "actions.create" : "settings.commands.save")}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
