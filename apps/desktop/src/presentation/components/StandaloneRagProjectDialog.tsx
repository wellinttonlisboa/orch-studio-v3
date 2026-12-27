import { type FormEvent, useState } from "react";
import { useTranslation } from "react-i18next";
import { useCreateStandaloneRagProject } from "@/application/useCases/rag/useCreateStandaloneRagProject";
import { usePickProjectDirectory } from "@/application/useCases/usePickProjectDirectory";
import { Alert, AlertDescription, AlertTitle } from "@/presentation/components/ui/alert";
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
import { useUiStore } from "@/stores/uiStore";

type Props = {
  open: boolean;
  onClose: () => void;
};

export function StandaloneRagProjectDialog({ open, onClose }: Props) {
  const { t } = useTranslation();
  const create = useCreateStandaloneRagProject();
  const { supportsPicker, pickDirectory } = usePickProjectDirectory();
  const setActiveProjectId = useUiStore((s) => s.setActiveProjectId);
  const [parentPath, setParentPath] = useState("");
  const [folderName, setFolderName] = useState("");
  const [displayName, setDisplayName] = useState("");
  const [initGit, setInitGit] = useState(false);

  const errorText = useErrorText();
  const createError = create.isError ? errorText(create.error) : null;

  const onSubmit = async (event: FormEvent) => {
    event.preventDefault();
    const parent = parentPath.trim();
    const folder = folderName.trim();
    if (!parent || !folder) {
      return;
    }
    try {
      const result = await create.mutateAsync({
        parentPath: parent,
        folderName: folder,
        displayName: displayName.trim() || undefined,
        initGit,
      });
      setActiveProjectId(result.projectId);
      setParentPath("");
      setFolderName("");
      setDisplayName("");
      setInitGit(false);
      onClose();
    } catch {
      // mutation error surfaced below
    }
  };

  const onBrowse = async () => {
    const picked = await pickDirectory();
    if (picked) {
      setParentPath(picked);
    }
  };

  return (
    <Dialog open={open} onOpenChange={(next) => !next && onClose()}>
      <DialogContent>
        <form onSubmit={onSubmit}>
          <DialogHeader>
            <DialogTitle>{t("projects.standaloneRag.title")}</DialogTitle>
          </DialogHeader>
          {createError ? (
            <Alert variant="destructive">
              <AlertTitle>{t("projects.standaloneRag.errorTitle")}</AlertTitle>
              <AlertDescription>{createError}</AlertDescription>
            </Alert>
          ) : null}
          <div className="space-y-3 py-2">
            <div className="space-y-2">
              <Label htmlFor="rag-parent-path">{t("projects.standaloneRag.parentPath")}</Label>
              <div className="flex gap-2">
                <Input
                  id="rag-parent-path"
                  required
                  value={parentPath}
                  onChange={(e) => setParentPath(e.target.value)}
                />
                {supportsPicker ? (
                  <Button type="button" variant="outline" onClick={() => void onBrowse()}>
                    {t("projects.register.browse")}
                  </Button>
                ) : null}
              </div>
            </div>
            <div className="space-y-2">
              <Label htmlFor="rag-folder-name">{t("projects.standaloneRag.folderName")}</Label>
              <Input
                id="rag-folder-name"
                required
                value={folderName}
                onChange={(e) => setFolderName(e.target.value)}
              />
            </div>
            <div className="space-y-2">
              <Label htmlFor="rag-display-name">{t("projects.standaloneRag.displayName")}</Label>
              <Input
                id="rag-display-name"
                value={displayName}
                onChange={(e) => setDisplayName(e.target.value)}
              />
            </div>
            <div className="flex items-center gap-2">
              <Checkbox
                id="rag-init-git"
                checked={initGit}
                onCheckedChange={(checked) => setInitGit(checked === true)}
              />
              <Label htmlFor="rag-init-git">{t("projects.standaloneRag.initGit")}</Label>
            </div>
          </div>
          <DialogFooter>
            <Button type="button" variant="outline" onClick={onClose}>
              {t("action.cancel")}
            </Button>
            <Button type="submit" disabled={create.isPending} animatedIcon="plus">
              {t("projects.standaloneRag.submit")}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
