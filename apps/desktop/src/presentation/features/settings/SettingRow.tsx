import { type ReactNode, useContext, useEffect, useRef } from "react";
import { HighlightedSetting } from "@/presentation/features/settings/highlightedSetting";
import { SettingOrigin } from "@/presentation/features/settings/SettingOrigin";
import type { SettingsLevel } from "@/presentation/features/settings/settingsLevel";
import { cn } from "@/presentation/lib/cn";

type SettingRowProps = {
  level: SettingsLevel;
  /** Name of the setting, as `git.remote`. */
  setting: string;
  title: string;
  text?: ReactNode;
  /** Whether the project chose it. */
  own?: boolean;
  /** Without it, the setting has nothing general to follow. */
  onBack?: () => void;
  disabled?: boolean;
  children: ReactNode;
};

/** A setting: what it is, where its value comes from, and the value. */
export function SettingRow({
  level,
  setting,
  title,
  text,
  own = false,
  onBack,
  disabled,
  children,
}: SettingRowProps) {
  const row = useRef<HTMLDivElement>(null);
  const found = useContext(HighlightedSetting) === setting;
  const chosen = own && level.projectId !== null;
  useEffect(() => {
    if (found) {
      row.current?.scrollIntoView({ block: "center" });
    }
  }, [found]);
  return (
    <div
      ref={row}
      data-testid={`setting-${setting}`}
      className={cn(
        "flex flex-wrap items-center gap-x-3.5 gap-y-2 border-l-[3px] border-l-transparent py-2.5 pr-4 pl-[13px]",
        chosen && "border-l-accent-brand",
        found && "bg-accent-brand/10",
      )}
    >
      <div className="min-w-48 flex-1">
        <p className="text-sm font-medium">{title}</p>
        {text ? <div className="text-[13px] text-text-secondary">{text}</div> : null}
      </div>
      {onBack ? (
        <SettingOrigin
          level={level}
          setting={setting}
          title={title}
          own={own}
          onBack={onBack}
          disabled={disabled}
        />
      ) : null}
      {children}
    </div>
  );
}
