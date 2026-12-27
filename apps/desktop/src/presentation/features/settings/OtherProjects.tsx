import { Link } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { useProjectOverrides } from "@/application/useCases/settings/useProjectOverrides";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { projectsThatChose } from "@/domain/settings/projectOverrides";
import { Popover, PopoverContent, PopoverTrigger } from "@/presentation/components/ui/popover";

/** Projects that do not follow a general setting. A click opens the settings of one of them. */
export function OtherProjects({ setting }: { setting: string }) {
  const { t } = useTranslation();
  const { setActiveProjectId } = useActiveProject();
  const projects = projectsThatChose(useProjectOverrides().data ?? [], setting);
  if (projects.length === 0) {
    return null;
  }
  return (
    <Popover>
      <PopoverTrigger className="text-[13px] text-text-secondary underline underline-offset-4 hover:text-text-primary">
        {t("settings.otherProjects", { count: projects.length })}
      </PopoverTrigger>
      <PopoverContent align="end" className="w-56 p-1">
        <ul>
          {projects.map((own) => (
            <li key={own.projectId}>
              <Link
                to="/settings"
                search={(before) => ({ ...before, scope: "project", setting })}
                className="block truncate rounded-md px-2.5 py-1.5 text-sm hover:bg-surface-interactive"
                onClick={() => setActiveProjectId(own.projectId)}
              >
                {own.name}
              </Link>
            </li>
          ))}
        </ul>
      </PopoverContent>
    </Popover>
  );
}
