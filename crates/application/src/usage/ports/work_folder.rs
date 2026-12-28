//! [`WorkFolder`].

use std::path::Path;

/// The copies of a project where the agents work on its cards.
const COPIES: &str = "-code-worktrees-";

/// Where something was done, as a CLI keeps it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkFolder {
    /// Its path.
    Path(String),
    /// Its path with a dash in the place of everything that is not a letter or a digit.
    Flattened(String),
}

impl WorkFolder {
    /// Whether it is a folder, or is inside of it. A flattened name does not tell a folder inside
    /// from another one with a longer name, so only the copies of a project count.
    pub(crate) fn is_in(&self, folder: &str) -> bool {
        match self {
            Self::Path(own) => Path::new(own).starts_with(folder),
            Self::Flattened(own) => own
                .strip_prefix(&flattened(folder))
                .is_some_and(|rest| rest.is_empty() || rest.starts_with(COPIES)),
        }
    }
}

fn flattened(path: &str) -> String {
    let words = path.split(|own: char| !own.is_ascii_alphanumeric());
    words.filter(|own| !own.is_empty()).collect::<Vec<_>>().join("-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flattened_name_is_only_of_its_folder_and_of_the_copies() {
        let is_in =
            |own: &str| WorkFolder::Flattened(own.to_owned()).is_in("/Users/ana/My.Code/shop_api");
        assert!(is_in("Users-ana-My-Code-shop-api"));
        assert!(is_in("Users-ana-My-Code-shop-api-code-worktrees-labels"));
        assert!(!is_in("Users-ana-My-Code-shop-api-v3"));
        assert!(!is_in("Users-ana-My-Code"));
    }
}
