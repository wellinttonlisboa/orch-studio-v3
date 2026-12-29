//! [`CopyMerging`].

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Stdio;

use application::shared::ports::PortError;
use domain::{ConflictedFile, FileConflict, MergeAnswer, MergeSide, MergeWork, merged_text};
use sha2::{Digest as _, Sha256};
use tokio::io::AsyncWriteExt as _;
use tokio::process::Command;

use super::conflict_markers::{MARKER_LETTERS, NAMES, pieces_of};

/// A file in a tree of git.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Entry {
    mode: String,
    blob: String,
}

/// How a file ends.
#[derive(Debug)]
enum Outcome {
    /// With this in it. None when it is deleted.
    Settled(Option<Entry>),
    /// As soon as somebody decides.
    Open { file: ConflictedFile, sides: Sides },
}

/// A file before, in the project, and in the copy.
#[derive(Debug, Clone)]
struct Sides {
    base: Option<Entry>,
    project: Option<Entry>,
    copy: Option<Entry>,
}

/// The project and a copy of it brought together, in trees of git: no file of a person changes.
#[derive(Debug)]
pub(super) struct CopyMerging<'a> {
    /// Top folder of the repository.
    root: &'a Path,
    /// The project as it is now.
    project_tree: String,
    files: BTreeMap<String, Outcome>,
}

async fn git_with(
    root: &Path,
    args: &[&str],
    index: Option<&Path>,
    input: &[u8],
) -> Result<std::process::Output, PortError> {
    let failed = |e: std::io::Error| PortError::Git(format!("git {}: {e}", args.join(" ")));
    let mut command = Command::new("git");
    command.args(args).current_dir(root);
    if let Some(index) = index {
        command.env("GIT_INDEX_FILE", index);
    }
    command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command.spawn().map_err(failed)?;
    if let Some(mut stdin) = child.stdin.take() {
        // When git gives up early, its error says more than the closed pipe.
        let _ = stdin.write_all(input).await;
    }
    child.wait_with_output().await.map_err(failed)
}

fn done(output: std::process::Output) -> Result<Vec<u8>, PortError> {
    if output.status.success() {
        return Ok(output.stdout);
    }
    Err(PortError::Git(String::from_utf8_lossy(&output.stderr).trim().to_owned()))
}

/// What is different between two trees, by path, with the file on each side.
async fn changes(
    root: &Path,
    from: &str,
    to: &str,
) -> Result<BTreeMap<String, (Option<Entry>, Option<Entry>)>, PortError> {
    let args = ["diff-tree", "-r", "-z", "--raw", "--no-renames", "--no-abbrev", from, to];
    let told = done(git_with(root, &args, None, &[]).await?)?;
    let told = String::from_utf8_lossy(&told);
    let mut words = told.split('\0');
    let mut all = BTreeMap::new();
    // `:100644 100644 <blob> <blob> M`, and then the path.
    while let (Some(own), Some(path)) = (words.next(), words.next()) {
        let own: Vec<_> = own.trim_start_matches(':').split(' ').collect();
        let [mode_before, mode_after, before, after, _] = own[..] else { continue };
        let entry = |mode: &str, blob: &str| {
            let there = mode != "000000";
            there.then(|| Entry { mode: mode.to_owned(), blob: blob.to_owned() })
        };
        all.insert(path.to_owned(), (entry(mode_before, before), entry(mode_after, after)));
    }
    Ok(all)
}

async fn read(root: &Path, entry: Option<&Entry>) -> Result<Vec<u8>, PortError> {
    let Some(entry) = entry else { return Ok(Vec::new()) };
    done(git_with(root, &["cat-file", "blob", &entry.blob], None, &[]).await?)
}

async fn write(root: &Path, bytes: &[u8]) -> Result<String, PortError> {
    let blob = done(git_with(root, &["hash-object", "-w", "--stdin"], None, bytes).await?)?;
    Ok(String::from_utf8_lossy(&blob).trim().to_owned())
}

