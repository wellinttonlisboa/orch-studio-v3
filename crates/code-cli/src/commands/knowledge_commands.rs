use application::knowledge::use_cases::{
    CreateAdrHandler, CreateAdrQuery, CreateRuleHandler, CreateRuleQuery, DeleteAdrHandler,
    DeleteAdrQuery, DeleteMemoryHandler, DeleteRuleHandler, DeleteRuleQuery, GetAdrHandler,
    GetAdrQuery, GetRuleHandler, GetRuleQuery, ListAdrsHandler, ListAdrsQuery, ListMemoriesHandler,
    ListRulesHandler, ListRulesQuery, SaveMemoryHandler, SaveMemoryQuery, SearchKnowledgeHandler,
    SearchKnowledgeQuery, UpdateAdrHandler, UpdateAdrQuery, UpdateRuleHandler, UpdateRuleQuery,
};
use application::shared::ports::PortError;
use bootstrap::Runtime;
use contracts::knowledge::{AdrDto, FoundKnowledgeDto, MemoryDto, RuleDto};
use serde::Serialize;

use super::knowledge_cli::{KnowledgeCommands, KnowledgeEntityCommands, MemoryCommands};

use crate::texts::fail;

pub async fn run(rt: &Runtime, command: KnowledgeCommands) {
    match command {
        KnowledgeCommands::Adr { command } => run_adr(rt, command).await,
        KnowledgeCommands::Rule { command } => run_rule(rt, command).await,
        KnowledgeCommands::Memory { command } => {
            run_memory(rt, command).await.unwrap_or_else(|e| fail(e));
        }
        KnowledgeCommands::Search { project_id, words } => {
            search(rt, project_id, &words).await.unwrap_or_else(|e| fail(e));
        }
    }
}

async fn run_adr(rt: &Runtime, command: KnowledgeEntityCommands) {
    match command {
        KnowledgeEntityCommands::List { project_id } => {
            let handler = ListAdrsHandler::new(rt.projects(), rt.adrs());
            match handler.handle(ListAdrsQuery { project_id }).await {
                Ok(out) => {
                    let dtos: Vec<AdrDto> = out.items.into_iter().map(AdrDto::from).collect();
                    println!("{}", serde_json::to_string_pretty(&dtos).unwrap_or_default());
                }
                Err(e) => fail(e),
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
                Err(e) => fail(e),
            }
        }
        KnowledgeEntityCommands::Show { project_id, id } => {
            let handler = GetAdrHandler::new(rt.adrs());
            match handler.handle(GetAdrQuery { project_id, adr_id: id }).await {
                Ok(out) => println!(
                    "{}",
                    serde_json::to_string_pretty(&AdrDto::from(out.item)).unwrap_or_default()
                ),
                Err(e) => fail(e),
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
                Err(e) => fail(e),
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
                Err(e) => fail(e),
            }
        }
        KnowledgeEntityCommands::Delete { project_id, id } => {
            match DeleteAdrHandler::new(rt.adrs())
                .handle(DeleteAdrQuery { project_id, adr_id: id })
                .await
            {
                Ok(()) => println!("ok"),
                Err(e) => fail(e),
            }
        }
    }
}

async fn run_rule(rt: &Runtime, command: KnowledgeEntityCommands) {
    match command {
        KnowledgeEntityCommands::List { project_id } => {
            let handler = ListRulesHandler::new(rt.projects(), rt.rules());
            match handler.handle(ListRulesQuery { project_id }).await {
                Ok(out) => {
                    let dtos: Vec<RuleDto> = out.items.into_iter().map(RuleDto::from).collect();
                    println!("{}", serde_json::to_string_pretty(&dtos).unwrap_or_default());
                }
                Err(e) => fail(e),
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
                Err(e) => fail(e),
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
                Err(e) => fail(e),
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
                Err(e) => fail(e),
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
                Err(e) => fail(e),
            }
        }
        KnowledgeEntityCommands::Delete { project_id, id } => {
            match DeleteRuleHandler::new(rt.rules())
                .handle(DeleteRuleQuery { project_id, rule_id: id })
                .await
            {
                Ok(()) => println!("ok"),
                Err(e) => fail(e),
            }
        }
    }
}

/// More than fits a terminal.
const MOST_FOUND: usize = 20;

async fn search(rt: &Runtime, project_id: String, words: &[String]) -> Result<(), PortError> {
    // Nobody else reads the documents that take long when the app is closed.
    let id = domain::ProjectId::new(&*project_id).map_err(PortError::rejected)?;
    if let Some(project) = rt.projects().find_by_id(&id).await? {
        rt.knowledge_base().take_in(&project, usize::MAX).await?;
    }
    let query = SearchKnowledgeQuery { project_id, text: words.join(" "), most: MOST_FOUND };
    let handler = SearchKnowledgeHandler::new(rt.projects(), rt.knowledge_base());
    let found = handler.handle(query).await?;
    print(&found.into_iter().map(FoundKnowledgeDto::from).collect::<Vec<_>>());
    Ok(())
}

fn print<T: Serialize>(what: &T) {
    println!("{}", serde_json::to_string_pretty(what).unwrap_or_default());
}

async fn run_memory(rt: &Runtime, command: MemoryCommands) -> Result<(), PortError> {
    let save = SaveMemoryHandler::new(rt.memories(), rt.clock());
    let list = async |project_id: String| {
        ListMemoriesHandler::new(rt.memories(), rt.memory_uses(), rt.boards(), rt.agent_sessions())
            .handle(project_id)
            .await
    };
    match command {
        MemoryCommands::List { project_id } => {
            let all = list(project_id).await?;
            print(&all.into_iter().map(MemoryDto::from).collect::<Vec<_>>());
        }
        MemoryCommands::Create { project_id, text, kind, owner } => {
            let query = SaveMemoryQuery { project_id, id: None, owner, kind, text };
            print(&MemoryDto::from(save.handle(query).await?));
        }
        MemoryCommands::Update { project_id, id, text, kind, owner } => {
            let all = list(project_id.clone()).await?;
            let own = all.into_iter().find(|own| own.memory.id().as_str() == id);
            let own = own.ok_or_else(|| PortError::missing("knowledge.not_found", ""))?.memory;
            let query = SaveMemoryQuery {
                project_id,
                id: Some(id),
                owner: owner.unwrap_or_else(|| own.owner().as_str().to_owned()),
                kind: kind.unwrap_or_else(|| own.kind().as_str().to_owned()),
                text: text.unwrap_or_else(|| own.text().to_owned()),
            };
            print(&MemoryDto::from(save.handle(query).await?));
        }
        MemoryCommands::Delete { project_id, id } => {
            DeleteMemoryHandler::new(rt.memories(), rt.memory_uses())
                .handle(project_id, id)
                .await?;
            println!("ok");
        }
    }
    Ok(())
}
