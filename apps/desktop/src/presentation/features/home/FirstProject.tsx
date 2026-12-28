import { FolderOpen, FolderPlus, GitBranch, type LucideIcon } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import { AgentsZone } from "@/presentation/features/agent-updates/AgentsZone";
import { HomeGreeting } from "@/presentation/features/home/HomeGreeting";
import { HomeFrame } from "@/presentation/features/home/HomeZone";
import { CloneRepositoryDialog } from "@/presentation/features/projects/add/CloneRepositoryDialog";
import { OpenFolderDialog } from "@/presentation/features/projects/add/OpenFolderDialog";
import { PrepareFolderDialog } from "@/presentation/features/projects/add/PrepareFolderDialog";

type Way = "open" | "clone" | "new";

const WAYS: { id: Way; icon: LucideIcon }[] = [
  { id: "open", icon: FolderOpen },
  { id: "clone", icon: GitBranch },
  { id: "new", icon: FolderPlus },
];

/** Without a project nothing else can be done: the ways to have one, and what is here already. */
export function FirstProject() {
  const { t } = useTranslation();
  const [way, setWay] = useState<Way | null>(null);
  const close = () => setWay(null);
  return (
    <div className="mx-auto max-w-6xl space-y-6 pt-3" data-testid="home-first-project">
      <HomeGreeting />
      <header className="space-y-0.5 pt-1">
        <h2 className="text-base font-semibold">{t("home.first.title")}</h2>
        <p className="text-[13px] text-text-secondary">{t("home.first.text")}</p>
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
      <OpenFolderDialog open={way === "open"} onClose={close} />
      <CloneRepositoryDialog open={way === "clone"} onClose={close} />
      <PrepareFolderDialog open={way === "new"} onClose={close} />
    </div>
  );
}
