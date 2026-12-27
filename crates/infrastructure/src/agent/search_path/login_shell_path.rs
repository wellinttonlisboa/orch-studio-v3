//! Hydrates `PATH` from the user's login shell.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Mutex;
use std::time::Duration;

use tokio::process::Command;
use tracing::debug;

static SHELL_PATH_CACHE: Mutex<Option<Vec<PathBuf>>> = Mutex::new(None);

const SHELL_TIMEOUT: Duration = Duration::from_secs(2);

/// Clears cached login-shell PATH (e.g. before an explicit rescan).
pub fn invalidate_login_shell_path_cache() {
    if let Ok(mut guard) = SHELL_PATH_CACHE.lock() {
        *guard = None;
    }
}

/// Returns cached login-shell PATH segments (may be empty when resolution fails).
pub async fn login_shell_path_entries() -> Vec<PathBuf> {
    #[cfg(windows)]
    {
        return super::windows_registry_path::machine_and_user_path_entries();
    }

    #[cfg(not(windows))]
    {
        if let Ok(guard) = SHELL_PATH_CACHE.lock()
            && let Some(cached) = guard.as_ref()
        {
            return cached.clone();
        }

        let resolved = resolve_unix_login_shell_path().await;
        if let Ok(mut guard) = SHELL_PATH_CACHE.lock() {
            *guard = Some(resolved.clone());
        }
        resolved
    }
}

#[cfg(not(windows))]
async fn resolve_unix_login_shell_path() -> Vec<PathBuf> {
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_owned());
    let shell_name = Path::new(&shell).file_name().and_then(|s| s.to_str()).unwrap_or("sh");

    let output = tokio::time::timeout(SHELL_TIMEOUT, spawn_shell_path_print(&shell, shell_name))
        .await
        .ok()
        .and_then(Result::ok)
        .and_then(|o| o.status.success().then_some(o));

    let Some(output) = output else {
        debug!("login shell PATH hydration skipped or timed out");
        return Vec::new();
    };

    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_colon_path_env(stdout.trim())
}

#[cfg(not(windows))]
fn login_shell_path_command(shell_name: &str) -> (&'static str, &'static str) {
    if shell_name == "fish" { ("-lc", "string join : $PATH") } else { ("-lc", "echo \"$PATH\"") }
}

#[cfg(not(windows))]
async fn spawn_shell_path_print(
    shell: &str,
    shell_name: &str,
) -> std::io::Result<std::process::Output> {
    let (flag, script) = login_shell_path_command(shell_name);
    let mut command = Command::new(shell);
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    command.arg(flag).arg(script);
    command.kill_on_drop(true).output().await
}

#[cfg(not(windows))]
fn parse_colon_path_env(raw: &str) -> Vec<PathBuf> {
    if raw.is_empty() {
        return Vec::new();
    }
    raw.split(':').map(PathBuf::from).filter(|p| !p.as_os_str().is_empty()).collect()
}

#[cfg(test)]
mod tests {
    #[cfg(not(windows))]
    use super::{login_shell_path_command, parse_colon_path_env};

    #[test]
    #[cfg(not(windows))]
    fn fish_login_shell_uses_colon_joined_path() {
        let (flag, script) = login_shell_path_command("fish");
        assert_eq!(flag, "-lc");
        assert_eq!(script, "string join : $PATH");
    }

    #[test]
    #[cfg(not(windows))]
    fn parse_colon_path_env_splits_entries() {
        let paths = parse_colon_path_env("/opt/homebrew/bin:/usr/local/bin");
        assert_eq!(paths.len(), 2);
        assert_eq!(paths[0], std::path::PathBuf::from("/opt/homebrew/bin"));
    }
}
