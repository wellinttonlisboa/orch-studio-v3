//! Board Kanban projection transport contract.

use orch_application::board::use_cases::get_board_projection::GetBoardProjectionOutput;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::board_projection_card_dto::BoardProjectionCardDto;

/// Projected five-column board payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct BoardProjectionDto {
    pub project_id: String,
    pub cards: Vec<BoardProjectionCardDto>,
    pub agent_working_count: u32,
    pub agent_working_limit: u32,
    pub needs_you_count: u32,
    pub column_counts: Vec<BoardColumnCountDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct BoardColumnCountDto {
    pub column: String,
    pub count: u32,
}

impl From<GetBoardProjectionOutput> for BoardProjectionDto {
    fn from(value: GetBoardProjectionOutput) -> Self {
        Self {
            project_id: value.project_id,
            cards: value.cards.into_iter().map(BoardProjectionCardDto::from).collect(),
            agent_working_count: value.agent_working_count,
            agent_working_limit: value.agent_working_limit,
            needs_you_count: value.needs_you_count,
            column_counts: value
                .column_counts
                .into_iter()
                .map(|(column, count)| BoardColumnCountDto {
                    column: column.as_str().to_owned(),
                    count,
                })
                .collect(),
        }
    }
}
