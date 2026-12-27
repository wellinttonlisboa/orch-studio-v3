import type { LucideIcon } from "lucide-react";
import type { ReactNode } from "react";
import {
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from "@/presentation/components/ui/empty";
import { cn } from "@/presentation/lib/cn";

type Props = {
  icon: LucideIcon;
  title: string;
  text: string;
  trouble?: boolean;
  children?: ReactNode;
};

/** What takes the place of the results when there are none. */
export function McpRegistryMessage({ icon: Icon, title, text, trouble, children }: Props) {
  return (
    <Empty>
      <EmptyHeader>
        <EmptyMedia>
          <Icon
            className={cn("size-6", trouble ? "text-status-amber" : "text-accent-brand-bright")}
            aria-hidden
          />
        </EmptyMedia>
        <EmptyTitle className="text-base">{title}</EmptyTitle>
        <EmptyDescription>{text}</EmptyDescription>
      </EmptyHeader>
      {children ? (
        <EmptyContent className="flex-row justify-center gap-2">{children}</EmptyContent>
      ) : null}
    </Empty>
  );
}
