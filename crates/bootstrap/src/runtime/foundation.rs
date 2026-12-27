//! [`Foundation`].

use std::path::PathBuf;
use std::sync::Arc;

use application::shared::ports::{Clock, PortError};
use infrastructure::project::persistence::ensure_config_dir;
use infrastructure::shared::database::{Database, import_previous_storage, previous_home_dir};
use infrastructure::shared::previous_name::adopt_config_dir;
use infrastructure::system::SystemClock;

/// What every context is built on.
pub(super) struct Foundation {
    pub(super) config_dir: PathBuf,
    pub(super) database: Database,
    pub(super) clock: Arc<dyn Clock>,
    /// Nothing outside `config_dir` is read or written, the system keychain included.
    pub(super) isolated: bool,
}

impl Foundation {
    /// Prepares the storage of this machine.
    pub(super) async fn prepare(config_dir: PathBuf, isolated: bool) -> Result<Self, PortError> {
        if !isolated {
            adopt_config_dir(&config_dir).await?;
        }
        ensure_config_dir(&config_dir).await?;
        let database = Database::in_dir(&config_dir);
        let other_dir = if isolated { None } else { previous_home_dir() };
        import_previous_storage(&database, &config_dir, other_dir).await?;
        Ok(Self { config_dir, database, clock: Arc::new(SystemClock), isolated })
    }
}
