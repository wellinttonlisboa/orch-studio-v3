pub struct UpsertStageHookQuery {
    pub id: String,
    pub project_id: Option<String>,
    pub stage: String,
    pub timing: String,
    pub name: String,
    pub command: String,
    pub timeout_secs: u64,
    pub fail_closed: bool,
    pub enabled: bool,
}
