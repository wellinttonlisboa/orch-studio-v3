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

type ProjectStartActionCardProps = {
  way: ProjectStartWay;
  icon: LucideIcon;
  primary?: boolean;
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
  primary = false,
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
        "group relative flex w-full items-start gap-3 rounded-xl border p-3.5 text-left shadow-sm transition-colors",
        "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
        primary
          ? "border-accent-brand/25 bg-accent-muted/40 hover:border-accent-brand/40"
          : "border-border-hairline bg-surface-elevated/80 hover:border-accent-brand/20",
      )}
      aria-label={t(labelKey[way])}
    >
      <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-accent-muted text-accent-brand-bright">
        <Icon className="size-4" aria-hidden />
      </span>
      <span className="min-w-0 flex-1 space-y-0.5 pr-6">
        <span className="block text-sm font-semibold leading-snug">{t(labelKey[way])}</span>
        <span className="block text-[13px] leading-snug text-text-secondary">
          {t(textKey[way])}
        </span>
      </span>
      <motion.span
        className="pointer-events-none absolute right-3 top-3 text-text-muted transition-colors group-hover:text-accent-brand-bright"
        variants={arrowMotion}
        transition={{ duration: 0.15 }}
        aria-hidden
      >
        <ArrowUpRight className="size-4 stroke-[1.5]" />
      </motion.span>
    </motion.button>
  );
}
