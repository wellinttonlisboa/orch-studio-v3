import { cva, type VariantProps } from "class-variance-authority";
import { useTranslation } from "react-i18next";
import type { CardType } from "@/domain/board/cardType";
import { Badge } from "@/presentation/components/ui/badge";
import { cn } from "@/presentation/lib/cn";

const typeChipVariants = cva("border font-medium text-[10px]", {
  variants: {
    type: {
      feature: "border-primary/30 bg-primary/5 text-foreground",
      bug: "border-destructive/25 bg-destructive/5 text-destructive",
      hotfix: "border-amber-500/30 bg-amber-500/10 text-amber-950 dark:text-amber-100",
      chore: "border-border bg-muted/50 text-text-secondary",
    },
  },
});

type TypeChipProps = {
  cardType: CardType;
  className?: string;
} & VariantProps<typeof typeChipVariants>;

export function TypeChip({ cardType, className }: TypeChipProps) {
  const { t } = useTranslation();
  return (
    <Badge variant="outline" className={cn(typeChipVariants({ type: cardType }), className)}>
      {t(`board.card.type.${cardType}`)}
    </Badge>
  );
}
