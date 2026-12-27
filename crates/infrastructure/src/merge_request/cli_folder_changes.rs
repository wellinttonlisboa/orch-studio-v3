//! [`CliFolderChanges`].

use std::collections::HashMap;
use std::path::Path;

use application::merge_request::ports::FolderChanges;
use application::shared::ports::PortError;
use domain::{CommitMessage, FileDiff, OutgoingFile, OutgoingFileKind};

use super::person_git::person_git;

/// A larger file is not read to show it.
const MOST_BYTES: u64 = 1024 * 1024;
/// The end of what the checks wrote says why.
const MOST_CHARS: usize = 4_000;
/// Options that a person may have changed, and that change what a diff looks like.
const PLAIN: [&str; 5] = ["diff", "--no-color", "--no-ext-diff", "--no-renames", "HEAD"];

/// Reads and commits changes with the `git` of the person.
#[derive(Debug, Default, Clone, Copy)]
pub struct CliFolderChanges;

async fn read(folder: &str, args: &[&str], paths: &[&str]) -> Result<String, PortError> {
    let output = person_git(folder, args, paths).await?;
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
    }
    Err(PortError::Git(String::from_utf8_lossy(&output.stderr).trim().to_owned()))
}

/// Text of a file that Git does not know yet. None for one that is not text, or is too large.
async fn text_of(folder: &str, path: &str) -> Option<String> {
    let file = Path::new(folder).join(path);
    // A link may lead out of the project.
    let about = tokio::fs::symlink_metadata(&file).await.ok()?;
    if !about.is_file() || about.len() > MOST_BYTES {
        return None;
    }
    let bytes = tokio::fs::read(&file).await.ok()?;
    if bytes.contains(&0) { None } else { String::from_utf8(bytes).ok() }
}

/// Lines added and removed by file, from `git diff --numstat -z`.
fn counts(numstat: &str) -> HashMap<&str, (u32, u32)> {
    let rows = numstat.split('\0').filter_map(|row| {
        let mut parts = row.splitn(3, '\t');
        // A file that is not text has a dash.
        let mut number = || parts.next().map(|own| own.parse().unwrap_or(0));
        let (added, removed) = (number()?, number()?);
        Some((parts.next()?, (added, removed)))
    });
    rows.collect()
}

#[async_trait::async_trait]
impl FolderChanges for CliFolderChanges {
    async fn files(&self, folder: &str) -> Result<Vec<OutgoingFile>, PortError> {
        let status = ["status", "--porcelain=v1", "-z", "--untracked-files=all", "--no-renames"];
        let status = read(folder, &status, &[]).await?;
        let numstat = [&PLAIN[..], &["--numstat", "-z"]].concat();
        let numstat = read(folder, &numstat, &[]).await?;
        let counts = counts(&numstat);
        let mut files = Vec::new();
        for row in status.split('\0') {
            let Some((state, path)) = row.split_at_checked(3) else { continue };
            // Another repository inside of this one.
            if path.ends_with('/') {
                continue;
            }
            let state = state.trim_end();
            let kind = if state == "??" || state.starts_with('A') || state == " A" {
                OutgoingFileKind::Added
            } else if state.contains('D') {
                OutgoingFileKind::Deleted
            } else {
                OutgoingFileKind::Modified
            };
            let (added, removed) = if state == "??" {
                let lines = text_of(folder, path).await.map_or(0, |own| own.lines().count());
                (u32::try_from(lines).unwrap_or(u32::MAX), 0)
            } else {
                counts.get(path).copied().unwrap_or_default()
            };
            files.push(OutgoingFile { path: path.to_owned(), kind, added, removed });
        }
        files.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(files)
    }

    async fn lines(&self, folder: &str, file: &OutgoingFile) -> Result<FileDiff, PortError> {
        // `git diff` has no list of paths, and this one comes from the list of changes.
        let args = [&PLAIN[..], &["--", &file.path]].concat();
        let mut diff = read(folder, &args, &[]).await?;
        if diff.is_empty() && file.kind == OutgoingFileKind::Added {
            let text = text_of(folder, &file.path).await.unwrap_or_default();
            diff =
                text.lines().fold("@@ -0,0 +1 @@\n".to_owned(), |all, own| all + "+" + own + "\n");
        }
        let too_large = u64::try_from(diff.len()).unwrap_or(u64::MAX) > MOST_BYTES;
        Ok(FileDiff {
            path: file.path.clone(),
            previous_path: None,
            hunks: if too_large { Vec::new() } else { FileDiff::read_hunks(&diff) },
            left_out: too_large,
        })
    }

