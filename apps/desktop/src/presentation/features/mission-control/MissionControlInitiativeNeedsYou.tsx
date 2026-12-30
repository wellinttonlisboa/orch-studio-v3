import { useNavigate } from "@tanstack/react-router";
import { ShieldCheck } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useListInitiatives } from "@/application/useCases/initiative/useListInitiatives";
import { useListProjectWorkspaces } from "@/application/useCases/workspace/useListProjectWorkspaces";
import { initiativeNeedsPerson } from "@/domain/initiative/initiativeStatus";
import { Button } from "@/presentation/components/ui/button";
import { useFormats } from "@/presentation/hooks/useFormats";

/** Initiative rows that wait for a person, shown inside Needs you. */
export function MissionControlInitiativeNeedsYou() {
  const { t } = useTranslation();
  const { shortAgo } = useFormats();
  const navigate = useNavigate();
  const initiatives = (useListInitiatives().data ?? []).filter((own) =>
    initiativeNeedsPerson(own.status),
  );
  const workspaces = useListProjectWorkspaces().data ?? [];
  if (initiatives.length === 0) {
    return null;
  }
  return (
    <ul>
      {initiatives.map((own) => {
        const workspace = workspaces.find((item) => item.id === own.workspaceId);
        return (
          <li key={own.id} className="flex items-center gap-3 px-4 py-3">
            <span className="grid size-7 shrink-0 place-items-center rounded-lg bg-[#fef3c7] text-status-amber">
              <ShieldCheck className="size-4" aria-hidden />
            </span>
            <div className="min-w-0 flex-1">
              <p className="text-[13px] font-semibold">
                {t("missionControl.initiative.needsTitle", { title: own.title })}
              </p>
              <p className="text-xs text-text-muted">
                {t("missionControl.initiative.needsLine", {
                  workspace: workspace?.name ?? own.workspaceId,
                  count: own.projectIds.length,
                  when: shortAgo(own.createdAtUnixMs),
                })}
              </p>
            </div>
            <span className="inline-flex shrink-0 items-center gap-1.5 rounded-md border border-border-hairline px-2 py-0.5 text-[11.5px] font-medium">
              {t("missionControl.initiative.workspace", {
                workspace: workspace?.name ?? own.workspaceId,
              })}
            </span>
            <Button
              size="sm"
              className="h-7 px-3 text-xs font-semibold"
              onClick={() =>
                void navigate({
                  to: "/initiatives/$initiativeId",
                  params: { initiativeId: own.id },
                })
              }
            >
              {t("missionControl.initiative.review")}
            </Button>
          </li>
        );
      })}
    </ul>
  );
}
