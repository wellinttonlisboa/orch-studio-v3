pub struct UpdateMemoryQuery {
    pub project_id: String,
    pub memory_id: String,
    pub title: String,
    pub content: String,
    pub tags: Vec<String>,
    pub source: String,
    pub kind: String,
}
