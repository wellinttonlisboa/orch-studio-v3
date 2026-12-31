import { useTranslation } from "react-i18next";
import { cn } from "@/presentation/lib/cn";

type InitiativeContractBodyProps = {
  body: string;
  preview: boolean;
};

type ContractLine = {
  id: string;
  number: number;
  text: string;
};

function linesOf(body: string): ContractLine[] {
  return body.split("\n").map((text, offset) => ({
    id: `line-${offset + 1}`,
    number: offset + 1,
    text,
  }));
}

/** Numbered contract lines. Diff marks a first draft as added, with a hunk header. */
export function InitiativeContractBody({ body, preview }: InitiativeContractBodyProps) {
  const { t } = useTranslation();
  const lines = linesOf(body);
  return (
    <pre className="min-h-0 flex-1 px-0 py-0 font-mono text-[12px] leading-[18px]">
      {!preview ? (
        <div className="bg-[#eef2ff] px-4 py-1 text-text-muted">
          {t("initiative.diffHunk", { count: lines.length })}
        </div>
      ) : null}
      {lines.map((own) => (
        <div key={own.id} className={cn("flex gap-3 px-4", !preview && "bg-[#dcfce7]")}>
          <span className="w-6 shrink-0 text-right text-text-muted">{own.number}</span>
          {!preview ? <span className="w-3 shrink-0 text-status-emerald">+</span> : null}
          <span className="min-w-0 whitespace-pre-wrap">{own.text || " "}</span>
        </div>
      ))}
    </pre>
  );
}
