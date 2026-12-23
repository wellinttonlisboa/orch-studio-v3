use orch_domain::AgentQuestionChoice;

pub struct AskAgentQuestionQuery {
    pub project_id: String,
    pub card_id: String,
    pub prompt: String,
    pub choices: Vec<AgentQuestionChoice>,
    pub blocking: bool,
}
