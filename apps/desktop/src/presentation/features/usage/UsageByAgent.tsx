import { useTranslation } from "react-i18next";
import {
  byProvider,
  lateAccounts,
  measureOf,
  tokensOf,
  type UsageMetric,
  type UsageReport,
} from "@/domain/usage/usageReport";
import { Button } from "@/presentation/components/ui/button";
import { CliMark } from "@/presentation/features/usage/CliMark";
import { useSignInTerminal } from "@/presentation/features/usage/useSignInTerminal";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useFormats } from "@/presentation/hooks/useFormats";

/** What each agent consumed. One whose account does not answer is there too, with the way out. */
export function UsageByAgent({ report, metric }: { report: UsageReport; metric: UsageMetric }) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const formats = useFormats();
  const signIn = useSignInTerminal();
  const late = lateAccounts(report.history);
  const rows = byProvider(report.buckets, metric);
  const silent = late.filter(({ provider }) => rows.every((own) => own.id !== provider));
  const whole = measureOf(report.total, metric);
  const note = (slug: string) => {
    const account = late.find((own) => own.provider === slug);
    if (!account) {
      return null;
    }
    const isOut = account.state === "signed_out";
    return (
      <p className="pl-[18px] text-xs text-status-amber">
        {t(isOut ? "usage.account.signedOut" : "usage.account.failed", { name: cliName(slug) })}{" "}
        {isOut ? (
          <Button
            variant="link"
            className="h-auto p-0 text-xs font-semibold"
            onClick={() => signIn(slug)}
          >
            {t("usage.limits.openTerminal")}
          </Button>
        ) : null}
      </p>
    );
  };
  return (
    <ul className="space-y-4" data-testid="usage-by-agent">
      {rows.map(({ id, amount }) => (
        <li key={id} className="space-y-0.5" data-cli={id}>
          <p className="flex items-center gap-2 text-sm">
            <CliMark slug={id} />
            <span className="min-w-0 flex-1 truncate">{cliName(id)}</span>
            <span className="font-semibold tabular-nums">
              {metric === "cost" ? formats.usd(amount.costUsd) : formats.compact(tokensOf(amount))}
            </span>
          </p>
          <p className="pl-[18px] text-xs text-text-muted tabular-nums">
            {formats.percent(whole > 0 ? measureOf(amount, metric) / whole : 0)}
            {" · "}
            {metric === "cost"
              ? t("usage.agent.tokens", { tokens: formats.compact(tokensOf(amount)) })
              : formats.usd(amount.costUsd)}
          </p>
          {note(id)}
        </li>
      ))}
      {silent.map(({ provider }) => (
        <li key={provider} className="space-y-0.5" data-cli={provider}>
          <p className="flex items-center gap-2 text-sm">
            <CliMark slug={provider} />
            {cliName(provider)}
          </p>
          {note(provider)}
        </li>
      ))}
    </ul>
  );
}
