use orch_application::knowledge::use_cases::{
    CreateAdrHandler, CreateAdrQuery, CreateMemoryHandler, CreateMemoryQuery, CreateRuleHandler,
    CreateRuleQuery, DeleteAdrHandler, DeleteAdrQuery, DeleteMemoryHandler, DeleteMemoryQuery,
    DeleteRuleHandler, DeleteRuleQuery, GetAdrHandler, GetAdrQuery, GetMemoryHandler,
    GetMemoryQuery, GetRuleHandler, GetRuleQuery, ListAdrsHandler, ListAdrsQuery,
    ListMemoriesHandler, ListMemoriesQuery, ListRulesHandler, ListRulesQuery, UpdateAdrHandler,
    UpdateAdrQuery, UpdateMemoryHandler, UpdateMemoryQuery, UpdateRuleHandler, UpdateRuleQuery,
};
use orch_bootstrap::OrchRuntime;
use orch_contracts::knowledge::{AdrDto, MemoryDto, RuleDto};

use super::knowledge_cli::{KnowledgeCommands, KnowledgeEntityCommands};

fn parse_tags(raw: Option<String>) -> Vec<String> {
    raw.map(|s| s.split(',').map(str::trim).filter(|t| !t.is_empty()).map(str::to_owned).collect())
        .unwrap_or_default()
}

pub async fn run(rt: &OrchRuntime, command: KnowledgeCommands) {
    match command {
        KnowledgeCommands::Adr { command } => run_adr(rt, command).await,
        KnowledgeCommands::Rule { command } => run_rule(rt, command).await,
        KnowledgeCommands::Memory { command } => run_memory(rt, command).await,
    }
}

async fn run_adr(rt: &OrchRuntime, command: KnowledgeEntityCommands) {
    match command {
        KnowledgeEntityCommands::List { project_id, .. } => {
            let handler = ListAdrsHandler::new(rt.projects(), rt.adrs());
            match handler.handle(ListAdrsQuery { project_id }).await {
                Ok(out) => {
                    let dtos: Vec<AdrDto> = out.items.into_iter().map(AdrDto::from).collect();
                    println!("{}", serde_json::to_string_pretty(&dtos).unwrap_or_default());
                }
                Err(e) => eprintln!("{e}"),
            }
        }
        KnowledgeEntityCommands::Create {
            project_id,
            title,
            context,
            decision,
            consequences,
            ..
        } => {
            let handler = CreateAdrHandler::new(rt.projects(), rt.adrs(), rt.clock());
            match handler
                .handle(CreateAdrQuery {
                    project_id,
                    title: title.unwrap_or_else(|| "ADR".into()),
                    context: context.unwrap_or_default(),
                    decision: decision.unwrap_or_default(),
                    consequences: consequences.unwrap_or_default(),
                })
                .await
            {
                Ok(out) => println!(
                    "{}",
                    serde_json::to_string_pretty(&AdrDto::from(out.item)).unwrap_or_default()
                ),
                Err(e) => eprintln!("{e}"),
            }
        }
        KnowledgeEntityCommands::Show { project_id, id } => {
            let handler = GetAdrHandler::new(rt.adrs());
            match handler.handle(GetAdrQuery { project_id, adr_id: id }).await {
                Ok(out) => println!(
                    "{}",
                    serde_json::to_string_pretty(&AdrDto::from(out.item)).unwrap_or_default()
                ),
                Err(e) => eprintln!("{e}"),
            }
        }
        KnowledgeEntityCommands::Update {
            project_id,
            id,
            title,
            context,
            decision,
            consequences,
            status,
            ..
        } => {
            let existing = match GetAdrHandler::new(rt.adrs())
                .handle(GetAdrQuery { project_id: project_id.clone(), adr_id: id.clone() })
                .await
            {
                Ok(o) => o.item,
                Err(e) => {
                    eprintln!("{e}");
                    return;
                }
            };
            let handler = UpdateAdrHandler::new(rt.adrs(), rt.clock());
            match handler
                .handle(UpdateAdrQuery {
                    project_id,
                    adr_id: id,
                    title: title.unwrap_or_else(|| existing.title().to_owned()),
                    context: context.unwrap_or_else(|| existing.context().to_owned()),
                    decision: decision.unwrap_or_else(|| existing.decision().to_owned()),
                    consequences: consequences
                        .unwrap_or_else(|| existing.consequences().to_owned()),
                    status,
                })
                .await
            {
                Ok(()) => println!("ok"),
                Err(e) => eprintln!("{e}"),
            }
        }
        KnowledgeEntityCommands::Delete { project_id, id } => {
            match DeleteAdrHandler::new(rt.adrs())
                .handle(DeleteAdrQuery { project_id, adr_id: id })
                .await
            {
                Ok(()) => println!("ok"),
                Err(e) => eprintln!("{e}"),
            }
        }
    }
}