fn is_plain(entry: Option<&Entry>) -> bool {
    entry.is_none_or(|own| own.mode.starts_with("100"))
}

/// Ends of the names of things that may be decided: what they say depends only on these.
pub(super) fn conflict_id(parts: &[&str]) -> String {
    use std::fmt::Write as _;
    let mut hash = Sha256::new();
    for part in parts {
        hash.update(part.len().to_le_bytes());
        hash.update(part);
    }
    hash.finalize().iter().take(8).fold(String::new(), |mut all, byte| {
        let _ = write!(all, "{byte:02x}");
        all
    })
}

impl<'a> CopyMerging<'a> {
    /// Brings two trees that began from the same commit together.
    pub(super) async fn of(
        root: &'a Path,
        base: &str,
        project_tree: String,
        copy_tree: &str,
    ) -> Result<Self, PortError> {
        let in_project = changes(root, base, &project_tree).await?;
        let mut files = BTreeMap::new();
        for (path, (before, copy)) in changes(root, base, copy_tree).await? {
            let outcome = match in_project.get(&path) {
                Some((_, project)) if *project != copy => {
                    let sides = Sides { base: before, project: project.clone(), copy };
                    settle(root, &path, sides).await?
                }
                _ => Outcome::Settled(copy),
            };
            files.insert(path, outcome);
        }
        Ok(Self { root, project_tree, files })
    }

    /// Files that wait for somebody.
    pub(super) fn conflicts(&self) -> Vec<ConflictedFile> {
        let open = self.files.values().filter_map(|own| match own {
            Outcome::Open { file, .. } => Some(file.clone()),
            Outcome::Settled(_) => None,
        });
        open.collect()
    }

    /// What to change in the project, as a patch. Refused while something is open.
    pub(super) async fn patch(self, work: &MergeWork, index: &Path) -> Result<Vec<u8>, PortError> {
        let root = self.root;
        let mut lines = String::new();
        for (path, outcome) in self.files {
            let entry = match outcome {
                Outcome::Settled(entry) => entry,
                Outcome::Open { file, sides } => decided(root, &file, sides, work).await?,
            };
            let gone = Entry { mode: "0".to_owned(), blob: "0".repeat(self.project_tree.len()) };
            let entry = entry.unwrap_or(gone);
            lines.extend([&entry.mode, " ", &entry.blob, "\t", &path, "\0"]);
        }
        done(git_with(root, &["read-tree", &self.project_tree], Some(index), &[]).await?)?;
        let args = ["update-index", "-z", "--index-info"];
        done(git_with(root, &args, Some(index), lines.as_bytes()).await?)?;
        let tree = done(git_with(root, &["write-tree"], Some(index), &[]).await?)?;
        let tree = String::from_utf8_lossy(&tree).trim().to_owned();
        let args = ["diff-tree", "-r", "-p", "--binary", "--full-index", "--no-renames"];
        let args = [&args[..], &["--no-ext-diff", "--no-color", "--src-prefix=a/"]].concat();
        let args = [&args[..], &["--dst-prefix=b/", &self.project_tree, &tree]].concat();
        done(git_with(root, &args, None, &[]).await?)
    }
}

