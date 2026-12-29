import {
  Check,
  FileText,
  Folder,
  GitBranch,
  type LucideIcon,
  Monitor,
  Plug,
  SquareKanban,
} from "lucide-react";
import { useTranslation } from "react-i18next";
import type { DoctorCheck } from "@/domain/doctor/doctorCheck";
import { agentsFound, type HealthFactId, healthFacts } from "@/domain/doctor/healthFacts";
import { CliLogo } from "@/presentation/components/CliLogo";
import { HealthSection } from "@/presentation/features/project-health/HealthSection";
import type { HealthPlace } from "@/presentation/features/project-health/healthPlace";
import { useCliName } from "@/presentation/hooks/useCliName";

const ICON: Record<HealthFactId, LucideIcon> = {
  folder: Folder,
  git: GitBranch,
  board: SquareKanban,
  rules: FileText,
  mcp: Plug,
  computer: Monitor,
};

const PASSED = <Check className="size-[15px] shrink-0 text-status-emerald" aria-hidden />;

type HealthFactsProps = { checks: DoctorCheck[]; place: HealthPlace | null };

/** What passed, by what it is about, and the agents of this computer. */
export function HealthFacts({ checks, place }: HealthFactsProps) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const agents = agentsFound(checks);
  const words = (own: DoctorCheck) => {
    const detail = own.id === "project_directory" ? place?.shortPath : own.detail;
    return t(`health.check.${own.id}.passed`, { detail: detail ?? own.detail ?? "—" });
  };
  return (
    <>
      <HealthSection title={t(place ? "health.project" : "health.computer")}>
        {healthFacts(checks).map(({ id, checks: own }) => {
          const Icon = ICON[id];
          const text = own.map(words).join(", ");
          return (
            <li key={id} className="flex h-[38px] items-center gap-2.5 px-3.5 text-[13px]">
              <Icon className="size-4 shrink-0 text-text-muted" aria-hidden />
              <span className="shrink-0">{t(`health.fact.${id}`)}</span>
              <span
                className="min-w-0 flex-1 truncate text-right text-[12.5px] text-text-muted"
                title={text}
              >
                {text}
              </span>
              {PASSED}
            </li>
          );
        })}
      </HealthSection>
      {agents.length > 0 ? (
        <HealthSection title={t("health.agents")}>
          {agents.map(({ slug, version, path }) => (
            <li key={slug} className="flex items-center gap-3 px-3.5 py-2">
              <CliLogo slug={slug} className="size-7" />
              <div className="min-w-0 flex-1">
                <p className="text-[13px] font-semibold">{cliName(slug)}</p>
                <p className="truncate text-xs text-text-muted" title={path}>
                  {path}
                </p>
              </div>
              <span className="max-w-32 shrink-0 truncate text-[12.5px] text-text-secondary tabular-nums">
                {version}
              </span>
              {PASSED}
            </li>
          ))}
        </HealthSection>
      ) : null}
    </>
  );
}
