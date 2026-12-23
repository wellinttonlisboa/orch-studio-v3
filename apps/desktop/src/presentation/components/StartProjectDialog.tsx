import { type FormEvent, useState } from "react";
import { useTranslation } from "react-i18next";
import { useAnalyzeProject } from "@/application/useCases/projects/useAnalyzeProject";
import { useInitializeProject } from "@/application/useCases/projects/useInitializeProject";
import { usePickProjectDirectory } from "@/application/useCases/usePickProjectDirectory";
import { Alert, AlertDescription, AlertTitle } from "@/presentation/components/ui/alert";
import { Badge } from "@/presentation/components/ui/badge";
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
import { Separator } from "@/presentation/components/ui/separator";
import { SurfaceCard } from "@/presentation/components/ui/surface-card";
import { useUiStore } from "@/stores/uiStore";

type Props = {
  open: boolean;
  onClose: () => void;
};

export function StartProjectDialog({ open, onClose }: Props) {
  const { t } = useTranslation();
  const analyze = useAnalyzeProject();
  const initialize = useInitializeProject();
  const { supportsPicker, pickDirectory } = usePickProjectDirectory();
  const setActiveProjectId = useUiStore((s) => s.setActiveProjectId);
  const [path, setPath] = useState("");
  const [displayName, setDisplayName] = useState("");
  const [initGit, setInitGit] = useState(false);
  const analysis = analyze.data;

  const onPathChange = (value: string) => {
    setPath(value);
    if (analyze.data) {
      analyze.reset();
    }
  };

  const onAnalyze = async () => {
    const trimmed = path.trim();
    if (!trimmed) {
      return;
    }
    const result = await analyze.mutateAsync(trimmed);
    setInitGit(!result.isGitRepo);
  };

  const onSubmit = async (event: FormEvent) => {
    event.preventDefault();
    const trimmed = path.trim();
    if (!trimmed) {
      return;
    }
    const result = await initialize.mutateAsync({
      path: trimmed,
      displayName: displayName.trim() || undefined,
      initGit,
    });
    setActiveProjectId(result.project.id);
    setPath("");
    setDisplayName("");
    setInitGit(false);
    analyze.reset();
    onClose();
  };

  const onBrowse = async () => {
    const picked = await pickDirectory();
    if (picked) {
      onPathChange(picked);
    }
  };

  const analyzeError =
    analyze.isError && analyze.error instanceof Error ? analyze.error.message : null;
  const initError =
    initialize.isError && initialize.error instanceof Error ? initialize.error.message : null;

  return (
    <Dialog
      open={open}
      onOpenChange={(next) => {
        if (!next) {
          onClose();
        }
      }}
    >
      <DialogContent showCloseButton={false} className="max-w-lg" aria-describedby={undefined}>
        <form className="space-y-4" onSubmit={onSubmit}>
          <DialogHeader>
            <DialogTitle>{t("projects.start.title")}</DialogTitle>
          </DialogHeader>
          {analyzeError ? (
            <Alert variant="destructive">
              <AlertTitle>{t("projects.start.analyzeErrorTitle")}</AlertTitle>
              <AlertDescription>{analyzeError}</AlertDescription>
            </Alert>
          ) : null}
          {initError ? (
            <Alert variant="destructive">
              <AlertTitle>{t("projects.start.initErrorTitle")}</AlertTitle>
              <AlertDescription>{initError}</AlertDescription>
            </Alert>
          ) : null}
          <div className="space-y-2">
            <Label htmlFor="start-project-path">{t("projects.start.pathLabel")}</Label>
            <div className="flex gap-2">
              <Input
                id="start-project-path"
                className="min-w-0 flex-1"
                value={path}
                onChange={(event) => onPathChange(event.target.value)}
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
            <Label htmlFor="start-project-name">{t("projects.start.nameLabel")}</Label>
            <Input
              id="start-project-name"
              value={displayName}
              onChange={(event) => setDisplayName(event.target.value)}
              placeholder={t("projects.register.displayNamePlaceholder")}
            />
          </div>
          <div className="flex flex-wrap gap-2">
            <Button
              type="button"
              variant="secondary"
              size="sm"
              animatedIcon="search"
              disabled={analyze.isPending || !path.trim()}
              onClick={() => void onAnalyze()}
            >
              {analyze.isPending ? t("state.loading") : t("projects.start.analyze")}
            </Button>
          </div>
          {analysis ? (
            <SurfaceCard
              variant="outline"
              padding="sm"
              className="w-full space-y-2 text-left text-sm"
            >
              <p className="font-medium">{t("projects.start.analysisTitle")}</p>
              <Separator />
              <ul className="space-y-1 text-muted-foreground">
                {!analysis.directoryExists ? (
                  <li>
                    {t("projects.start.flag.directory")}:{" "}
                    <Badge variant="destructive" className="normal-case">
                      {t("projects.start.directoryMissing")}
                    </Badge>
                  </li>
                ) : null}
                <li>
                  {t("projects.start.flag.agents")}:{" "}
                  <Badge variant="outline" className="normal-case">
                    {t("projects.start.agentsCount", { count: analysis.detectedAgentsCount })}
                  </Badge>
                </li>
                <li>
                  {t("projects.start.flag.git")}:{" "}
                  <Badge variant="outline" className="normal-case">
                    {analysis.isGitRepo
                      ? (analysis.gitBranch ?? t("projects.start.gitYes"))
                      : t("projects.start.gitNo")}
                  </Badge>
                </li>
                <li>
                  {t("projects.start.flag.orch")}:{" "}
                  <Badge
                    variant={analysis.hasOrchV3 ? "default" : "secondary"}
                    className="normal-case"
                  >
                    {analysis.hasOrchV3 ? t("state.yes") : t("state.no")}
                  </Badge>
                </li>
                <li>
                  {t("projects.start.flag.agentsMd")}:{" "}
                  <Badge
                    variant={analysis.hasAgentsMd ? "default" : "secondary"}
                    className="normal-case"
                  >
                    {analysis.hasAgentsMd ? t("state.yes") : t("state.no")}
                  </Badge>
                </li>
                {analysis.detectedStacks.length > 0 ? (
                  <li className="flex flex-wrap gap-1 pt-1">
                    {analysis.detectedStacks.map((stack) => (
                      <Badge key={stack.id} variant="outline" className="normal-case">
                        {stack.label}
                      </Badge>
                    ))}
                  </li>
                ) : null}
              </ul>
            </SurfaceCard>
          ) : null}
          {analysis && !analysis.isGitRepo ? (
            <div className="flex items-center gap-2 text-sm">
              <Checkbox
                id="start-project-init-git"
                checked={initGit}
                onCheckedChange={(v) => setInitGit(v === true)}
              />
              <Label htmlFor="start-project-init-git">{t("projects.start.initGit")}</Label>
            </div>
          ) : null}
          <DialogFooter>
            <Button type="button" variant="outline" size="sm" onClick={onClose}>
              {t("action.cancel")}
            </Button>
            <Button
              type="submit"
              size="sm"
              animatedIcon="plus"
              disabled={initialize.isPending || !path.trim()}
            >
              {initialize.isPending ? t("state.loading") : t("projects.start.submit")}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
