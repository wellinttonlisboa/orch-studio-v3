import { Link } from "@tanstack/react-router";
import { KeyRound, ShieldQuestion, Ticket } from "lucide-react";
import { useTranslation } from "react-i18next";
import { addressHost, type IssueSource } from "@/domain/issue/issueSource";
import { Button } from "@/presentation/components/ui/button";
import { Notice } from "@/presentation/components/ui/notice";

/** What is missing before there are issues to list, and where to solve it. */
export function IssueAccessNotice({ source }: { source: IssueSource | null }) {
  const { t } = useTranslation();
  const missing =
    source === null
      ? { name: "connect", icon: Ticket, tone: "next" as const }
      : source.key === "missing"
        ? { name: "key", icon: KeyRound, tone: "you" as const }
        : source.key === "address_changed"
          ? { name: "address", icon: ShieldQuestion, tone: "you" as const }
          : { name: "project", icon: Ticket, tone: "next" as const };
  return (
    <Notice
      icon={missing.icon}
      tone={missing.tone}
      title={t(`issues.missing.${missing.name}.title`)}
      data-testid={`issues-missing-${missing.name}`}
      actions={
        <Button asChild size="sm">
          <Link to="/settings" search={{ scope: "project", section: "issues" }}>
            {t(`issues.missing.${missing.name}.action`)}
          </Link>
        </Button>
      }
    >
      {t(`issues.missing.${missing.name}.text`, {
        host: addressHost(source?.address ?? ""),
        before: addressHost(source?.previousAddress ?? ""),
      })}
    </Notice>
  );
}
