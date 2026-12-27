//! Runs the routines at their time, while the app is open.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use bootstrap::Runtime;
use tokio::task::JoinSet;
use tracing::warn;

const LOOK_EVERY: Duration = Duration::from_secs(10);

/// Never ends. The routines that are running stop with it.
pub async fn keep(runtime: Arc<Runtime>) {
    let mut working = JoinSet::new();
    let mut busy = HashMap::new();
    let mut look = tokio::time::interval(LOOK_EVERY);
    look.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        tokio::select! {
            _ = look.tick() => {}
            Some(ended) = working.join_next_with_id() => {
                let task = ended.map_or_else(|failure| failure.id(), |(task, ())| task);
                busy.remove(&task);
                continue;
            }
        }
        if runtime.closing().is_near() {
            continue;
        }
        let due = match runtime.take_due_routines().await {
            Ok(due) => due,
            Err(error) => {
                warn!(%error, "the schedule of the routines was not read");
                continue;
            }
        };
        for id in due {
            // One that is still working misses this time.
            if busy.values().any(|own| *own == id) {
                continue;
            }
            let (runtime, routine) = (Arc::clone(&runtime), id.clone());
            let task = working.spawn(async move {
                if let Err(error) = runtime.run_due_routine(routine).await {
                    warn!(%error, "a routine did not run");
                }
            });
            busy.insert(task.id(), id);
        }
    }
}
