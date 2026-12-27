import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import type { Project } from "@/domain/project/project";
import {
  colorOf,
  iconOf,
  initialsOf,
  PROJECT_COLORS,
  type ProjectColor,
  type ProjectIcon,
} from "@/domain/project/projectIcon";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";
import { ProjectColorDot, ProjectTile } from "@/presentation/components/ui/project-tile";
import { Segmented } from "@/presentation/components/ui/segmented";
import { cn } from "@/presentation/lib/cn";

type Kind = ProjectIcon["type"];

/** To begin with. Any other can be written. */
const EMOJI = ["🚀", "🧾", "📱", "🛒", "🏥", "🏦", "🎨", "🧪", "🔐", "📊", "🤖", "🌎"];

type ProjectIconEditorProps = {
  project: Project;
  onChange: (icon: ProjectIcon | null) => void;
};

/** Letters over a color, an emoji, or a picture. */
export function ProjectIconEditor({ project, onChange }: ProjectIconEditorProps) {
  const { t } = useTranslation();
  const { attachedFiles } = useGateways();
  const icon = iconOf(project);
  const [kind, setKind] = useState<Kind>(icon.type);
  const [refused, setRefused] = useState(false);
  const file = useRef<HTMLInputElement>(null);
  const written = icon.type === "image" ? "" : icon.text;
  const color = icon.type === "image" ? colorOf(project.id) : icon.color;
  const [text, setText] = useState(written);
  useEffect(() => setText(written), [written]);

  const pick = (next: Kind) => {
    setKind(next);
    setRefused(false);
    // The letters are always known; the others wait for the person.
    if (next === "initials" && icon.type !== "initials") {
      onChange({ type: "initials", text: initialsOf(project.displayName), color });
    }
  };
  const write = (value: string) => {
    setText(value);
    const own = value.trim();
    const letters = [...own];
    if (kind === "initials" && letters.length > 0 && letters.length <= 2) {
      onChange({ type: "initials", text: own, color });
    }
    if (kind === "emoji" && /\p{Extended_Pictographic}|\p{Regional_Indicator}/u.test(own)) {
      onChange({ type: "emoji", text: own, color });
    }
  };
  const paint = (next: ProjectColor) => {
    if (icon.type !== "image") {
      onChange({ ...icon, color: next });
    }
  };
  const read = async (picked: File | undefined) => {
    if (!picked) {
      return;
    }
    const data = await attachedFiles.readIcon(picked);
    setRefused(data === null);
    if (data !== null) {
      onChange({ type: "image", data });
    }
  };
  return (
    <div className="flex flex-wrap gap-4 p-4" data-testid="setting-project.icon">
      <ProjectTile icon={icon} size="lg" />
      <div className="min-w-60 flex-1 space-y-3">
        <div className="flex flex-wrap items-center gap-3">
          <p className="flex-1 text-sm font-medium">{t("settings.project.icon")}</p>
          <Segmented<Kind>
            label={t("settings.project.iconKind")}
            value={kind}
            onChange={pick}
            options={(["initials", "emoji", "image"] as const).map((value) => ({
              value,
              label: t(`settings.project.icon.${value}`),
            }))}
          />
        </div>
        {kind === "image" ? (
          <div className="flex items-center gap-3">
            <Button size="sm" variant="outline" onClick={() => file.current?.click()}>
              {t("settings.project.icon.pick")}
            </Button>
            <input
              ref={file}
              type="file"
              hidden
              accept="image/png,image/jpeg,image/gif,image/webp"
              data-testid="project-icon-file"
              onChange={(event) => {
                void read(event.target.files?.[0]);
                event.target.value = "";
              }}
            />
            {refused ? (
              <p role="alert" className="text-[13px] text-destructive">
                {t("settings.project.icon.refused")}
              </p>
            ) : null}
          </div>
        ) : (
          <div className="flex flex-wrap items-center gap-3">
            <Input
              className="w-16 text-center"
              aria-label={t(`settings.project.icon.${kind}`)}
              value={icon.type === kind ? text : ""}
              onChange={(event) => write(event.target.value)}
              onBlur={() => setText(written)}
            />
            {kind === "emoji" ? (
              <div className="flex flex-wrap gap-0.5">
                {EMOJI.map((own) => (
                  <Button
                    key={own}
                    size="icon-sm"
                    variant="ghost"
                    className="text-lg"
                    onClick={() => write(own)}
                  >
                    {own}
                  </Button>
                ))}
              </div>
            ) : null}
            <fieldset
              className="flex flex-wrap gap-2"
              aria-label={t("settings.project.icon.color")}
            >
              {PROJECT_COLORS.map((own) => (
                <button
                  key={own}
                  type="button"
                  aria-label={t(`settings.project.color.${own}`)}
                  aria-pressed={own === color}
                  className={cn(
                    "rounded-full ring-offset-2 ring-offset-surface-elevated",
                    own === color && "ring-2 ring-accent-brand",
                  )}
                  onClick={() => paint(own)}
                >
                  <ProjectColorDot color={own} />
                </button>
              ))}
            </fieldset>
          </div>
        )}
        <p className="text-[13px] text-text-secondary">{t("settings.project.iconText")}</p>
      </div>
    </div>
  );
}
