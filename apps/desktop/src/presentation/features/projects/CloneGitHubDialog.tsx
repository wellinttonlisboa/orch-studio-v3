import { Link } from "@tanstack/react-router";
import { type FormEvent, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { usePickProjectDirectory } from "@/application/useCases/usePickProjectDirectory";
import { useProjectCatalogMutations } from "@/application/useCases/useProjectCatalogMutations";
import type { Project } from "@/domain/project/project";
import { Button } from "@/presentation/components/ui/button";
import { Checkbox } from "@/presentation/components/ui/checkbox";
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import { useErrorText } from "@/presentation/hooks/useErrorText";

type Props = {
  open: boolean;
  onClose: () => void;
  onSuccess: (project: Project) => void;
};

export function CloneGitHubDialog({ open, onClose, onSuccess }: Props) {
  const { t } = useTranslation();
  const { cloneGitHubProject } = useProjectCatalogMutations();
  const { supportsPicker, pickDirectory } = usePickProjectDirectory();
  const [repo, setRepo] = useState("");
  const [destinationDir, setDestinationDir] = useState("");
  const [displayName, setDisplayName] = useState("");
  const [initializeOrch, setInitializeOrch] = useState(true);
  const [repoError, setRepoError] = useState(false);
  const [cloneError, setCloneError] = useState<string | null>(null);
  const [clonedProject, setClonedProject] = useState<Project | null>(null);

  useEffect(() => {
    if (!open) {
      setRepo("");
      setDestinationDir("");
      setDisplayName("");
      setInitializeOrch(true);
      setRepoError(false);
      setCloneError(null);
      setClonedProject(null);
    }
  }, [open]);

  const errorText = useErrorText();

  const onSubmit = async (event: FormEvent) => {
    event.preventDefault();
    const trimmedRepo = repo.trim();
    if (!trimmedRepo) {
      setRepoError(true);
      return;
    }
    setRepoError(false);
    setCloneError(null);
    const trimmedDest = destinationDir.trim();
    if (!trimmedDest) {
      return;
    }
    try {
      const result = await cloneGitHubProject.mutateAsync({
        repo: trimmedRepo,
        destinationDir: trimmedDest,
        displayName: displayName.trim() || undefined,
        initializeOrch,
      });
      setClonedProject(result.project);
      onSuccess(result.project);
    } catch (error) {
      setCloneError(errorText(error, "projects.clone.failed"));
    }
  };

  const onBrowse = async () => {
    const picked = await pickDirectory();
    if (picked) {
      setDestinationDir(picked);
    }
  };

  const handleClose = () => {
    onClose();
  };

  return (
    <Dialog
      open={open}
      onOpenChange={(next) => {
        if (!next) {
          handleClose();
        }
      }}
    >
      <DialogContent showCloseButton={false} aria-describedby={undefined}>
        <form className="space-y-4" onSubmit={onSubmit}>
          <DialogHeader>
            <DialogTitle id="clone-github-title">{t("projects.clone.title")}</DialogTitle>
          </DialogHeader>
          <div className="space-y-2">
            <Label htmlFor="clone-repo">{t("projects.clone.repoLabel")}</Label>
            <Input
              id="clone-repo"
              data-testid="clone-github-repo"
              value={repo}
              onChange={(event) => {
                setRepo(event.target.value);
                if (repoError) {
                  setRepoError(false);
                }
                if (cloneError) {
                  setCloneError(null);
                }
              }}
              placeholder={t("projects.clone.repoPlaceholder")}
              aria-invalid={repoError}
            />
            {repoError ? (
              <p className="text-xs text-destructive">{t("projects.clone.repoRequired")}</p>
            ) : null}
          </div>
          <div className="space-y-2">
            <Label htmlFor="clone-destination">{t("projects.clone.destinationLabel")}</Label>
            <div className="flex gap-2">
              <Input
                id="clone-destination"
                className="min-w-0 flex-1"
                value={destinationDir}
                onChange={(event) => setDestinationDir(event.target.value)}
                placeholder={t("projects.clone.destinationPlaceholder")}
                required
              />
              {supportsPicker ? (
                <Button type="button" variant="outline" onClick={() => void onBrowse()}>
                  {t("projects.register.browse")}
                </Button>
              ) : null}
            </div>
          </div>
          <div className="space-y-2">
            <Label htmlFor="clone-display-name">{t("projects.clone.displayNameLabel")}</Label>
            <Input
              id="clone-display-name"
              value={displayName}
              onChange={(event) => setDisplayName(event.target.value)}
              placeholder={t("projects.register.displayNamePlaceholder")}
            />
          </div>
          <div className="flex items-center gap-2">
            <Checkbox
              id="clone-init-orch"
              checked={initializeOrch}
              onCheckedChange={(checked) => setInitializeOrch(checked === true)}
            />
            <Label htmlFor="clone-init-orch" className="font-normal">
              {t("projects.clone.initializeOrch")}
            </Label>
          </div>
          {cloneError ? (
            <p className="text-sm text-destructive" role="alert" data-testid="clone-github-error">
              {cloneError}
            </p>
          ) : null}
          {clonedProject?.healthStatus === "needs_setup" ? (
            <p className="text-sm text-text-secondary">
              {t("projects.clone.doctorHint")}{" "}
              <Link to="/doctor" className="text-primary underline underline-offset-4">
                {t("projects.clone.doctorLink")}
              </Link>
            </p>
          ) : null}
          <DialogFooter className="gap-2 sm:gap-0">
            <Button
              type="button"
              variant="outline"
              data-testid="clone-github-cancel"
              onClick={handleClose}
            >
              {t("action.cancel")}
            </Button>
            <Button
              type="submit"
              data-testid="clone-github-submit"
              disabled={cloneGitHubProject.isPending}
              animatedIcon="plus"
            >
              {t("projects.clone.submit")}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
