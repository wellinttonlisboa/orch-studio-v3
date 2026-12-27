//! [`DocumentSources`].

use super::KnowledgeError;

/// Files and folders of a project that agents are reminded of, chosen by a person.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DocumentSources(Vec<String>);

impl DocumentSources {
    /// Checks the places. Each one is inside of the project.
    pub fn new(paths: Vec<String>) -> Result<Self, KnowledgeError> {
        let mut own: Vec<String> = Vec::new();
        for path in paths {
            let clean = path.trim().trim_start_matches("./").trim_end_matches('/').to_owned();
            let outside = clean.starts_with(['/', '~', '\\'])
                || clean.contains(':')
                || clean.split(['/', '\\']).any(|part| part.is_empty() || part == "..");
            if outside {
                return Err(KnowledgeError::InvalidSource(path));
            }
            if !own.contains(&clean) {
                own.push(clean);
            }
        }
        Ok(Self(own))
    }

    /// Paths in the project, without a slash at the end.
    #[must_use]
    pub fn paths(&self) -> &[String] {
        &self.0
    }

    /// The place that brings a file in.
    #[must_use]
    pub fn that_has(&self, file: &str) -> Option<&str> {
        let has = |own: &&String| {
            file.strip_prefix(own.as_str())
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
        };
        self.0.iter().find(has).map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::DocumentSources;

    #[test]
    fn every_place_is_in_the_project() {
        let own = ["docs/", "./README.md", "docs"].map(str::to_owned).to_vec();
        let own = DocumentSources::new(own).expect("sources");
        assert_eq!(own.paths(), ["docs", "README.md"]);
        assert_eq!(own.that_has("docs/a/b.md"), Some("docs"));
        assert_eq!(own.that_has("docs-old/a.md"), None);
        for path in ["../x", "/etc", "a/../../b", "", "C:\\x", "~/x"] {
            assert!(DocumentSources::new(vec![path.to_owned()]).is_err(), "{path}");
        }
    }
}
