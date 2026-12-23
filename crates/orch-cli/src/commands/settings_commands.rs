//! `orch settings` handlers.

use orch_application::settings::use_cases::{
    GetSettingsHandler, GetSettingsQuery, UpdateSettingsHandler, UpdateSettingsQuery,
};
use orch_bootstrap::OrchRuntime;
use orch_contracts::settings::AppSettingsDto;

/// Optional fields for `orch settings set`.
pub struct SettingsSetArgs {
    /// Theme token override.
    pub theme: Option<String>,
    /// Language token override.
    pub language: Option<String>,
    /// Developer name override.
    pub developer_name: Option<String>,
    /// Developer email override.
    pub developer_email: Option<String>,
    /// Developer handle override.
    pub developer_handle: Option<String>,
    /// Global default agent slug override.
    pub global_agent_kind: Option<String>,
    /// Emit JSON output.
    pub json: bool,
}

pub async fn run_show(rt: &OrchRuntime, json: bool) {
    let handler = GetSettingsHandler::new(rt.app_settings());
    match handler.handle(GetSettingsQuery).await {
        Ok(out) => {
            let dto = AppSettingsDto::from(out.settings);
            if json {
                println!("{}", serde_json::to_string_pretty(&dto).unwrap_or_default());
            } else {
                println!("theme={} language={}", dto.theme, dto.language);
            }
        }
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    }
}

pub async fn run_set(rt: &OrchRuntime, args: SettingsSetArgs) {
    let current = match GetSettingsHandler::new(rt.app_settings()).handle(GetSettingsQuery).await {
        Ok(out) => AppSettingsDto::from(out.settings),
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    };
    let handler = UpdateSettingsHandler::new(rt.app_settings());
    let out = match handler
        .handle(UpdateSettingsQuery {
            theme: args.theme.unwrap_or(current.theme),
            language: args.language.unwrap_or(current.language),
            developer_name: args.developer_name.or(current.developer_name),
            developer_email: args.developer_email.or(current.developer_email),
            developer_handle: args.developer_handle.or(current.developer_handle),
            global_agent_kind: args.global_agent_kind.or(current.global_agent_kind),
            stage_agent_kinds: current.stage_agent_kinds,
        })
        .await
    {
        Ok(out) => out,
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    };
    let dto = AppSettingsDto::from(out.settings);
    if args.json {
        println!("{}", serde_json::to_string_pretty(&dto).unwrap_or_default());
    } else {
        println!("settings updated");
    }
}
