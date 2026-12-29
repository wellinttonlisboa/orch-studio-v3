import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import { useFeatureScope } from "@/application/useCases/useFeatureScope";
import type { Skill } from "@/domain/skills/skill";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import { PanelHeader } from "@/presentation/components/ui/panel-header";
import { ScopeSwitcher } from "@/presentation/components/ui/scope-switcher";
import { Textarea } from "@/presentation/components/ui/textarea";
import { DeleteSkillDialog } from "@/presentation/features/skills/DeleteSkillDialog";
import { UnreadableSkillsNotice } from "@/presentation/features/skills/UnreadableSkillsNotice";

const emptySkill = (): Skill => ({
  slug: "",
  name: "",
  description: "",
  bodyMarkdown: "",
  tags: [],
  updatedAtUnixMs: 0,
  origin: "code_studio",
  ofComputer: false,
});

export function SkillsFeature() {
  const { t } = useTranslation();
  const { skills } = useGateways();
  const { scope, setScope, activeProjectId, projectLabel, canUseProjectScope } =
    useFeatureScope("skills");
  const queryClient = useQueryClient();
  const [filter, setFilter] = useState("");
  const [selectedSlug, setSelectedSlug] = useState<string | null>(null);
  const [editor, setEditor] = useState<Skill>(emptySkill);
  const [tagsText, setTagsText] = useState("");
  const [asksToDelete, setAsksToDelete] = useState(false);

  const isGlobal = scope === "global";
  const isOfOtherTool = editor.origin !== "code_studio";
  /** In a project, the skills of the computer show too, and are changed only in their own place. */
  const isFromComputer = !isGlobal && editor.ofComputer;
  const hint = isFromComputer
    ? "skills.ofComputerHint"
    : isOfOtherTool
      ? "skills.origin.hint"
      : null;

  const listQuery = useQuery({
    queryKey: ["skills", scope, activeProjectId, skills.kind],
    queryFn: () =>
      isGlobal ? skills.listGlobalSkills() : skills.listSkills(activeProjectId ?? ""),
    enabled: isGlobal || Boolean(activeProjectId),
  });

  const filtered = useMemo(() => {
    const items = listQuery.data?.skills ?? [];
    const q = filter.trim().toLowerCase();
    if (!q) return items;
    return items.filter(
      (s) =>
        s.slug.includes(q) ||
        s.name.toLowerCase().includes(q) ||
        s.description.toLowerCase().includes(q),
    );
  }, [filter, listQuery.data]);

  const invalidateSkills = () => {
    void queryClient.invalidateQueries({ queryKey: ["skills"] });
  };

  const saveMutation = useMutation({
    mutationFn: (skill: Skill) =>
      isGlobal ? skills.saveGlobalSkill(skill) : skills.saveSkill(activeProjectId ?? "", skill),
    onSuccess: (saved) => {
      setSelectedSlug(saved.slug);
      setEditor(saved);
      setTagsText(saved.tags.join(", "));
      invalidateSkills();
    },
  });

  const deleteMutation = useMutation({
    mutationFn: (slug: string) =>
      isGlobal ? skills.deleteGlobalSkill(slug) : skills.deleteSkill(activeProjectId ?? "", slug),
    onSuccess: () => {
      setSelectedSlug(null);
      setEditor(emptySkill());
      setTagsText("");
      invalidateSkills();
    },
  });

  const openSkill = (skill: Skill) => {
    setSelectedSlug(skill.slug);
    setEditor(skill);
    setTagsText(skill.tags.join(", "));
  };

  const parseTagsForSave = (raw: string): string[] =>
    raw
      .split(",")
      .map((tag) => tag.trim())
      .filter((tag) => tag.length > 0);

  return (
    <section className="mx-auto max-w-6xl space-y-6">
      <div className="flex flex-wrap items-start justify-between gap-4">
        <PanelHeader
          title={t("skills.section.title")}
          description={t("skills.section.subtitle")}
          headingTestId="skills-feature-title"
        />
        <ScopeSwitcher
          scope={scope}
          onScopeChange={(next) => {
            setScope(next);
            setSelectedSlug(null);
            setEditor(emptySkill());
            setTagsText("");
          }}
          projectLabel={projectLabel}
          data-testid="skills-scope-switcher"
        />
      </div>
      <UnreadableSkillsNotice skills={listQuery.data?.unreadable ?? []} />
      {!isGlobal && !canUseProjectScope ? null : (
        <div className="grid gap-6 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.2fr)]">
          <div className="space-y-3 rounded-lg border border-border-hairline bg-surface-2 p-4">
            <Input
              value={filter}
              onChange={(e) => setFilter(e.target.value)}
              placeholder={t("skills.search.placeholder")}
              aria-label={t("skills.search.label")}
              data-testid="skills-catalog-search"
            />
            <Button
              variant="outline"
              size="sm"
              animatedIcon="check"
              onClick={() => {
                setSelectedSlug(null);
                setEditor(emptySkill());
                setTagsText("");
              }}
            >
              {t("skills.new")}
            </Button>
            <ul className="space-y-2">
              {filtered.map((skill) => (
                <li key={skill.slug}>
                  <button
                    type="button"
                    className="w-full rounded-md px-2 py-2 text-left text-sm hover:bg-accent-muted"
                    onClick={() => openSkill(skill)}
                  >
                    <span className="flex items-center justify-between gap-2">
                      <span className="font-medium text-text-primary">{skill.name}</span>
                      <span className="flex shrink-0 gap-1">
                        {!isGlobal && skill.ofComputer ? (
                          <Badge variant="secondary">{t("skills.ofComputer")}</Badge>
                        ) : null}
                        {skill.origin === "code_studio" ? null : (
                          <Badge variant="outline">{t(`skills.origin.${skill.origin}`)}</Badge>
                        )}
                      </span>
                    </span>
                    <span className="block text-xs text-text-secondary">{skill.slug}</span>
                  </button>
                </li>
              ))}
            </ul>
          </div>
          <div className="space-y-3 rounded-lg border border-border-hairline bg-surface-2 p-4">
            <Input
              value={editor.slug}
              onChange={(e) => setEditor({ ...editor, slug: e.target.value })}
              placeholder={t("skills.editor.slug.placeholder")}
              aria-label={t("skills.editor.slug.label")}
              disabled={Boolean(selectedSlug)}
            />
            <Input
              value={editor.name}
              onChange={(e) => setEditor({ ...editor, name: e.target.value })}
              placeholder={t("skills.editor.name.placeholder")}
              aria-label={t("skills.editor.name.label")}
            />
            <Input
              value={editor.description}
              onChange={(e) => setEditor({ ...editor, description: e.target.value })}
              placeholder={t("skills.editor.description.placeholder")}
              aria-label={t("skills.editor.description.label")}
            />
            <div className="space-y-2">
              <Label htmlFor="skill-tags">{t("skills.editor.tags.label")}</Label>
              <Input
                id="skill-tags"
                value={tagsText}
                onChange={(e) => setTagsText(e.target.value)}
                placeholder={t("skills.editor.tags.placeholder")}
                aria-label={t("skills.editor.tags.label")}
              />
            </div>
            <Textarea
              value={editor.bodyMarkdown}
              onChange={(e) => setEditor({ ...editor, bodyMarkdown: e.target.value })}
              className="min-h-48 font-mono text-xs"
              placeholder={t("skills.editor.body.placeholder")}
              aria-label={t("skills.editor.body.label")}
            />
            {hint ? <p className="text-sm text-text-secondary">{t(hint)}</p> : null}
            <div className="flex gap-2">
              <Button
                animatedIcon="check"
                onClick={() => saveMutation.mutate({ ...editor, tags: parseTagsForSave(tagsText) })}
                disabled={saveMutation.isPending || !editor.slug.trim() || !editor.name.trim()}
              >
                {t("skills.save")}
              </Button>
              {selectedSlug && !isOfOtherTool && !isFromComputer ? (
                <Button
                  variant="outline"
                  animatedIcon="refresh"
                  onClick={() => setAsksToDelete(true)}
                  disabled={deleteMutation.isPending}
                >
                  {t("skills.delete")}
                </Button>
              ) : null}
            </div>
            {saveMutation.isError ? (
              <p className="text-sm text-destructive" role="alert">
                <RequestErrorText error={saveMutation.error} />
              </p>
            ) : null}
            {deleteMutation.isError ? (
              <p className="text-sm text-destructive" role="alert">
                <RequestErrorText error={deleteMutation.error} />
              </p>
            ) : null}
            {editor.bodyMarkdown ? (
              <article className="prose prose-sm dark:prose-invert max-w-none rounded-md border border-border-hairline p-3">
                <pre className="whitespace-pre-wrap text-xs">{editor.bodyMarkdown}</pre>
              </article>
            ) : null}
          </div>
        </div>
      )}
      <DeleteSkillDialog
        name={asksToDelete ? selectedSlug : null}
        onClose={() => setAsksToDelete(false)}
        onDelete={() => {
          setAsksToDelete(false);
          if (selectedSlug) deleteMutation.mutate(selectedSlug);
        }}
      />
    </section>
  );
}
