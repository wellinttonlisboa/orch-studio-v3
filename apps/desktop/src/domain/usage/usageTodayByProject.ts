import {
  type ProjectUsage,
  tokensOf,
  type UsageAmount,
  type UsageReport,
} from "@/domain/usage/usageReport";

/** A project the usage cards can name. */
export type UsageProjectName = {
  id: string;
  displayName: string;
};

function consumed(amount: UsageAmount): boolean {
  return tokensOf(amount) > 0 || amount.costUsd > 0;
}

/** Whether today's total is zero, so the empty state belongs. */
export function usageTodayIsEmpty(report: UsageReport): boolean {
  return !consumed(report.total);
}

function named(row: ProjectUsage, listed: UsageProjectName[]): ProjectUsage {
  if (row.projectId) {
    return row;
  }
  if (listed.length === 1) {
    const only = listed[0];
    if (only) {
      return { ...row, projectId: only.id, name: only.displayName };
    }
  }
  return row;
}

/**
 * Cards of today's usage by project, from the same report as the header total.
 * Unassigned usage of a single listed project is shown on that project.
 */
export function usageTodayByProject(
  report: UsageReport,
  listed: UsageProjectName[],
): ProjectUsage[] {
  if (usageTodayIsEmpty(report)) {
    return [];
  }
  const rows = report.projects
    .filter((own) => consumed(own.amount))
    .map((own) => named(own, listed))
    .toSorted((left, right) => right.amount.costUsd - left.amount.costUsd);
  if (rows.length > 0) {
    return rows;
  }
  if (listed.length === 1) {
    const only = listed[0];
    if (only) {
      return [
        {
          projectId: only.id,
          name: only.displayName,
          amount: report.total,
          outsideUsd: 0,
        },
      ];
    }
  }
  return [
    {
      projectId: null,
      name: null,
      amount: report.total,
      outsideUsd: 0,
    },
  ];
}
