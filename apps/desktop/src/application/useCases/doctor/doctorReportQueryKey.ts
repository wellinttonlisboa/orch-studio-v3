/** Every report, or the one of a project. With null, the one of this computer. */
export function doctorReportQueryKey(projectId?: string | null) {
  return projectId === undefined
    ? (["doctor-report"] as const)
    : (["doctor-report", projectId ?? "computer"] as const);
}
