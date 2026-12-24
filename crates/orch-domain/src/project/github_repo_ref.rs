//! [`GitHubRepoRef`] validated GitHub clone URL.

use super::error::ProjectError;

/// Normalized GitHub repository reference safe for `git clone`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitHubRepoRef {
    owner: String,
    repo: String,
    clone_url: String,
}

impl GitHubRepoRef {
    /// Parses shorthand, HTTPS, or SSH GitHub inputs.
    pub fn parse(raw: &str) -> Result<Self, ProjectError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(ProjectError::InvalidGitHubRepo("empty input".to_owned()));
        }
        if trimmed.starts_with('-') {
            return Err(ProjectError::InvalidGitHubRepo(
                "refusing flag-like input".to_owned(),
            ));
        }
        if trimmed.chars().any(char::is_whitespace) {
            return Err(ProjectError::InvalidGitHubRepo(
                "whitespace is not allowed".to_owned(),
            ));
        }
        if trimmed.chars().any(|c| c.is_control()) {
            return Err(ProjectError::InvalidGitHubRepo(
                "control characters are not allowed".to_owned(),
            ));
        }
        if trimmed.contains("..") {
            return Err(ProjectError::InvalidGitHubRepo(
                "path traversal is not allowed".to_owned(),
            ));
        }

        if let Some(rest) = trimmed.strip_prefix("git@github.com:") {
            return Self::from_owner_repo_segments(rest);
        }

        if let Some(rest) = trimmed.strip_prefix("https://github.com/") {
            return Self::from_owner_repo_segments(rest.trim_end_matches('/'));
        }

        if trimmed.strip_prefix("http://github.com/").is_some() {
            return Err(ProjectError::InvalidGitHubRepo(
                "only https github.com URLs are allowed".to_owned(),
            ));
        }

        if trimmed.contains("://") {
            return Err(ProjectError::InvalidGitHubRepo(
                "only github.com hosts are allowed".to_owned(),
            ));
        }

        Self::from_owner_repo_segments(trimmed)
    }

    fn from_owner_repo_segments(raw: &str) -> Result<Self, ProjectError> {
        let mut path = raw;
        if let Some(stripped) = path.strip_suffix(".git") {
            path = stripped;
        }
        let mut segments = path.split('/').filter(|s| !s.is_empty());
        let owner = segments.next().ok_or_else(|| {
            ProjectError::InvalidGitHubRepo("missing owner segment".to_owned())
        })?;
        let repo = segments.next().ok_or_else(|| {
            ProjectError::InvalidGitHubRepo("missing repository segment".to_owned())
        })?;
        if segments.next().is_some() {
            return Err(ProjectError::InvalidGitHubRepo(
                "unexpected extra path segments".to_owned(),
            ));
        }
        validate_segment(owner)?;
        validate_segment(repo)?;

        let clone_url = format!("https://github.com/{owner}/{repo}.git");
        Ok(Self {
            owner: owner.to_owned(),
            repo: repo.to_owned(),
            clone_url,
        })
    }

    /// Owner login.
    #[must_use]
    pub fn owner(&self) -> &str {
        &self.owner
    }

    /// Repository name.
    #[must_use]
    pub fn repo(&self) -> &str {
        &self.repo
    }

    /// Normalized HTTPS clone URL passed to git.
    #[must_use]
    pub fn clone_url(&self) -> &str {
        &self.clone_url
    }
}

fn validate_segment(segment: &str) -> Result<(), ProjectError> {
    if segment.is_empty() || segment.starts_with('-') {
        return Err(ProjectError::InvalidGitHubRepo(format!(
            "invalid segment: {segment}"
        )));
    }
    if !segment
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    {
        return Err(ProjectError::InvalidGitHubRepo(format!(
            "invalid segment: {segment}"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::GitHubRepoRef;

    #[test]
    fn parses_shorthand() {
        let repo = GitHubRepoRef::parse("rust-lang/rust").expect("parse");
        assert_eq!(repo.clone_url(), "https://github.com/rust-lang/rust.git");
    }

    #[test]
    fn parses_https_and_ssh() {
        assert_eq!(
            GitHubRepoRef::parse("https://github.com/org/repo.git")
                .expect("https")
                .clone_url(),
            "https://github.com/org/repo.git"
        );
        assert_eq!(
            GitHubRepoRef::parse("git@github.com:org/repo.git")
                .expect("ssh")
                .clone_url(),
            "https://github.com/org/repo.git"
        );
    }

    #[test]
    fn rejects_flag_injection_and_foreign_hosts() {
        assert!(GitHubRepoRef::parse("-upload-pack=evil").is_err());
        assert!(GitHubRepoRef::parse("owner/repo name").is_err());
        assert!(GitHubRepoRef::parse("https://gitlab.com/o/r").is_err());
        assert!(GitHubRepoRef::parse("http://github.com/o/r").is_err());
    }
}