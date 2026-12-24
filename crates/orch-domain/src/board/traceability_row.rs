//! [`TraceabilityRow`] — acceptance criterion linkage.

/// Links acceptance criteria to tests, tasks, and findings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceabilityRow {
    criterion_key: String,
    linked_test_case: Option<String>,
    linked_task: Option<String>,
    linked_finding: Option<String>,
}

impl TraceabilityRow {
    /// Creates a traceability matrix row.
    #[must_use]
    pub fn new(criterion_id: impl Into<String>) -> Self {
        Self {
            criterion_key: criterion_id.into(),
            linked_test_case: None,
            linked_task: None,
            linked_finding: None,
        }
    }

    /// Links a test case id.
    #[must_use]
    pub fn with_test_case(mut self, test_case_id: impl Into<String>) -> Self {
        self.linked_test_case = Some(test_case_id.into());
        self
    }

    /// Links a task id.
    #[must_use]
    pub fn with_task(mut self, task_id: impl Into<String>) -> Self {
        self.linked_task = Some(task_id.into());
        self
    }

    /// Links a finding id.
    #[must_use]
    pub fn with_finding(mut self, finding_id: impl Into<String>) -> Self {
        self.linked_finding = Some(finding_id.into());
        self
    }

    /// Acceptance criterion id.
    #[must_use]
    pub fn criterion_id(&self) -> &str {
        &self.criterion_key
    }

    /// Linked test case id when present.
    #[must_use]
    pub fn test_case_id(&self) -> Option<&str> {
        self.linked_test_case.as_deref()
    }

    /// Linked task id when present.
    #[must_use]
    pub fn task_id(&self) -> Option<&str> {
        self.linked_task.as_deref()
    }

    /// Linked finding id when present.
    #[must_use]
    pub fn finding_id(&self) -> Option<&str> {
        self.linked_finding.as_deref()
    }
}
