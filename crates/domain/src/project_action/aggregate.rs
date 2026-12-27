//! [`ProjectAction`].

use super::{ActionIcon, ActionOwner, ProjectActionError, ProjectActionId};

const MAX_NAME: usize = 60;
const MAX_COMMAND: usize = 4_000;

/// What an action is made of.
#[derive(Debug, Clone)]
#[allow(missing_docs)]
pub struct ProjectActionParams {
    pub id: ProjectActionId,
    pub owner: ActionOwner,
    pub name: String,
    pub command: String,
    pub icon: ActionIcon,
    pub shortcut: Option<u8>,
    pub main: bool,
    pub on_new_copy: bool,
    pub trusted: bool,
}

/// A command with a name, that runs in a terminal of the project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectAction {
    id: ProjectActionId,
    owner: ActionOwner,
    name: String,
    command: String,
    icon: ActionIcon,
    shortcut: Option<u8>,
    main: bool,
    on_new_copy: bool,
    trusted: bool,
}

impl ProjectAction {
    /// Checks an action. What the person reads has to be the whole of what runs, so a command has
    /// no characters that a screen does not show.
    pub fn new(own: ProjectActionParams) -> Result<Self, ProjectActionError> {
        let (name, command) = (own.name.trim(), own.command.trim());
        if name.is_empty() || name.chars().count() > MAX_NAME || name.chars().any(char::is_control)
        {
            return Err(ProjectActionError::InvalidName);
        }
        if command.is_empty() || command.len() > MAX_COMMAND || command.chars().any(does_not_show) {
            return Err(ProjectActionError::InvalidCommand);
        }
        if own.shortcut.is_some_and(|digit| !(1..=9).contains(&digit)) {
            return Err(ProjectActionError::InvalidShortcut);
        }
        Ok(Self {
            id: own.id,
            owner: own.owner,
            name: name.to_owned(),
            command: command.to_owned(),
            icon: own.icon,
            shortcut: own.shortcut,
            main: own.main,
            on_new_copy: own.on_new_copy,
            trusted: own.trusted,
        })
    }

    /// Its id.
    #[must_use]
    pub const fn id(&self) -> &ProjectActionId {
        &self.id
    }

    /// Who has it.
    #[must_use]
    pub const fn owner(&self) -> ActionOwner {
        self.owner
    }

    /// How people call it.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// What runs.
    #[must_use]
    pub fn command(&self) -> &str {
        &self.command
    }

    /// Its picture.
    #[must_use]
    pub const fn icon(&self) -> ActionIcon {
        self.icon
    }

    /// Digit that runs it, with a modifier.
    #[must_use]
    pub const fn shortcut(&self) -> Option<u8> {
        self.shortcut
    }

    /// Whether it is the one of the button.
    #[must_use]
    pub const fn main(&self) -> bool {
        self.main
    }

    /// Whether it prepares each new copy of the project, before an agent works there.
    #[must_use]
    pub const fn on_new_copy(&self) -> bool {
        self.on_new_copy
    }

    /// Whether a person of this computer let it run.
    #[must_use]
    pub const fn trusted(&self) -> bool {
        self.trusted
    }
}

/// Control characters, and the ones that turn the direction of the text or take no room.
fn does_not_show(own: char) -> bool {
    own.is_control()
        || matches!(own, '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn action(name: &str, command: &str, shortcut: Option<u8>) -> Result<(), ProjectActionError> {
        ProjectAction::new(ProjectActionParams {
            id: ProjectActionId::new("a").expect("id"),
            owner: ActionOwner::Team,
            name: name.to_owned(),
            command: command.to_owned(),
            icon: ActionIcon::Play,
            shortcut,
            main: false,
            on_new_copy: false,
            trusted: false,
        })
        .map(|_| ())
    }

    #[test]
    fn a_command_is_all_in_sight() {
        assert_eq!(action("Testes é", "pnpm test && echo \"é\"", Some(9)), Ok(()));
        for hidden in ["", "ls\nrm -rf x", "ls \u{1b}[8m", "ls \u{202e}x"] {
            assert_eq!(action("x", hidden, None), Err(ProjectActionError::InvalidCommand));
        }
        assert_eq!(action(" ", "ls", None), Err(ProjectActionError::InvalidName));
        assert_eq!(action("x", "ls", Some(0)), Err(ProjectActionError::InvalidShortcut));
    }
}
