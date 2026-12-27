import { useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import type {
  MentionGroup,
  MentionOption,
} from "@/presentation/features/sessions/useMentionOptions";
import { cn } from "@/presentation/lib/cn";

type MentionMenuProps = {
  id: string;
  groups: MentionGroup[];
  /** The one that Enter picks. */
  active: MentionOption | undefined;
  onPick: (option: MentionOption) => void;
};

export function mentionOptionId(menuId: string, option: MentionOption): string {
  return `${menuId}-${option.key}`;
}

/** What can be mentioned in a message. The keyboard stays in the text. */
export function MentionMenu({ id, groups, active, onPick }: MentionMenuProps) {
  const { t } = useTranslation();
  const list = useRef<HTMLDivElement>(null);
  const activeKey = active?.key;
  // biome-ignore lint/correctness/useExhaustiveDependencies: the one that is active moves
  useEffect(() => {
    list.current?.querySelector("[aria-selected=true]")?.scrollIntoView?.({ block: "nearest" });
  }, [activeKey]);
  return (
    <div
      ref={list}
      id={id}
      role="listbox"
      aria-label={t("sessions.attach.mention")}
      className="absolute inset-x-0 bottom-full z-20 mb-2 max-h-80 overflow-y-auto rounded-xl border border-border-subtle bg-popover p-1.5 shadow-lg"
      data-testid="mention-menu"
    >
      {groups.map((group) => (
        // biome-ignore lint/a11y/useSemanticElements: a group of options is not a set of fields
        <div key={group.title} role="group" aria-label={group.title}>
          <p
            className="px-2.5 pt-2 pb-1 text-[11.5px] font-semibold text-text-secondary"
            aria-hidden
          >
            {group.title}
          </p>
          {group.options.map((option) => (
            // biome-ignore lint/a11y/useKeyWithClickEvents: the text takes the keys
            <div
              key={option.key}
              id={mentionOptionId(id, option)}
              role="option"
              tabIndex={-1}
              aria-selected={option.key === activeKey}
              className={cn(
                "flex cursor-pointer items-center gap-2.5 rounded-lg px-2.5 py-1.5 text-[13px] hover:bg-surface-interactive",
                option.key === activeKey && "bg-surface-interactive",
              )}
              // The text does not lose the keyboard.
              onMouseDown={(event) => event.preventDefault()}
              onClick={() => onPick(option)}
            >
              <option.icon className="size-3.5 shrink-0 text-accent-brand-bright" aria-hidden />
              <span className="max-w-[60%] shrink-0 truncate font-medium">{option.label}</span>
              <span className="min-w-0 truncate text-text-secondary">{option.detail}</span>
            </div>
          ))}
        </div>
      ))}
    </div>
  );
}
