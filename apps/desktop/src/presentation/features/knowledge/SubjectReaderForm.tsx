import { Cloud, Monitor, Terminal } from "lucide-react";
import { type ReactNode, useId, useState } from "react";
import { useTranslation } from "react-i18next";
import { useChooseSubjectReader } from "@/application/useCases/knowledge/useChooseSubjectReader";
import { useMemorySettings } from "@/application/useCases/knowledge/useMemorySettings";
import { useConversationDefaults } from "@/application/useCases/settings/useConversationDefaults";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import {
  isService,
  SERVICES,
  SUBJECT_READERS,
  type SubjectReader,
  type SubjectReading,
} from "@/domain/knowledge/subjectReading";
import { Button } from "@/presentation/components/ui/button";
import { Choice } from "@/presentation/components/ui/choice";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/presentation/components/ui/select";
import { useFormats } from "@/presentation/hooks/useFormats";

const MARKS = { cli: Terminal, computer: Monitor, openai: Cloud, voyage: Cloud };
const READERS = SUBJECT_READERS.map((own) => ({ own, Mark: MARKS[own] }));

type SubjectReaderFormProps = {
  /** Null for all the projects. */
  projectId: string | null;
  reading: SubjectReading;
  /** Begins picked. */
  picked: SubjectReader;
  /** Beside the button. */
  children?: ReactNode;
  onDone?: () => void;
};

/** Picks who reads the texts to find the same subject, and says where they go. */
export function SubjectReaderForm({
  projectId,
  reading,
  picked,
  children,
  onDone,
}: SubjectReaderFormProps) {
  const { t } = useTranslation();
  const formats = useFormats();
  const keyId = useId();
  const choose = useChooseSubjectReader(projectId);
  const [reader, setReader] = useState(picked);
  const [key, setKey] = useState("");
  const [chosenCli, setCli] = useState<string | null>(null);
  const cliId = useId();
  const agents = useDetectedAgents().data?.agents ?? [];
  const installed = agents.filter((own) => own.installed);
  const before = useMemorySettings(projectId).data?.subjectsCli;
  const talks = useConversationDefaults(projectId).data?.inEffect.provider;
  const cli =
    [chosenCli, before, talks].find((own) => installed.some(({ kind }) => kind === own)) ??
    installed[0]?.kind ??
    null;
  const service = isService(reader) ? SERVICES[reader] : null;
  const hasKey = isService(reader) && reading.keys.includes(reader);
  const typed = key.trim() === "" ? null : key.trim();
  const isCli = reader === "cli";
  const isComplete = isCli ? cli !== null : !service || hasKey || typed !== null;
  const ready = reader !== "nobody" && isComplete && !choose.isPending;
  return (
    <form
      className="space-y-3"
      data-testid="subject-reader-form"
      onSubmit={(event) => {
        event.preventDefault();
        if (ready) {
          const own = { reader, key: service ? typed : null, cli: isCli ? cli : null };
          choose.mutate(own, { onSuccess: onDone });
        }
      }}
    >
      <div className="space-y-2" role="radiogroup" aria-label={t("knowledge.subjects.title")}>
        {READERS.map(({ own, Mark }) => (
          <Choice
            key={own}
            mark={<Mark className="size-3" aria-hidden />}
            picked={own === reader}
            onPick={() => {
              setReader(own);
              setKey("");
            }}
            data-testid={`subject-reader-${own}`}
          >
            <span>
              <span className="block font-medium text-text-primary">
                {t(`knowledge.subjects.${own}`)}
              </span>
              <span className="block text-[13px]">
                {t(`knowledge.subjects.${own}Text`, { size: formats.size(reading.model.bytes) })}
              </span>
            </span>
          </Choice>
        ))}
      </div>
      {isCli && cli !== null ? (
        <div className="space-y-1.5">
          <Label htmlFor={cliId}>{t("knowledge.subjects.whichCli")}</Label>
          <Select value={cli} onValueChange={setCli}>
            <SelectTrigger id={cliId} className="w-full" data-testid="subject-reader-which-cli">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {installed.map(({ kind, displayName }) => (
                <SelectItem key={kind} value={kind}>
                  {displayName}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>
      ) : null}
      {isCli && cli === null ? (
        <p className="text-sm text-text-secondary">{t("knowledge.subjects.noCli")}</p>
      ) : null}
      {service ? (
        <div className="space-y-1.5">
          <Label htmlFor={keyId}>{t("knowledge.subjects.key", { name: service.name })}</Label>
          <Input
            id={keyId}
            type="password"
            autoComplete="off"
            placeholder={t(hasKey ? "knowledge.subjects.keyThere" : "knowledge.subjects.keyNew")}
            value={key}
            onChange={(event) => setKey(event.target.value)}
            data-testid="subject-reader-key"
          />
        </div>
      ) : null}
      <div className="flex flex-wrap items-center justify-end gap-2">
        {children}
        <Button type="submit" size="sm" disabled={!ready} data-testid="subject-reader-save">
          {t(
            reader === "computer" && reading.model.state !== "ready"
              ? "knowledge.subjects.download"
              : "knowledge.subjects.use",
          )}
        </Button>
      </div>
    </form>
  );
}
