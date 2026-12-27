import type { TFunction } from "i18next";
import type { AgentProfile } from "@/domain/agentProfile/agentProfile";

/** The profiles that come with the app are named by it; the others keep the name they were given. */
export function agentProfileName(profile: AgentProfile, t: TFunction): string {
  return profile.isBuiltin
    ? t(`agentProfiles.builtin.${profile.slug}.name`, { defaultValue: profile.name })
    : profile.name;
}

/** What the person wrote about the profile, or what the app says about its own. */
export function agentProfileRole(profile: AgentProfile, t: TFunction): string {
  return profile.isBuiltin && !profile.role
    ? t(`agentProfiles.builtin.${profile.slug}.role`, { defaultValue: "" })
    : profile.role;
}
