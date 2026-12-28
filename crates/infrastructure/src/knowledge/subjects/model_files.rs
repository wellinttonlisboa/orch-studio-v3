//! The model of this computer: which files it has, and how they come.

use std::fmt::Write as _;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use reqwest::header::RANGE;
use reqwest::{Client, StatusCode};
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;
use tracing::warn;

/// `multilingual-e5-small`, of Microsoft, with the license MIT. It knows about a hundred languages.
pub(super) const FOLDER: &str = "multilingual-e5-small";
/// One version of it, that never changes.
const PLACE: &str = "https://huggingface.co/intfloat/multilingual-e5-small/resolve/614241f622f53c4eeff9890bdc4f31cfecc418b3";
/// A server that stops in the middle.
const SILENCE: Duration = Duration::from_secs(30);

pub(super) struct ModelFile {
    pub(super) name: &'static str,
    pub(super) bytes: u64,
    /// SHA-256 of what is inside.
    pub(super) sum: &'static str,
}

pub(super) const TOKENIZER: ModelFile = ModelFile {
    name: "tokenizer.json",
    bytes: 17_082_730,
    sum: "0b44a9d7b51c3c62626640cda0e2c2f70fdacdc25bbbd68038369d14ebdf4c39",
};
pub(super) const WEIGHTS: ModelFile = ModelFile {
    name: "model.safetensors",
    bytes: 470_641_600,
    sum: "1a55775f53449dac10a2bcbc312469fac40b96d53198c407081a831f81c98477",
};
pub(super) const LAYERS: usize = 12;
pub(super) const HEADS: usize = 12;

/// Where the files are, and how to have them.
pub(super) struct ModelFiles {
    pub(super) folder: PathBuf,
    pub(super) place: String,
    pub(super) files: Vec<ModelFile>,
}

/// Why a file did not come, in a code.
type Failure = &'static str;
const UNREACHABLE: &str = "knowledge.model_unreachable";
const NOT_KEPT: &str = "knowledge.model_not_kept";
const OTHER: &str = "knowledge.model_not_the_same";

impl ModelFiles {
    pub(super) fn of(config_dir: &Path) -> Self {
        let folder = config_dir.join("models").join(FOLDER);
        Self { folder, place: PLACE.to_owned(), files: vec![TOKENIZER, WEIGHTS] }
    }

    pub(super) fn bytes(&self) -> u64 {
        self.files.iter().map(|own| own.bytes).sum()
    }

    /// A file only gets its name after its content was checked.
    pub(super) fn are_here(&self) -> bool {
        self.files.iter().all(|own| {
            self.folder.join(own.name).metadata().is_ok_and(|about| about.len() == own.bytes)
        })
    }

    /// Bytes that came already, of every file.
    pub(super) fn done(&self) -> u64 {
        let size = |name: &Path| name.metadata().map_or(0, |about| about.len());
        let of = |own: &ModelFile| {
            let whole = size(&self.folder.join(own.name));
            if whole == own.bytes { whole } else { size(&self.partial(own)) }
        };
        self.files.iter().map(of).sum()
    }

    fn partial(&self, file: &ModelFile) -> PathBuf {
        self.folder.join(format!("{}.part", file.name))
    }

    pub(super) fn remove(&self) -> io::Result<()> {
        match std::fs::remove_dir_all(&self.folder) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    /// Brings what is missing. `done` tells how much came.
    pub(super) async fn fetch(&self, done: &AtomicU64) -> Result<(), Failure> {
        let not_kept = |error: io::Error| {
            warn!(%error, "the model could not be written");
            NOT_KEPT
        };
        tokio::fs::create_dir_all(&self.folder).await.map_err(not_kept)?;
        // No key goes along, so a redirect to where the files are is fine.
        let client = Client::builder().user_agent("code-studio").read_timeout(SILENCE).build();
        let client = client.map_err(|_| UNREACHABLE)?;
        let mut before = 0;
        for file in &self.files {
            let name = self.folder.join(file.name);
            let is_here = name.metadata().is_ok_and(|about| about.len() == file.bytes);
            if !is_here {
                self.fetch_one(&client, file, before, done).await?;
                let (part, sum) = (self.partial(file), file.sum);
                let (part, same) = tokio::task::spawn_blocking(move || {
                    let same = sum_of(&part).is_ok_and(|own| own == sum);
                    (part, same)
                })
                .await
                .map_err(|_| NOT_KEPT)?;
                if !same {
                    warn!(file = file.name, "the model that came is not the expected one");
                    let _ = tokio::fs::remove_file(&part).await;
                    return Err(OTHER);
                }
                tokio::fs::rename(&part, &name).await.map_err(not_kept)?;
            }
            before += file.bytes;
            done.store(before, Ordering::Relaxed);
        }
        Ok(())
    }

    async fn fetch_one(
        &self,
        client: &Client,
        file: &ModelFile,
        before: u64,
        done: &AtomicU64,
    ) -> Result<(), Failure> {
        let not_kept = |error: io::Error| {
            warn!(%error, "the model could not be written");
            NOT_KEPT
        };
        let unreachable = |error: reqwest::Error| {
            warn!(error = %error.without_url(), "the model cannot be reached");
            UNREACHABLE
        };
        let part = self.partial(file);
        let mut here = part.metadata().map_or(0, |about| about.len());
        if here >= file.bytes {
            here = 0;
        }
        let url = format!("{}/{}", self.place, file.name);
        let request = client.get(url).header(RANGE, format!("bytes={here}-"));
        let mut answer = request.send().await.map_err(unreachable)?;
        match answer.status() {
            StatusCode::PARTIAL_CONTENT => {}
            // It sends everything again.
            StatusCode::OK => here = 0,
            status => {
                warn!(%status, "the model cannot be reached");
                return Err(UNREACHABLE);
            }
        }
        let mut options = tokio::fs::OpenOptions::new();
        let own = options.create(true).write(true).append(here > 0).truncate(here == 0);
        let mut own = own.open(&part).await.map_err(not_kept)?;
        while let Some(bytes) = answer.chunk().await.map_err(unreachable)? {
            here += bytes.len() as u64;
            if here > file.bytes {
                return Err(OTHER);
            }
            own.write_all(&bytes).await.map_err(not_kept)?;
            done.store(before + here, Ordering::Relaxed);
        }
        own.flush().await.map_err(not_kept)?;
        // It ended before its end. What came stays, for the next time.
        if here == file.bytes { Ok(()) } else { Err(UNREACHABLE) }
    }
}

fn sum_of(path: &Path) -> io::Result<String> {
    let mut hasher = Sha256::new();
    io::copy(&mut std::fs::File::open(path)?, &mut hasher)?;
    let mut text = String::new();
    for own in hasher.finalize() {
        let _ = write!(text, "{own:02x}");
    }
    Ok(text)
}
