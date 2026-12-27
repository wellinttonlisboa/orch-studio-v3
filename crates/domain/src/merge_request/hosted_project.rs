//! [`HostedProject`].

use super::code_host::CodeHost;
use super::error::MergeRequestError;

/// Services that are surely not GitLab.
const OTHERS: [&str; 5] =
    ["github.com", "bitbucket.org", "dev.azure.com", "codeberg.org", "git.sr.ht"];

/// Where a project lives in GitLab.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HostedProject {
    /// The server.
    pub host: CodeHost,
    /// Groups and name, as `team/tools/portal`.
    pub path: String,
}

impl HostedProject {
    /// Finds the project from a remote of Git, as `git@gitlab.example.com:team/portal.git`. A user
    /// or a password in it is left out.
    pub fn from_remote(remote: &str) -> Result<Self, MergeRequestError> {
        let (host, path, encrypted) =
            parts(remote.trim()).ok_or(MergeRequestError::UnknownRemote)?;
        let path = path.trim_matches('/');
        let path = path.strip_suffix(".git").unwrap_or(path).trim_end_matches('/');
        let path_ok = path.contains('/')
            && path.split('/').all(|part| !matches!(part, "" | "." | ".."))
            && !path.contains(['?', '#', '%', '\\'])
            && !path.contains(char::is_whitespace);
        let host = CodeHost::new(host, encrypted).filter(|_| path_ok);
        let host = host.ok_or(MergeRequestError::UnknownRemote)?;
        let other = |own: &str| {
            host.name() == own
                || host.name().strip_suffix(own).is_some_and(|own| own.ends_with('.'))
        };
        if OTHERS.iter().any(|own| other(own)) {
            return Err(MergeRequestError::NotGitLab(host.name().to_owned()));
        }
        Ok(Self { host, path: path.to_owned() })
    }

    /// Page of a merge request.
    #[must_use]
    pub fn merge_request_page(&self, number: u64) -> String {
        format!("{}/{}/-/merge_requests/{number}", self.host, self.path)
    }
}

/// Host, path, and whether what goes there is encrypted.
fn parts(remote: &str) -> Option<(&str, &str, bool)> {
    fn without_user(host: &str) -> &str {
        host.rsplit('@').next().unwrap_or(host)
    }
    let Some((scheme, rest)) = remote.split_once("://") else {
        let (host, path) = remote.split_once(':')?;
        // A letter alone is a disk of Windows, and a bar comes only in a folder.
        let is_folder = host.len() < 2 || host.contains(['/', '\\']);
        return (!is_folder).then(|| (without_user(host), path, true));
    };
    let (host, path) = rest.split_once('/')?;
    let host = without_user(host);
    match scheme.to_ascii_lowercase().as_str() {
        // The port of SSH says nothing about the one of the site.
        "ssh" | "git+ssh" => Some((host.split(':').next().unwrap_or(host), path, true)),
        "https" => Some((host, path, true)),
        "http" => Some((host, path, false)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_remote_tells_the_project_without_its_credentials() {
        for (remote, host, path) in [
            ("git@gitlab.com:team/portal.git", "https://gitlab.com", "team/portal"),
            ("ssh://git@git.example.com:2222/a/b/c.git", "https://git.example.com", "a/b/c"),
            ("https://ana:secret@GitLab.example.com/a/b", "https://gitlab.example.com", "a/b"),
            ("https://git.example.com:8443/a/b.git/", "https://git.example.com:8443", "a/b"),
            ("http://10.0.0.2/a/b.git", "http://10.0.0.2", "a/b"),
        ] {
            let own = HostedProject::from_remote(remote).expect(remote);
            assert_eq!((own.host.to_string().as_str(), own.path.as_str()), (host, path));
        }
        let own = HostedProject::from_remote("git@gitlab.com:team/portal.git").expect("project");
        assert_eq!(own.merge_request_page(7), "https://gitlab.com/team/portal/-/merge_requests/7");
    }

    #[test]
    fn what_is_not_a_project_of_gitlab_is_refused() {
        for remote in [
            "",
            "/srv/git/portal.git",
            "../portal",
            "C:\\git\\portal",
            "C:/git/portal",
            "file:///srv/a/b.git",
            "https://gitlab.com",
            "https://gitlab.com/portal",
            "https://gitlab.com/a/../b",
            "https://good.com?x=/a/b",
            "git@-oops:a/b",
        ] {
            let own = HostedProject::from_remote(remote);
            assert_eq!(own, Err(MergeRequestError::UnknownRemote), "{remote}");
        }
        let github = HostedProject::from_remote("git@github.com:a/b.git");
        assert_eq!(github, Err(MergeRequestError::NotGitLab("github.com".to_owned())));
        let azure = HostedProject::from_remote("git@ssh.dev.azure.com:v3/a/b/c");
        assert_eq!(azure, Err(MergeRequestError::NotGitLab("ssh.dev.azure.com".to_owned())));
    }
}