    async fn commit(
        &self,
        folder: &str,
        files: &[OutgoingFile],
        message: &CommitMessage,
    ) -> Result<(), PortError> {
        let paths: Vec<_> = files.iter().map(|own| own.path.as_str()).collect();
        let new = files.iter().filter(|own| own.kind == OutgoingFileKind::Added);
        let new: Vec<_> = new.map(|own| own.path.as_str()).collect();
        if !new.is_empty() {
            read(folder, &["add", "--intent-to-add"], &new).await?;
        }
        // Only these files, whatever else the person put aside for another commit.
        let args = ["commit", "--quiet", "--only", "--message", message.as_str()];
        let output = person_git(folder, &args, &paths).await?;
        if output.status.success() {
            return Ok(());
        }
        if !new.is_empty() {
            let _ = person_git(folder, &["reset", "--quiet"], &new).await;
        }
        let (out, err) =
            (String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        let said = format!("{}\n{}", out.trim(), err.trim()).trim().to_owned();
        if said.contains("Please tell me who you are") {
            let subject = String::new();
            return Err(PortError::Refused { code: "merge_request.no_identity", subject });
        }
        let skip = said.chars().count().saturating_sub(MOST_CHARS);
        let subject = said.chars().skip(skip).collect();
        Err(PortError::Refused { code: "merge_request.commit_refused", subject })
    }
}

#[cfg(test)]
mod tests {
    use std::process::Command as StdCommand;

    use super::*;

    fn git(folder: &Path, args: &[&str]) -> String {
        let done = StdCommand::new("git").args(args).current_dir(folder).output().expect("git");
        assert!(done.status.success(), "{args:?}: {}", String::from_utf8_lossy(&done.stderr));
        String::from_utf8_lossy(&done.stdout).trim().to_owned()
    }

    fn repository() -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("folder");
        let own = dir.path();
        git(own, &["init", "-q", "-b", "main"]);
        git(own, &["config", "user.name", "Ana"]);
        git(own, &["config", "user.email", "a@b"]);
        git(own, &["config", "commit.gpgsign", "false"]);
        for name in ["changed.txt", "gone.txt", "other.txt"] {
            std::fs::write(own.join(name), "one\ntwo\n").expect("write");
        }
        git(own, &["add", "."]);
        git(own, &["commit", "-q", "-m", "a"]);
        dir
    }

    #[tokio::test]
    async fn only_what_was_picked_goes_in_the_commit() {
        let dir = repository();
        let own = dir.path();
        std::fs::write(own.join("changed.txt"), "one\n2\n").expect("write");
        std::fs::remove_file(own.join("gone.txt")).expect("delete");
        std::fs::create_dir(own.join("a b")).expect("folder");
        std::fs::write(own.join("a b/*çã.txt"), "x\ny").expect("write");
        std::fs::write(own.join(".env"), "KEY=1").expect("write");
        std::fs::write(own.join("other.txt"), "mine").expect("write");
        git(own, &["add", "other.txt"]);

        let folder = own.to_str().expect("path");
        let files = CliFolderChanges.files(folder).await.expect("files");
        let seen: Vec<_> = files
            .iter()
            .map(|own| (own.path.as_str(), own.kind.as_str(), own.added, own.removed))
            .collect();
        assert_eq!(
            seen,
            [
                (".env", "added", 1, 0),
                ("a b/*çã.txt", "added", 2, 0),
                ("changed.txt", "modified", 1, 1),
                ("gone.txt", "deleted", 0, 2),
                ("other.txt", "modified", 1, 2),
            ]
        );
        let new = CliFolderChanges.lines(folder, &files[1]).await.expect("lines");
        assert_eq!((new.counts(), new.hunks[0][1].new_number), ((2, 0), Some(2)));
        let changed = CliFolderChanges.lines(folder, &files[2]).await.expect("lines");
        assert_eq!(changed.counts(), (1, 1));

        let message = CommitMessage::new("--amend").expect("message");
        CliFolderChanges.commit(folder, &files[1..4], &message).await.expect("commit");
        assert_eq!(git(own, &["log", "--format=%an %s"]), "Ana --amend\nAna a");
        let left = CliFolderChanges.files(folder).await.expect("files");
        let left: Vec<_> = left.iter().map(|own| own.path.as_str()).collect();
        assert_eq!(left, [".env", "other.txt"]);
        assert_eq!(git(own, &["diff", "--cached", "--name-only"]), "other.txt");
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_check_that_refuses_tells_why_and_leaves_everything_as_it_was() {
        use std::os::unix::fs::PermissionsExt;

        let dir = repository();
        let own = dir.path();
        let hook = own.join(".git/hooks/pre-commit");
        std::fs::create_dir_all(own.join(".git/hooks")).expect("folder");
        std::fs::write(&hook, "#!/bin/sh\necho 'lint: new.txt, line 1'\nexit 1\n").expect("write");
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).expect("mode");
        std::fs::write(own.join("new.txt"), "x").expect("write");
        let folder = own.to_str().expect("path");
        let files = CliFolderChanges.files(folder).await.expect("files");
        let message = CommitMessage::new("b").expect("message");
        let error = CliFolderChanges.commit(folder, &files, &message).await.expect_err("refused");
        assert_eq!(error.message(), ("merge_request.commit_refused", "lint: new.txt, line 1"));
        assert_eq!(CliFolderChanges.files(folder).await.expect("files"), files);
        assert_eq!(git(own, &["status", "--porcelain"]), "?? new.txt");
    }
}
