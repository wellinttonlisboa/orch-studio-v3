import { type FormEvent, useState } from "react";
import { useTranslation } from "react-i18next";
import { usePickProjectDirectory } from "@/application/useCases/usePickProjectDirectory";
import { useRegisterProject } from "@/application/useCases/useRegisterProject";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { Input } from "@/presentation/components/ui/input";
import { useUiStore } from "@/stores/uiStore";

type Props = {
  open: boolean;
  onClose: () => void;
};

export function RegisterProjectDialog({ open, onClose }: Props) {
  const { t } = useTranslation();
  const register = useRegisterProject();
  const { supportsPicker, pickDirectory } = usePickProjectDirectory();
  const setActiveProjectId = useUiStore((s) => s.setActiveProjectId);
  const [path, setPath] = useState("");
  const [displayName, setDisplayName] = useState("");

  const onSubmit = async (event: FormEvent) => {
    event.preventDefault();
    const trimmed = path.trim();
    if (!trimmed) {
      return;
    }
    const project = await register.mutateAsync({
      path: trimmed,
      displayName: displayName.trim() || undefined,
    });
    setActiveProjectId(project.id);
    setPath("");
    setDisplayName("");
    onClose();
  };

  const onBrowse = async () => {
    const picked = await pickDirectory();
    if (picked) {
      setPath(picked);
    }
  };

  return (
    <Dialog
      open={open}
      onOpenChange={(next) => {
        if (!next) {
          onClose();
        }
      }}
    >
      <DialogContent showCloseButton={false} aria-describedby={undefined}>
        <form className="space-y-4" onSubmit={onSubmit}>
          <DialogHeader>
            <DialogTitle id="register-project-title">{t("projects.register.title")}</DialogTitle>
          </DialogHeader>
          <div className="space-y-2">
            <label
              className="block text-xs text-[var(--color-text-secondary)]"
              htmlFor="project-path"
            >
              {t("projects.register.pathLabel")}
            </label>
            <div className="flex gap-2">
              <Input
                id="project-path"
                className="min-w-0 flex-1"
                value={path}
                onChange={(event) => setPath(event.target.value)}
                placeholder={t("projects.register.pathPlaceholder")}
                required
              />
              {supportsPicker ? (
                <Button
                  type="button"
                  variant="outline"
                  size="sm"
                  animatedIcon="folder"
                  onClick={() => void onBrowse()}
                >
                  {t("projects.register.browse")}
                </Button>
              ) : null}
            </div>
          </div>
          <div className="space-y-2">
            <label
              className="block text-xs text-[var(--color-text-secondary)]"
              htmlFor="project-display-name"
            >
              {t("projects.register.displayNameLabel")}
            </label>
            <Input
              id="project-display-name"
              value={displayName}
              onChange={(event) => setDisplayName(event.target.value)}
              placeholder={t("projects.register.displayNamePlaceholder")}
            />
          </div>
          <DialogFooter>
            <Button type="button" variant="outline" size="sm" onClick={onClose}>
              {t("action.cancel")}
            </Button>
            <Button type="submit" size="sm" animatedIcon="plus" disabled={register.isPending}>
              {register.isPending ? t("state.loading") : t("projects.register.submit")}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
