import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useCliName } from "@/application/useCases/agent/useCliName";
import {
  useMemorySettings,
  useSaveMemorySettings,
} from "@/application/useCases/knowledge/useMemorySettings";
import { useSubjectReading } from "@/application/useCases/knowledge/useSubjectReading";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { SubjectReaderForm } from "@/presentation/features/knowledge/SubjectReaderForm";
import { SettingRow } from "@/presentation/features/settings/SettingRow";
import type { SettingsLevel } from "@/presentation/features/settings/settingsLevel";
import { useBackToGeneral } from "@/presentation/features/settings/useBackToGeneral";

/** Who finds what is about the same subject. */
export function SubjectReaderSetting({ level }: { level: SettingsLevel }) {
  const { t } = useTranslation();
  const { projectId } = level;
  const settings = useMemorySettings(projectId).data;
  const reading = useSubjectReading(projectId).data;
  const save = useSaveMemorySettings(projectId);
  const backToGeneral = useBackToGeneral();
  const [choosing, setChoosing] = useState(false);
  const title = t("settings.memory.subjects");
  const own = settings?.own.subjects ?? null;
  const cliName = useCliName();
  const cli = settings?.subjectsCli ?? null;
  const ownCli = settings?.own.subjectsCli ?? null;
  const reader = settings?.readsSubjects ?? "nobody";
  return (
    <SettingRow
      level={level}
      setting="memory.subjects"
      title={title}
      text={reader === "cli" && cli ? cliName(cli) : t(`knowledge.subjects.${reader}`)}
      own={own !== null}
      onBack={() =>
        void backToGeneral(
          title,
          () => save.mutateAsync({ subjects: null, subjectsCli: null }),
          () => save.mutate({ subjects: own, subjectsCli: ownCli }),
        )
      }
    >
      {reader === "nobody" ? null : (
        <Button
          size="sm"
          variant="ghost"
          disabled={save.isPending}
          onClick={() => save.mutate({ subjects: "nobody", subjectsCli: null })}
        >
          {t("knowledge.subjects.onlyWords")}
        </Button>
      )}
      <Button
        size="sm"
        variant="outline"
        disabled={!reading}
        data-testid="settings-memory-subjects"
        onClick={() => setChoosing(true)}
      >
        {t(reader === "nobody" ? "settings.memory.subjectsPick" : "settings.memory.subjectsChange")}
      </Button>
      {choosing && reading ? (
        <Dialog open onOpenChange={setChoosing}>
          <DialogContent>
            <DialogHeader>
              <DialogTitle>{t("knowledge.subjects.title")}</DialogTitle>
              <DialogDescription>{t("knowledge.subjects.text")}</DialogDescription>
            </DialogHeader>
            <SubjectReaderForm
              projectId={projectId}
              reading={reading}
              picked={reader === "nobody" ? "cli" : reader}
              onDone={() => setChoosing(false)}
            />
          </DialogContent>
        </Dialog>
      ) : null}
    </SettingRow>
  );
}
