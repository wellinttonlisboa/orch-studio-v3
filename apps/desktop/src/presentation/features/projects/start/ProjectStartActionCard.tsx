import { ArrowUpRight, type LucideIcon } from "lucide-react";
import { motion } from "motion/react";
import { useTranslation } from "react-i18next";
import { cn } from "@/presentation/lib/cn";

export type ProjectStartWay = "open" | "clone" | "new";

const labelKey: Record<ProjectStartWay, string> = {
  open: "home.first.open.title",
  clone: "home.first.clone.title",
  new: "home.first.new.title",
};

const textKey: Record<ProjectStartWay, string> = {
  open: "home.first.open.text",
  clone: "home.first.clone.text",
  new: "home.first.new.text",
};

const cardSurface =
  "border border-border-hairline bg-surface-elevated hover:border-accent-brand/60";

type ProjectStartActionCardProps = {
  way: ProjectStartWay;
  icon: LucideIcon;
  onSelect: () => void;
  "data-testid"?: string;
};

const arrowMotion = {
  rest: { x: 0, y: 0 },
  hover: { x: 3, y: -3 },
};

/** One compact way to add a project — icon tile, title, description, corner arrow. */
export function ProjectStartActionCard({
  way,
  icon: Icon,
  onSelect,
  "data-testid": testId,
}: ProjectStartActionCardProps) {
  const { t } = useTranslation();
  return (
    <motion.button
      type="button"
      data-testid={testId}
      onClick={onSelect}
      initial={{ opacity: 0, y: 8 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.22 }}
      whileHover="hover"
      whileFocus="hover"
      className={cn(
        "group relative flex h-full w-full min-h-[104px] min-w-0 items-center gap-4 rounded-xl px-5 py-5 text-left shadow-sm transition-colors duration-motion-fast",
        cardSurface,
        "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
      )}
      aria-label={t(labelKey[way])}
    >
      <span className="grid size-14 shrink-0 place-items-center rounded-xl bg-accent-muted text-accent-brand-bright">
        <Icon className="size-6" aria-hidden />
      </span>
      <span className="min-w-0 flex-1 space-y-1 pr-8">
        <span className="block text-sm font-semibold leading-snug text-foreground">
          {t(labelKey[way])}
        </span>
        <span className="block text-[13px] leading-snug text-muted-foreground">
          {t(textKey[way])}
        </span>
      </span>
      <motion.span
        className="pointer-events-none absolute right-4 top-4 text-muted-foreground transition-colors group-hover:text-accent-brand-bright group-focus-visible:text-accent-brand-bright"
        variants={arrowMotion}
        transition={{ duration: 0.15 }}
        aria-hidden
      >
        <ArrowUpRight className="size-4 stroke-[1.5]" />
      </motion.span>
    </motion.button>
  );
}
