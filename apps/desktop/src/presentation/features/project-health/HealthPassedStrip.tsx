import { Check } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { DoctorCheck } from "@/domain/doctor/doctorCheck";

const COMPUTER = new Set(["git_cli", "workspace_writable"]);

/** The short list of checks that already passed, under the collapsed summary. */
export function HealthPassedStrip({ checks }: { checks: DoctorCheck[] }) {
  const { t } = useTranslation();
  const shown = checks.filter(
    (check) => check.severity === "pass" && (COMPUTER.has(check.id) || check.category === "agents"),
  );
  if (shown.length === 0) {
    return null;
  }
  return (
    <p className="flex flex-wrap items-center gap-x-3 gap-y-1 border-t border-border-hairline px-3.5 py-2 text-[12px] text-text-muted">
      {shown.map((check) => (
        <span key={check.id} className="inline-flex items-center gap-1">
          {check.category === "agents"
            ? check.detail?.replace(/\s*\(.*\)$/, "") || check.id
            : t(`health.check.${check.id}.passed`, { detail: check.detail ?? "" })}
          <Check className="size-3 text-status-emerald" aria-hidden />
        </span>
      ))}
    </p>
  );
}
