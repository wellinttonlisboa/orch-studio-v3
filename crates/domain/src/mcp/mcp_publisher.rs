//! [`McpPublisher`].

/// What the registry checked about who published a server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpPublisher {
    /// Whoever controls this account of GitHub.
    GitHub(String),
    /// Whoever controls this domain.
    Domain(String),
}

impl McpPublisher {
    /// Reads who published a server from its name.
    #[must_use]
    pub fn of(name: &str) -> Self {
        let owner = name.split_once('/').map_or(name, |(owner, _)| owner);
        owner.strip_prefix("io.github.").map_or_else(
            || Self::Domain(owner.rsplit('.').collect::<Vec<_>>().join(".")),
            |account| Self::GitHub(account.to_owned()),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::McpPublisher;

    #[test]
    fn the_name_tells_who_published_it() {
        let github = McpPublisher::GitHub("microsoft".to_owned());
        assert_eq!(McpPublisher::of("io.github.microsoft/playwright-mcp"), github);
        let domain = McpPublisher::Domain("microsoft.com".to_owned());
        assert_eq!(McpPublisher::of("com.microsoft/browsers"), domain);
    }
}
