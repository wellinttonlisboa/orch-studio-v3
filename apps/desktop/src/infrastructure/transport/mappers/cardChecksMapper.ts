import type { CardChecks, SpecCheckLevel, SpecCheckReport } from "@/domain/board/cardChecks";
import { parseCardWorkStage } from "@/domain/board/cardStage";
import type { CardChecksDto, SpecCheckReportDto } from "@/infrastructure/generated/bindings";

function mapReport(dto: SpecCheckReportDto): SpecCheckReport {
  return {
    summary: dto.summary,
    outdated: dto.outdated,
    items: dto.items.map(({ level, title, text, solved_in }) => ({
      level: level as SpecCheckLevel,
      title,
      text,
      solvedIn: solved_in ? parseCardWorkStage(solved_in) : null,
    })),
  };
}

export function mapCardChecks(dto: CardChecksDto): CardChecks {
  return {
    checklist: dto.checklist,
    analysis: dto.analysis ? mapReport(dto.analysis) : null,
    convergence: dto.convergence ? mapReport(dto.convergence) : null,
  };
}
