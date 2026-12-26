import type { SupportBundle } from "@/domain/doctor/supportBundle";
import type { SupportBundleDto } from "@/infrastructure/generated/bindings";
import { mapDoctorReport } from "@/infrastructure/transport/mappers/doctorMapper";

export function mapSupportBundle(dto: SupportBundleDto): SupportBundle {
  return {
    version: dto.version,
    os: dto.os,
    arch: dto.arch,
    generatedAtUnixMs: dto.generated_at_unix_ms ?? 0,
    doctor: mapDoctorReport(dto.doctor),
    configDiskUsageBytes: dto.config_disk_usage_bytes ?? 0,
    configEntriesScanned: dto.config_entries_scanned ?? 0,
    worktreeCount: dto.worktree_count ?? 0,
    agentsDetected: dto.agents_detected ?? 0,
    agentsAvailable: dto.agents_available ?? 0,
    agentProfilesCount: dto.agent_profiles_count ?? 0,
    journalErrorCountRecent: dto.journal_error_count_recent ?? 0,
    recentJournalErrorSummaries: dto.recent_journal_error_summaries ?? [],
  };
}
