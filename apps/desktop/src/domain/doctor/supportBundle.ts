import type { DoctorReport } from "@/domain/doctor/doctorReport";

export type SupportBundle = {
  version: string;
  os: string;
  arch: string;
  generatedAtUnixMs: number;
  doctor: DoctorReport;
  configDiskUsageBytes: number;
  configEntriesScanned: number;
  worktreeCount: number;
  agentsDetected: number;
  agentsAvailable: number;
  agentProfilesCount: number;
  journalErrorCountRecent: number;
  recentJournalErrorSummaries: string[];
};