/// Brings one file together, when both sides changed it.
async fn settle(root: &Path, path: &str, sides: Sides) -> Result<Outcome, PortError> {
    let Sides { base, project, copy } = &sides;
    let contents = (
        read(root, base.as_ref()).await?,
        read(root, project.as_ref()).await?,
        read(root, copy.as_ref()).await?,
    );
    let is_text = |own: &[u8]| !own.contains(&0) && std::str::from_utf8(own).is_ok();
    let (before, ours, theirs) = &contents;
    let both = project.is_some() && copy.is_some();
    let plain = [base, project, copy].into_iter().all(|own| is_plain(own.as_ref()));
    if !both || !plain || ![before, ours, theirs].into_iter().all(|own| is_text(own)) {
        let blob =
            |own: &Option<Entry>| own.as_ref().map_or("", |own| own.blob.as_str()).to_owned();
        let id = conflict_id(&[path, &blob(project), &blob(copy)]);
        let size = |own: &Option<Entry>, bytes: &[u8]| own.as_ref().map(|_| bytes.len() as u64);
        let (project, conversation) = (size(project, ours), size(copy, theirs));
        let conflict = FileConflict::Whole { id, project, conversation };
        let file = ConflictedFile { path: path.to_owned(), conflict };
        return Ok(Outcome::Open { file, sides });
    }

    let place = tempfile_dir().await?;
    let names = ["project", "before", "copy"].map(|own| place.join(own));
    let mut wrote = Ok(());
    for (name, text) in names.iter().zip([ours, before, theirs]) {
        wrote = wrote.and(tokio::fs::write(name, text).await);
    }
    let marker = format!("--marker-size={MARKER_LETTERS}");
    let mut args = vec!["merge-file", "-p", "--diff3", &marker];
    args.extend(NAMES.iter().flat_map(|own| ["-L", own]));
    let names: Vec<_> = names.iter().map(|own| own.to_string_lossy().into_owned()).collect();
    args.extend(names.iter().map(String::as_str));
    let output = match wrote {
        Ok(()) => git_with(root, &args, None, &[]).await,
        Err(error) => Err(PortError::Io(format!("write {path} to merge it: {error}"))),
    };
    let _ = tokio::fs::remove_dir_all(&place).await;
    let output = output?;
    // The code is how many conflicts there are, and a negative one is a failure.
    if output.status.code().is_none_or(|code| code > 127) {
        return Err(PortError::Git(String::from_utf8_lossy(&output.stderr).trim().to_owned()));
    }
    if output.status.success() {
        let blob = write(root, &output.stdout).await?;
        return Ok(Outcome::Settled(Some(Entry { mode: mode_of(&sides), blob })));
    }
    let pieces = pieces_of(path, &String::from_utf8_lossy(&output.stdout));
    let file = ConflictedFile { path: path.to_owned(), conflict: FileConflict::Lines(pieces) };
    Ok(Outcome::Open { file, sides })
}

/// The one of the copy when the conversation changed it.
fn mode_of(sides: &Sides) -> String {
    let own = |entry: &Option<Entry>| entry.as_ref().map(|own| own.mode.clone());
    let copy = own(&sides.copy).filter(|mode| Some(mode) != own(&sides.base).as_ref());
    copy.or_else(|| own(&sides.project)).unwrap_or_else(|| "100644".to_owned())
}

/// A file as somebody decided it.
async fn decided(
    root: &Path,
    file: &ConflictedFile,
    sides: Sides,
    work: &MergeWork,
) -> Result<Option<Entry>, PortError> {
    let open = || PortError::Refused { code: "session.copy_conflict", subject: file.path.clone() };
    match &file.conflict {
        FileConflict::Whole { id, .. } => match work.answer(id) {
            Some(MergeAnswer::Side(MergeSide::Project)) => Ok(sides.project),
            Some(MergeAnswer::Side(MergeSide::Conversation)) => Ok(sides.copy),
            _ => Err(open()),
        },
        FileConflict::Lines(pieces) => {
            let text = merged_text(pieces, work).ok_or_else(open)?;
            let blob = write(root, text.as_bytes()).await?;
            Ok(Some(Entry { mode: mode_of(&sides), blob }))
        }
    }
}

/// A folder of its own for the three versions of a file.
async fn tempfile_dir() -> Result<std::path::PathBuf, PortError> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let next = NEXT.fetch_add(1, Ordering::Relaxed);
    let name = format!("code-studio-merge-{}-{next}", std::process::id());
    let place = std::env::temp_dir().join(name);
    let made = tokio::fs::create_dir_all(&place).await;
    made.map_err(|e| PortError::Io(format!("make {}: {e}", place.display())))?;
    Ok(place)
}
