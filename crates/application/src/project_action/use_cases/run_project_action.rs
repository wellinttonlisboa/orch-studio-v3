//! [`RunProjectActionHandler`].

use domain::{
    OpenTerminal, ProjectActionId, ProjectId, TerminalAction, TerminalPlace, TerminalState,
};

use crate::project_action::ports::ProjectActionRepository;
use crate::shared::ports::PortError;
use crate::terminal::ports::Terminals;
use crate::terminal::use_cases::{OpenTerminalHandler, OpenTerminalQuery};

/// Takes away what somebody was typing.
const CLEAR_LINE: &str = "\u{15}";

/// Which action, and in whose folder.
pub struct RunProjectActionQuery {
    /// Its project.
    pub project_id: String,
    /// The action.
    pub action_id: String,
    /// Where it runs.
    pub place: TerminalPlace,
}

/// Runs an action in a terminal that the person sees. Each place has one terminal for each
/// action: one that works is given back as it is, and one that ended its work runs it again.
pub struct RunProjectActionHandler<'a> {
    actions: &'a dyn ProjectActionRepository,
    terminals: &'a dyn Terminals,
    opening: OpenTerminalHandler<'a>,
}

impl<'a> RunProjectActionHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        actions: &'a dyn ProjectActionRepository,
        terminals: &'a dyn Terminals,
        opening: OpenTerminalHandler<'a>,
    ) -> Self {
        Self { actions, terminals, opening }
    }

    /// Runs the use case.
    pub async fn handle(&self, query: RunProjectActionQuery) -> Result<OpenTerminal, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let id = ProjectActionId::new(query.action_id).map_err(PortError::rejected)?;
        if query.place.project_id() != Some(&project_id) {
            return Err(PortError::invalid("request.invalid_value", "place"));
        }
        let actions = self.actions.list(&project_id).await?;
        let action = actions.into_iter().find(|own| own.id() == &id);
        let action = action.ok_or_else(|| PortError::missing("action.not_found", ""))?;
        if !action.trusted() {
            let subject = action.name().to_owned();
            return Err(PortError::Refused { code: "action.not_trusted", subject });
        }
        let open = self.terminals.list().await?.into_iter().find(|own| {
            own.session.place == query.place
                && own.session.action.as_ref().is_some_and(|own| own.id == id)
        });
        let session = match open {
            Some(own) if matches!(own.state, TerminalState::Running(_)) => return Ok(own),
            Some(own) if own.state == TerminalState::Idle => own.session,
            ended => {
                if let Some(own) = ended {
                    self.terminals.close(&own.session.id).await?;
                }
                let action = TerminalAction { id, name: action.name().to_owned() };
                let query = OpenTerminalQuery { place: query.place, action: Some(action) };
                self.opening.handle(query).await?
            }
        };
        // Typed, as the person would: it is in sight, in the history of the shell, and can be
        // stopped as any other program.
        let line = format!("{CLEAR_LINE}{}\r", action.command());
        self.terminals.write(&session.id, line.as_bytes()).await?;
        Ok(OpenTerminal { session, state: TerminalState::Idle })
    }
}
