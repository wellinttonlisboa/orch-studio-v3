import { FolderOpen, FolderPlus, GitBranch, type LucideIcon } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { RegisterProjectDialog } from "@/presentation/components/RegisterProjectDialog";
import { StartProjectDialog } from "@/presentation/components/StartProjectDialog";
import { Button } from "@/presentation/components/ui/button";
import { AgentsZone } from "@/presentation/features/agent-updates/AgentsZone";
import { HomeFrame } from "@/presentation/features/home/HomeZone";
import { CloneGitHubDialog } from "@/presentation/features/projects/CloneGitHubDialog";
import { useUiStore } from "@/stores/uiStore";

type Way = "open" | "clone" | "new";

const WAYS: { id: Way; icon: LucideIcon }[] = [
  { id: "open", icon: FolderOpen },
  { id: "clone", icon: GitBranch },
  { id: "new", icon: FolderPlus },
];

/** Without a project nothing else can be done: the ways to have one, and what is here already. */
export function FirstProject() {
  const { t } = useTranslation();
  const setActiveProjectId = useUiStore((s) => s.setActiveProjectId);
  const [way, setWay] = useState<Way | null>(null);
  const close = () => setWay(null);
  return (
    <div className="mx-auto max-w-6xl space-y-6 pt-3" data-testid="home-first-project">
      <header className="space-y-1">
        <h2 className="text-2xl font-bold tracking-tight">{t("home.first.title")}</h2>
        <p className="text-sm text-text-secondary">{t("home.first.text")}</p>
      </header>
      <div className="grid gap-3.5 md:grid-cols-3">
        {WAYS.map(({ id, icon: Icon }, place) => (
          <HomeFrame key={id} className="flex flex-col items-start gap-3 p-4">
            <span className="grid size-8 place-items-center rounded-lg bg-accent-muted text-accent-brand-bright">
              <Icon className="size-4" aria-hidden />
            </span>
            <div className="flex-1 space-y-1">
              <h3 className="text-sm font-semibold">{t(`home.first.${id}.title`)}</h3>
              <p className="text-[13px] text-text-secondary">{t(`home.first.${id}.text`)}</p>
            </div>
            <Button
              size="sm"
              variant={place === 0 ? "default" : "docked"}
              onClick={() => setWay(id)}
              data-testid={`home-first-${id}`}
            >
              {t(`home.first.${id}.action`)}
            </Button>
          </HomeFrame>
        ))}
      </div>
      <AgentsZone />
      <RegisterProjectDialog open={way === "open"} onClose={close} />
      <CloneGitHubDialog
        open={way === "clone"}
        onClose={close}
        onSuccess={(project) => setActiveProjectId(project.id)}
      />
      <StartProjectDialog open={way === "new"} onClose={close} />
    </div>
  );
}
