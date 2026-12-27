import { type ReactNode, useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import { Meter } from "@/presentation/components/ui/meter";
import { UsageCard } from "@/presentation/features/usage/UsageCard";

const FIRST = 6;

export type UsageBar = {
  id: string;
  name: ReactNode;
  value: number;
};

type UsageBarsProps = {
  title: string;
  /** The largest first. */
  bars: UsageBar[];
  /** Said when there is none. */
  none: string;
  write: (value: number) => string;
  "data-testid"?: string;
};

/** Compares a few things by what they consumed. */
export function UsageBars({ title, bars, none, write, ...props }: UsageBarsProps) {
  const { t } = useTranslation();
  const [all, setAll] = useState(false);
  const largest = Math.max(...bars.map((own) => own.value), Number.MIN_VALUE);
  return (
    <UsageCard
      title={title}
      aside={
        bars.length > FIRST ? (
          <Button size="xs" variant="ghost" onClick={() => setAll((own) => !own)}>
            {t(all ? "usage.less" : "usage.all")}
          </Button>
        ) : null
      }
      {...props}
    >
      {bars.length === 0 ? <p className="text-[13px] text-text-secondary">{none}</p> : null}
      <ul className="space-y-3">
        {bars.slice(0, all ? undefined : FIRST).map((own) => (
          <li key={own.id} className="space-y-1.5 text-[13px]">
            <div className="flex justify-between gap-3">
              <span className="min-w-0 truncate">{own.name}</span>
              <span className="font-semibold tabular-nums">{write(own.value)}</span>
            </div>
            <Meter className="h-1.5" percent={(own.value / largest) * 100} />
          </li>
        ))}
      </ul>
    </UsageCard>
  );
}
