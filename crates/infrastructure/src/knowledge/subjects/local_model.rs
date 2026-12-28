//! [`LocalSubjectModel`].

use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use application::knowledge::ports::{LocalModel, LocalModelState, ReadFor};
use application::shared::ports::PortError;
use tokenizers::Tokenizer;
use tokio::task::AbortHandle;

use super::model_files::{HEADS, LAYERS, ModelFiles, TOKENIZER, WEIGHTS};
use super::text_encoder::TextEncoder;

/// It takes about 200 MB, so it does not stay for nothing.
const IDLE: Duration = Duration::from_mins(2);
/// Agents and the person work on the same computer.
const MOST_THREADS: usize = 4;

struct Loaded {
    words: Tokenizer,
    encoder: TextEncoder,
}

#[derive(Default)]
struct Fetching {
    task: Option<AbortHandle>,
    failure: Option<&'static str>,
}

struct Inner {
    files: ModelFiles,
    done: AtomicU64,
    fetching: Mutex<Fetching>,
    loaded: Mutex<Option<(Arc<Loaded>, Instant)>>,
}

/// Reads subjects on this computer, with a model that comes once.
#[derive(Clone)]
pub struct LocalSubjectModel(Arc<Inner>);

fn failed(error: &dyn std::fmt::Display) -> PortError {
    tracing::warn!(%error, "the model of this computer did not work");
    PortError::Refused { code: "knowledge.model_broken", subject: String::new() }
}

impl LocalSubjectModel {
    /// Keeps the model in the configuration folder.
    #[must_use]
    pub fn new(config_dir: &Path) -> Self {
        Self::with(ModelFiles::of(config_dir))
    }

    fn with(files: ModelFiles) -> Self {
        Self(Arc::new(Inner {
            files,
            done: AtomicU64::new(0),
            fetching: Mutex::default(),
            loaded: Mutex::default(),
        }))
    }

    fn load(&self) -> Result<Arc<Loaded>, PortError> {
        let mut own = self.0.loaded.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((loaded, used)) = own.as_mut() {
            *used = Instant::now();
            return Ok(Arc::clone(loaded));
        }
        let folder = &self.0.files.folder;
        let words = Tokenizer::from_file(folder.join(TOKENIZER.name)).map_err(|e| failed(&e))?;
        let encoder = TextEncoder::read(&folder.join(WEIGHTS.name), LAYERS, HEADS);
        let loaded = Arc::new(Loaded { words, encoder: encoder.map_err(|e| failed(&e))? });
        *own = Some((Arc::clone(&loaded), Instant::now()));
        drop(own);
        Ok(loaded)
    }

    /// Lets the memory go after a while without work.
    fn rest_later(&self) {
        let own = Arc::downgrade(&self.0);
        tokio::spawn(async move {
            tokio::time::sleep(IDLE).await;
            if let Some(own) = own.upgrade() {
                let mut loaded = own.loaded.lock().unwrap_or_else(PoisonError::into_inner);
                if loaded.as_ref().is_some_and(|(_, used)| used.elapsed() >= IDLE) {
                    *loaded = None;
                }
            }
        });
    }

    pub(super) async fn read(
        &self,
        texts: Vec<String>,
        read_for: ReadFor,
    ) -> Result<Vec<Vec<f32>>, PortError> {
        let own = self.clone();
        let work = move || {
            let loaded = own.load()?;
            read_all(&loaded, &texts, read_for)
        };
        let read = tokio::task::spawn_blocking(work).await.map_err(|e| failed(&e))?;
        self.rest_later();
        read
    }
}

/// A few at a time. This model was taught with these words before each text.
fn read_all(
    loaded: &Loaded,
    texts: &[String],
    read_for: ReadFor,
) -> Result<Vec<Vec<f32>>, PortError> {
    let before = match read_for {
        ReadFor::Keeping => "passage: ",
        ReadFor::Searching => "query: ",
    };
    let one = |text: &String| -> io::Result<Vec<f32>> {
        let words = loaded.words.encode(format!("{before}{text}"), true);
        let words = words.map_err(io::Error::other)?;
        loaded.encoder.subject_of(words.get_ids())
    };
    let cores = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    let threads = (cores / 2).clamp(1, MOST_THREADS).min(texts.len());
    let next = AtomicUsize::new(0);
    let all = Mutex::new(vec![Vec::new(); texts.len()]);
    let work = || -> io::Result<()> {
        while let Some((place, text)) =
            Some(next.fetch_add(1, Ordering::Relaxed)).and_then(|own| Some((own, texts.get(own)?)))
        {
            let read = one(text)?;
            all.lock().unwrap_or_else(PoisonError::into_inner)[place] = read;
        }
        Ok(())
    };
    std::thread::scope(|scope| {
        // All of them begin before the first one is waited for.
        #[allow(clippy::needless_collect)]
        let working: Vec<_> = (0..threads).map(|_| scope.spawn(work)).collect();
        working.into_iter().try_for_each(|own| {
            own.join().unwrap_or_else(|_| Err(io::Error::other("the model stopped")))
        })
    })
    .map_err(|e| failed(&e))?;
    Ok(all.into_inner().unwrap_or_else(PoisonError::into_inner))
}

