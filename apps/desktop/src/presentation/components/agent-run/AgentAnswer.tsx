import { Brain, FileText, GitMerge, MessageCircleQuestion } from "lucide-react";
import { useTranslation } from "react-i18next";
import { type AnswerPart, answerParts } from "@/domain/agentRun/agentRunTimeline";
import { MarkdownText } from "@/presentation/components/common/MarkdownText";
import { Badge } from "@/presentation/components/ui/badge";
import { cn } from "@/presentation/lib/cn";

const ICONS = {
  questions: MessageCircleQuestion,
  memories: Brain,
  merge: GitMerge,
  document: FileText,
} as const;

function labelOf(part: Exclude<AnswerPart, { type: "text" | "document" }>): string {
  if (part.type === "questions") {
    return "cardJourney.run.askedQuestions";
  }
  if (part.type === "merge") {
    return "cardJourney.run.proposedMerge";
  }
  return part.none ? "cardJourney.run.learnedNothing" : "cardJourney.run.toldLearned";
}

/** Words of the agent. What it wrote for the app shows as what the app did with it. */
export function AgentAnswer({ text, quiet = false }: { text: string; quiet?: boolean }) {
  const { t } = useTranslation();
  return (
    <div
      className={cn(
        "max-w-[780px] space-y-2 px-2.5 py-1 text-sm leading-[21px]",
        quiet && "p-0 text-[13px] text-text-secondary",
      )}
    >
      {answerParts(text).map((part, place) => {
        const key = `${place}-${part.type}`;
        if (part.type === "text") {
          return <MarkdownText key={key} text={part.text} />;
        }
        const Icon = ICONS[part.type];
        return (
          <Badge key={key} variant="info" className="mr-2">
            <Icon aria-hidden />
            {part.type === "document"
              ? t("cardJourney.run.wroteDocument", { path: part.path })
              : t(labelOf(part))}
          </Badge>
        );
      })}
    </div>
  );
}
