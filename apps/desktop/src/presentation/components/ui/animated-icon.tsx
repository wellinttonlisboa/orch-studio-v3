import {
  CheckIcon,
  FolderIcon,
  GitBranchIcon,
  MenuIcon,
  PlusIcon,
  RefreshCwIcon,
  SearchIcon,
  SettingsIcon,
  TerminalIcon,
  Trash2Icon,
} from "@animateicons/react/lucide";
import type {
  ComponentProps,
  ForwardedRef,
  ForwardRefExoticComponent,
  ReactElement,
  RefAttributes,
} from "react";
import { forwardRef } from "react";

export const animatedIconNames = [
  "settings",
  "plus",
  "git-branch",
  "terminal",
  "folder",
  "trash",
  "refresh",
  "check",
  "search",
  "menu",
] as const;

export type AnimatedIconName = (typeof animatedIconNames)[number];

type IconHandle = { startAnimation: () => void; stopAnimation: () => void };

type LucideAnimatedIcon = ForwardRefExoticComponent<
  { size?: number; color?: string; className?: string } & RefAttributes<IconHandle>
>;

const iconMap: Record<AnimatedIconName, LucideAnimatedIcon> = {
  settings: SettingsIcon,
  plus: PlusIcon,
  "git-branch": GitBranchIcon,
  terminal: TerminalIcon,
  folder: FolderIcon,
  trash: Trash2Icon,
  refresh: RefreshCwIcon,
  check: CheckIcon,
  search: SearchIcon,
  menu: MenuIcon,
};

type AnimatedIconProps = {
  name: AnimatedIconName;
  size?: number;
  className?: string;
} & Omit<ComponentProps<"span">, "children">;

export const AnimatedIcon = forwardRef(function AnimatedIcon(
  { name, size = 18, className, ...rest }: AnimatedIconProps,
  ref: ForwardedRef<IconHandle>,
): ReactElement {
  const Icon = iconMap[name];
  return (
    <span className={className} {...rest}>
      <Icon ref={ref} size={size} color="currentColor" />
    </span>
  );
});
