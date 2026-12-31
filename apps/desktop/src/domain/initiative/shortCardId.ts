import { initialsOf } from "@/domain/project/projectIcon";

/** Short display id such as `SS-48`, derived from the project name and the board card id. */
export function shortCardId(projectName: string, cardId: string | null): string | null {
  if (!cardId) {
    return null;
  }
  const digits = cardId.replace(/\D/g, "");
  const tail = (digits.slice(-2) || "00").padStart(2, "0");
  return `${initialsOf(projectName)}-${tail}`;
}
