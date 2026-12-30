//! `cs registry` handlers.

use application::registry::use_cases::{
    AddRegistryHandler, AddRegistryQuery, ApplyRegistrySyncHandler, ApplyRegistrySyncQuery,
    ListRegistriesHandler, MaterializeRegistryHandler, MaterializeRegistryQuery,
    OverrideRegistryItemHandler, OverrideRegistryItemQuery, PinRegistryItemHandler,
    PinRegistryItemQuery, PreviewRegistrySyncHandler, PreviewRegistrySyncQuery,
    TrustRegistryExecutablesHandler, TrustRegistryExecutablesQuery,
};
use bootstrap::Runtime;
use contracts::registry::{RegistryDto, RegistryOverviewDto, SyncPreviewDto};

use crate::texts::{fail, text};

pub async fn run_add(
    rt: &Runtime,
    url: String,
    git_ref: String,
    layer: String,
    name: String,
    project: String,
    json: bool,
) {
    let handler = AddRegistryHandler::new(rt.registry());
    match handler.handle(AddRegistryQuery { name, url, git_ref, layer, project_id: project }).await
    {
        Ok(registry) => {
            if json {
                println!(
                    "{}",
                    serde_json::to_string(&RegistryDto::from(&registry)).unwrap_or_default()
                );
            } else {
                println!("{}", text("registry.added", registry.name()));
            }
        }
        Err(error) => fail(error),
    }
}

pub async fn run_list(rt: &Runtime, json: bool) {
    let handler = ListRegistriesHandler::new(rt.registry());
    match handler.handle().await {
        Ok(registries) => {
            if json {
                let dto: Vec<_> = registries.iter().map(RegistryDto::from).collect();
                println!("{}", serde_json::to_string(&dto).unwrap_or_default());
            } else {
                for registry in registries {
                    println!("{} {}", registry.layer().lock_id(), registry.url().as_str());
                }
            }
        }
        Err(error) => fail(error),
    }
}

/// Flags of `cs registry sync`.
pub struct RegistrySyncRequest {
    /// Project id.
    pub project: String,
    /// Apply instead of preview.
    pub apply: bool,
    /// Trust pending executables.
    pub approve: bool,
    /// Keep current commits when executables are untrusted.
    pub keep_pinned: bool,
    /// Print JSON.
    pub json: bool,
}

/// Preview or apply a registry sync.
pub async fn run_sync(rt: &Runtime, request: RegistrySyncRequest) {
    let RegistrySyncRequest { project, apply, approve, keep_pinned, json } = request;
    if apply {
        let handler = ApplyRegistrySyncHandler::new(rt.registry());
        match handler
            .handle(ApplyRegistrySyncQuery {
                project_id: project,
                keep_pinned,
                approve_executables: approve,
            })
            .await
        {
            Ok(overview) => {
                if json {
                    println!(
                        "{}",
                        serde_json::to_string(&RegistryOverviewDto::from(overview))
                            .unwrap_or_default()
                    );
                } else {
                    println!("{}", text("registry.synced", ""));
                }
            }
            Err(error) => fail(error),
        }
        return;
    }
    let handler = PreviewRegistrySyncHandler::new(rt.registry());
    match handler.handle(PreviewRegistrySyncQuery { project_id: project }).await {
        Ok(preview) => {
            if json {
                println!(
                    "{}",
                    serde_json::to_string(&SyncPreviewDto::from(preview)).unwrap_or_default()
                );
            } else {
                println!("{}", text("registry.preview", &preview.changes().len().to_string()));
            }
        }
        Err(error) => fail(error),
    }
}

pub async fn run_pin(rt: &Runtime, project: String, kind: String, slug: String) {
    let handler = PinRegistryItemHandler::new(rt.registry());
    match handler.handle(PinRegistryItemQuery { project_id: project, kind, slug }).await {
        Ok(pin) => println!("{}", text("registry.pinned", pin.slug().as_str())),
        Err(error) => fail(error),
    }
}

pub async fn run_override(
    rt: &Runtime,
    project: String,
    kind: String,
    slug: String,
    body: Option<String>,
) {
    let handler = OverrideRegistryItemHandler::new(rt.registry());
    match handler
        .handle(OverrideRegistryItemQuery {
            project_id: project,
            kind,
            slug,
            description: None,
            body,
        })
        .await
    {
        Ok(item) => println!("{}", text("registry.overridden", item.slug().as_str())),
        Err(error) => fail(error),
    }
}

pub async fn run_trust(rt: &Runtime, project: String, hash: String) {
    let handler = TrustRegistryExecutablesHandler::new(rt.registry());
    match handler
        .handle(TrustRegistryExecutablesQuery { project_id: project, hashes: vec![hash.clone()] })
        .await
    {
        Ok(()) => println!("{}", text("registry.trusted", &hash)),
        Err(error) => fail(error),
    }
}

pub async fn run_materialize(rt: &Runtime, project: String) {
    let handler = MaterializeRegistryHandler::new(rt.registry());
    match handler.handle(MaterializeRegistryQuery { project_id: project }).await {
        Ok(()) => println!("{}", text("registry.materialized", "")),
        Err(error) => fail(error),
    }
}
