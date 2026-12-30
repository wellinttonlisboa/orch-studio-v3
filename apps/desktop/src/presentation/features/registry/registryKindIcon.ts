import { type LucideIcon, ScrollText, ShieldAlert, Sparkles, User, Workflow } from "lucide-react";
import type { ItemKind } from "@/domain/registry/itemKind";

/** Lucide icon of a registry item kind, matching the approved mockups. */
export const REGISTRY_KIND_ICON: Record<ItemKind, LucideIcon> = {
  skill: Sparkles,
  rule: ScrollText,
  hook: ShieldAlert,
  workflow: Workflow,
  profile: User,
};