async fn run_rule(rt: &OrchRuntime, command: KnowledgeEntityCommands) {
    match command {
        KnowledgeEntityCommands::List { project_id, .. } => {
            let handler = ListRulesHandler::new(rt.projects(), rt.rules());
            match handler.handle(ListRulesQuery { project_id }).await {
                Ok(out) => {
                    let dtos: Vec<RuleDto> = out.items.into_iter().map(RuleDto::from).collect();
                    println!("{}", serde_json::to_string_pretty(&dtos).unwrap_or_default());
                }
                Err(e) => eprintln!("{e}"),
            }
        }
        KnowledgeEntityCommands::Create {
            project_id,
            name,
            description,
            severity,
            scope,
            pattern,
            ..
        } => {
            let handler = CreateRuleHandler::new(rt.projects(), rt.rules(), rt.clock());
            match handler
                .handle(CreateRuleQuery {
                    project_id,
                    name: name.unwrap_or_else(|| "rule".into()),
                    description: description.unwrap_or_default(),
                    severity: severity.unwrap_or_else(|| "info".into()),
                    scope: scope.unwrap_or_else(|| "project".into()),
                    pattern: pattern.unwrap_or_default(),
                })
                .await
            {
                Ok(out) => println!(
                    "{}",
                    serde_json::to_string_pretty(&RuleDto::from(out.item)).unwrap_or_default()
                ),
                Err(e) => eprintln!("{e}"),
            }
        }
        KnowledgeEntityCommands::Show { project_id, id } => {
            match GetRuleHandler::new(rt.rules())
                .handle(GetRuleQuery { project_id, rule_id: id })
                .await
            {
                Ok(out) => println!(
                    "{}",
                    serde_json::to_string_pretty(&RuleDto::from(out.item)).unwrap_or_default()
                ),
                Err(e) => eprintln!("{e}"),
            }
        }
        KnowledgeEntityCommands::Update {
            project_id,
            id,
            name,
            description,
            severity,
            scope,
            pattern,
            ..
        } => {
            let existing = match GetRuleHandler::new(rt.rules())
                .handle(GetRuleQuery { project_id: project_id.clone(), rule_id: id.clone() })
                .await
            {
                Ok(o) => o.item,
                Err(e) => {
                    eprintln!("{e}");
                    return;
                }
            };
            match UpdateRuleHandler::new(rt.rules(), rt.clock())
                .handle(UpdateRuleQuery {
                    project_id,
                    rule_id: id,
                    name: name.unwrap_or_else(|| existing.name().to_owned()),
                    description: description.unwrap_or_else(|| existing.description().to_owned()),
                    severity: severity.unwrap_or_else(|| existing.severity().as_str().to_owned()),
                    scope: scope.unwrap_or_else(|| existing.scope().as_str().to_owned()),
                    pattern: pattern.unwrap_or_else(|| existing.pattern().to_owned()),
                })
                .await
            {
                Ok(()) => println!("ok"),
                Err(e) => eprintln!("{e}"),
            }
        }
        KnowledgeEntityCommands::Delete { project_id, id } => {
            match DeleteRuleHandler::new(rt.rules())
                .handle(DeleteRuleQuery { project_id, rule_id: id })
                .await
            {
                Ok(()) => println!("ok"),
                Err(e) => eprintln!("{e}"),
            }
        }
    }
}

async fn run_memory(rt: &OrchRuntime, command: KnowledgeEntityCommands) {
    match command {
        KnowledgeEntityCommands::List { project_id, tag } => {
            let handler = ListMemoriesHandler::new(rt.projects(), rt.memories());
            match handler.handle(ListMemoriesQuery { project_id, tag }).await {
                Ok(out) => {
                    let dtos: Vec<MemoryDto> = out.items.into_iter().map(MemoryDto::from).collect();
                    println!("{}", serde_json::to_string_pretty(&dtos).unwrap_or_default());
                }
                Err(e) => eprintln!("{e}"),
            }
        }
        KnowledgeEntityCommands::Create {
            project_id, title, content, source, kind, tags, ..
        } => {
            let handler = CreateMemoryHandler::new(rt.projects(), rt.memories(), rt.clock());
            match handler
                .handle(CreateMemoryQuery {
                    project_id,
                    title: title.unwrap_or_else(|| "memory".into()),
                    content: content.unwrap_or_default(),
                    tags: parse_tags(tags),
                    source: source.unwrap_or_else(|| "manual".into()),
                    kind: kind.unwrap_or_else(|| "note".into()),
                })
                .await
            {
                Ok(out) => println!(
                    "{}",
                    serde_json::to_string_pretty(&MemoryDto::from(out.item)).unwrap_or_default()
                ),
                Err(e) => eprintln!("{e}"),
            }
        }
        KnowledgeEntityCommands::Show { project_id, id } => {
            match GetMemoryHandler::new(rt.memories())
                .handle(GetMemoryQuery { project_id, memory_id: id })
                .await
            {
                Ok(out) => println!(
                    "{}",
                    serde_json::to_string_pretty(&MemoryDto::from(out.item)).unwrap_or_default()
                ),
                Err(e) => eprintln!("{e}"),
            }
        }
        KnowledgeEntityCommands::Update {
            project_id,
            id,
            title,
            content,
            source,
            kind,
            tags,
            ..
        } => {
            let existing = match GetMemoryHandler::new(rt.memories())
                .handle(GetMemoryQuery { project_id: project_id.clone(), memory_id: id.clone() })
                .await
            {
                Ok(o) => o.item,
                Err(e) => {
                    eprintln!("{e}");
                    return;
                }
            };
            match UpdateMemoryHandler::new(rt.memories(), rt.clock())
                .handle(UpdateMemoryQuery {
                    project_id,
                    memory_id: id,
                    title: title.unwrap_or_else(|| existing.title().to_owned()),
                    content: content.unwrap_or_else(|| existing.content().to_owned()),
                    tags: tags
                        .map(|raw| parse_tags(Some(raw)))
                        .unwrap_or_else(|| existing.tags().to_vec()),
                    source: source.unwrap_or_else(|| existing.source().to_owned()),
                    kind: kind.unwrap_or_else(|| existing.kind().to_owned()),
                })
                .await
            {
                Ok(()) => println!("ok"),
                Err(e) => eprintln!("{e}"),
            }
        }
        KnowledgeEntityCommands::Delete { project_id, id } => {
            match DeleteMemoryHandler::new(rt.memories())
                .handle(DeleteMemoryQuery { project_id, memory_id: id })
                .await
            {
                Ok(()) => println!("ok"),
                Err(e) => eprintln!("{e}"),
            }
        }
    }
}
