import { TriangleAlert } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { UnreadableSkill } from "@/domain/skills/skillCatalog";
import { Notice } from "@/presentation/components/ui/notice";

/** Says which skills were found and cannot be used, and what to correct in each one. */
export function UnreadableSkillsNotice({ skills }: { skills: UnreadableSkill[] }) {
  const { t } = useTranslation();
  if (skills.length === 0) return null;
  return (
    <Notice
      icon={TriangleAlert}
      tone="you"
      role="status"
      title={t("skills.unreadable", { count: skills.length })}
      data-testid="skills-unreadable"
    >
      <ul className="mt-1 space-y-1">
        {skills.map((skill) => (
          <li key={skill.place} className="break-words">
            {t([`errors.${skill.code}`, "errors.unexpected"], { subject: skill.place })}
          </li>
        ))}
      </ul>
    </Notice>
  );
}
