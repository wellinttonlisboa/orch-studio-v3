import type { ProjectColor, ProjectIcon } from "@/domain/project/projectIcon";
import { cn } from "@/presentation/lib/cn";

const COLOR: Record<ProjectColor, string> = {
  violet: "bg-violet-600",
  blue: "bg-blue-600",
  cyan: "bg-cyan-700",
  green: "bg-green-700",
  amber: "bg-amber-700",
  red: "bg-red-700",
  pink: "bg-pink-700",
  slate: "bg-slate-600",
};

const SIZE = {
  sm: { box: "size-[22px] rounded-md", initials: "text-[9.5px]", emoji: "text-[13px]" },
  md: { box: "size-9 rounded-[10px]", initials: "text-[15px]", emoji: "text-xl" },
  lg: { box: "size-[72px] rounded-[18px]", initials: "text-3xl", emoji: "text-[40px]" },
} as const;

type ProjectTileProps = { icon: ProjectIcon; size?: keyof typeof SIZE; className?: string };

/** The icon of a project. Its name is always beside it, or on what holds it. */
function ProjectTile({ icon, size = "md", className }: ProjectTileProps) {
  const own = SIZE[size];
  if (icon.type === "image") {
    return (
      <img
        data-slot="project-tile"
        src={icon.data}
        alt=""
        className={cn("shrink-0 object-cover", own.box, className)}
      />
    );
  }
  return (
    <span
      data-slot="project-tile"
      aria-hidden
      className={cn(
        "inline-flex shrink-0 items-center justify-center font-bold leading-none text-white select-none",
        own.box,
        own[icon.type],
        COLOR[icon.color],
        className,
      )}
    >
      {icon.text}
    </span>
  );
}

/** A color to pick from. */
function ProjectColorDot({ color }: { color: ProjectColor }) {
  return <span aria-hidden className={cn("block size-6 rounded-full", COLOR[color])} />;
}

export { ProjectColorDot, ProjectTile };
