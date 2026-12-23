pub struct UpdateAdrQuery {
    pub project_id: String,
    pub adr_id: String,
    pub title: String,
    pub context: String,
    pub decision: String,
    pub consequences: String,
    pub status: Option<String>,
}
