import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
import type { UsageKind } from "@/domain/usage/usageReport";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/presentation/components/ui/tooltip";
import { useFormats } from "@/presentation/hooks/useFormats";

type UsageKindHintProps = {
  own: UsageKind;
  /** Part of the whole, from 0 to 1. */
  share: number;
  children: ReactElement;
};

/** Everything about one kind, for who stops on it. */
export function UsageKindHint({ own, share, children }: UsageKindHintProps) {
  const { t } = useTranslation();
  const { usd, compact, percent } = useFormats();
  const cost = usd(own.costUsd);
  return (
    <Tooltip>
      <TooltipTrigger asChild>{children}</TooltipTrigger>
      <TooltipContent className="max-w-72 text-left" sideOffset={4}>
        <p className="font-semibold">
          {t(`usage.kind.${own.kind}`)} · {percent(share)}
        </p>
        <p className="tabular-nums">
          {own.tokens > 0 ? t("usage.kind.amount", { cost, tokens: compact(own.tokens) }) : cost}
        </p>
        <p className="mt-1 opacity-80">{t(`usage.kindHint.${own.kind}`)}</p>
      </TooltipContent>
    </Tooltip>
  );
}