impl LocalModel for LocalSubjectModel {
    fn state(&self) -> LocalModelState {
        let own = self.0.fetching.lock().unwrap_or_else(PoisonError::into_inner);
        if own.task.as_ref().is_some_and(|task| !task.is_finished()) {
            return LocalModelState::Coming { done: self.0.done.load(Ordering::Relaxed) };
        }
        if self.0.files.are_here() {
            return LocalModelState::Ready;
        }
        own.failure.map_or(LocalModelState::Missing, LocalModelState::Failed)
    }

    fn bytes(&self) -> u64 {
        self.0.files.bytes()
    }

    fn fetch(&self) {
        if matches!(self.state(), LocalModelState::Coming { .. } | LocalModelState::Ready) {
            return;
        }
        self.0.done.store(self.0.files.done(), Ordering::Relaxed);
        let own = Arc::clone(&self.0);
        let mut fetching = self.0.fetching.lock().unwrap_or_else(PoisonError::into_inner);
        fetching.failure = None;
        let task = tokio::spawn(async move {
            let failure = own.files.fetch(&own.done).await.err();
            own.fetching.lock().unwrap_or_else(PoisonError::into_inner).failure = failure;
        });
        fetching.task = Some(task.abort_handle());
    }

    fn remove(&self) -> Result<(), PortError> {
        let mut fetching = self.0.fetching.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(task) = fetching.task.take() {
            task.abort();
        }
        fetching.failure = None;
        drop(fetching);
        *self.0.loaded.lock().unwrap_or_else(PoisonError::into_inner) = None;
        self.0.files.remove().map_err(|e| PortError::Io(format!("remove the model: {e}")))
    }
}

#[cfg(test)]
mod tests {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    use super::super::model_files::ModelFile;
    use super::*;

    /// SHA-256 of `hello world`.
    const SUM: &str = "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9";

    /// A server that gives `hello world`, and cuts the first answer in the middle.
    async fn server(content: &'static str) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let place = format!("http://{}", listener.local_addr().expect("address"));
        tokio::spawn(async move {
            let mut first = true;
            while let Ok((mut stream, _)) = listener.accept().await {
                let mut asked = vec![0; 2048];
                let count = stream.read(&mut asked).await.unwrap_or_default();
                let asked = String::from_utf8_lossy(&asked[..count]).to_lowercase();
                let from =
                    asked.split("range: bytes=").nth(1).and_then(|own| own.split('-').next());
                let from: usize = from.and_then(|own| own.parse().ok()).unwrap_or_default();
                let rest = &content[from..];
                let sent = if first { &rest[..4] } else { rest };
                first = false;
                let head = format!(
                    "HTTP/1.1 206 Partial Content\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                    rest.len()
                );
                let _ = stream.write_all(format!("{head}{sent}").as_bytes()).await;
            }
        });
        place
    }

    async fn ended(model: &LocalSubjectModel) -> LocalModelState {
        loop {
            match model.state() {
                LocalModelState::Coming { .. } => {
                    tokio::time::sleep(Duration::from_millis(5)).await;
                }
                state => return state,
            }
        }
    }

    fn model(folder: &Path, place: String, sum: &'static str) -> LocalSubjectModel {
        let files = vec![ModelFile { name: "a", bytes: 11, sum }];
        LocalSubjectModel::with(ModelFiles { folder: folder.join("model"), place, files })
    }

    #[tokio::test]
    async fn it_goes_on_from_where_it_stopped() {
        let dir = tempfile::tempdir().expect("dir");
        let own = model(dir.path(), server("hello world").await, SUM);
        assert_eq!(own.state(), LocalModelState::Missing);
        own.fetch();
        assert_eq!(ended(&own).await, LocalModelState::Failed("knowledge.model_unreachable"));
        assert_eq!(own.0.files.done(), 4);
        own.fetch();
        assert_eq!(ended(&own).await, LocalModelState::Ready);
        assert_eq!(std::fs::read(dir.path().join("model/a")).expect("file"), b"hello world");
        own.remove().expect("remove");
        assert_eq!(own.state(), LocalModelState::Missing);
    }

    #[tokio::test]
    async fn another_content_is_never_used() {
        let dir = tempfile::tempdir().expect("dir");
        let own = model(dir.path(), server("hello there").await, SUM);
        own.fetch();
        ended(&own).await;
        own.fetch();
        assert_eq!(ended(&own).await, LocalModelState::Failed("knowledge.model_not_the_same"));
        assert_eq!(own.0.files.done(), 0);
    }
}
