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

/** Numbered contract lines. Diff marks every line as added on a first draft. */
export function InitiativeContractBody({ body, preview }: InitiativeContractBodyProps) {
  return (
    <pre className="max-h-[220px] overflow-auto px-4 py-3 font-mono text-[12px] leading-5">
      {linesOf(body).map((own) => (
        <div key={own.id} className={cn("flex gap-3", !preview && "bg-[#dcfce7]")}>
          <span className="w-6 shrink-0 text-right text-text-muted">{own.number}</span>
          {!preview ? <span className="w-3 shrink-0 text-status-emerald">+</span> : null}
          <span className="min-w-0 whitespace-pre-wrap">{own.text}</span>
        </div>
      ))}
    </pre>
  );
}
