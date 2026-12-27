import type { ActivityText } from "@/domain/journal/activityText";
import type { ActivityTextDto } from "@/infrastructure/generated/bindings";

export function mapActivityText(dto: ActivityTextDto): ActivityText {
  if (dto.kind === "written") {
    return { kind: "written", text: dto.text };
  }
  const values = Object.entries(dto.values).filter((entry): entry is [string, string] =>
    Boolean(entry[1]),
  );
  return { kind: "message", code: dto.code, values: Object.fromEntries(values) };
}
