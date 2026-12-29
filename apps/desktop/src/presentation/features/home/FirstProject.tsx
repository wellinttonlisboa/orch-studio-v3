import { useState } from "react";
import { useTranslation } from "react-i18next";
import { AgentsZone } from "@/presentation/features/agent-updates/AgentsZone";
import { HomeGreeting } from "@/presentation/features/home/HomeGreeting";
import { CloneRepositoryDialog } from "@/presentation/features/projects/add/CloneRepositoryDialog";
import { OpenFolderDialog } from "@/presentation/features/projects/add/OpenFolderDialog";
import { PrepareFolderDialog } from "@/presentation/features/projects/add/PrepareFolderDialog";
import { ProjectStartActionCards } from "@/presentation/features/projects/start/ProjectStartActionCards";
import type { ProjectStartWay } from "@/presentation/features/projects/start/projectStartWays";

/** Without a project nothing else can be done: the ways to have one, and what is here already. */
export function FirstProject() {
  const { t } = useTranslation();
  const [way, setWay] = useState<ProjectStartWay | null>(null);
  const close = () => setWay(null);
  return (
    <div className="mx-auto max-w-6xl space-y-6 pt-3" data-testid="home-first-project">
      <HomeGreeting />
      <header className="space-y-0.5 pt-1">
        <h2 className="text-base font-semibold">{t("home.first.title")}</h2>
        <p className="text-[13px] text-text-secondary">{t("home.first.text")}</p>
      </header>
      <ProjectStartActionCards
        variant="row"
        onSelect={setWay}
        testIdFor={(id) => `home-first-${id}`}
      />
      <AgentsZone />
      <OpenFolderDialog open={way === "open"} onClose={close} />
      <CloneRepositoryDialog open={way === "clone"} onClose={close} />
      <PrepareFolderDialog open={way === "new"} onClose={close} />
    </div>
  );
}
