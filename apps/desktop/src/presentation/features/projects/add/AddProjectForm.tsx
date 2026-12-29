import type { LucideIcon } from "lucide-react";
import type { FormEvent, ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import { DialogDescription, DialogTitle } from "@/presentation/components/ui/dialog";
import { Spinner } from "@/presentation/components/ui/spinner";

type AddProjectFormProps = {
  icon: LucideIcon;
  title: string;
  text: string;
  action: string;
  /** What the action says while it works. */
  busyAction: string;
  busy: boolean;
  /** Whether there is what it needs. */
  ready: boolean;
  onSubmit: () => void;
  onClose: () => void;
  children: ReactNode;
};

/** Every way to bring a project in looks the same: what it is, its fields, and the action. */
export function AddProjectForm(props: AddProjectFormProps) {
  const { icon: Icon, title, text, action, busyAction, busy, ready, onSubmit, onClose } = props;
  const { t } = useTranslation();
  const submit = (event: FormEvent) => {
    event.preventDefault();
    if (ready && !busy) {
      onSubmit();
    }
  };
  return (
    <form onSubmit={submit} noValidate>
      <div className="space-y-4 p-5">
        <header className="flex items-center gap-3">
          <span
            className="grid size-8 shrink-0 place-items-center rounded-lg bg-accent-muted text-accent-brand-bright"
            data-testid="add-project-dialog-icon"
          >
            <Icon className="size-4" aria-hidden />
          </span>
          <div className="min-w-0">
            <DialogTitle className="text-base">{title}</DialogTitle>
            <DialogDescription className="text-xs">{text}</DialogDescription>
          </div>
        </header>
        {props.children}
      </div>
      <footer className="flex justify-end gap-2.5 border-t border-border-hairline bg-surface-docked/50 px-5 py-3">
        <Button variant="docked" onClick={onClose} data-testid="add-project-cancel">
          {t(busy ? "ui.dialog.close" : "action.cancel")}
        </Button>
        <Button type="submit" disabled={!ready || busy} data-testid="add-project-submit">
          {busy ? <Spinner className="text-current" /> : <Icon aria-hidden />}
          {busy ? busyAction : action}
        </Button>
      </footer>
    </form>
  );
}
