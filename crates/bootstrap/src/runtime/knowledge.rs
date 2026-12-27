//! Knowledge, skills, specs, and retrieval.

use super::Runtime;
use super::foundation::Foundation;
use super::project::ProjectPorts;
use application::knowledge::ports::{AdrRepository, MemoryRepository, ProjectRuleRepository};
use application::rag::ports::{RagIndexPort, RagRepository, StandaloneRagProjectWorkspace};
use application::sdd::ports::SpecKitStore;
use application::skills::SkillReader;
use application::skills::ports::{GlobalSkillRepository, SkillRepository};
use infrastructure::knowledge::{FileAdrRepository, FileMemoryRepository, FileRuleRepository};
use infrastructure::rag::{FileRagRepository, FsStandaloneRagProjectWorkspace, LocalRagIndex};
use infrastructure::sdd::FsSpecKitStore;
use infrastructure::skills::{FileGlobalSkillRepository, FileSkillRepository, global_skills_root};
use std::sync::Arc;

/// Knowledge, skills, specs, and retrieval.
pub(super) struct KnowledgePorts {
    pub(super) adrs: Arc<dyn AdrRepository>,
    pub(super) rules: Arc<dyn ProjectRuleRepository>,
    pub(super) memories: Arc<dyn MemoryRepository>,
    pub(super) rag: Arc<dyn RagRepository>,
    pub(super) rag_index: Arc<dyn RagIndexPort>,
    pub(super) standalone_rag_workspace: Arc<dyn StandaloneRagProjectWorkspace>,
    pub(super) skills: Arc<dyn SkillRepository>,
    pub(super) global_skills: Arc<dyn GlobalSkillRepository>,
    pub(super) spec_kit_store: Arc<dyn SpecKitStore>,
}

impl KnowledgePorts {
    pub(super) fn wire(base: &Foundation, project: &ProjectPorts) -> Self {
        let adrs: Arc<dyn AdrRepository> =
            Arc::new(FileAdrRepository::new(Arc::clone(&project.projects)));
        let rules: Arc<dyn ProjectRuleRepository> =
            Arc::new(FileRuleRepository::new(Arc::clone(&project.projects)));
        let memories: Arc<dyn MemoryRepository> =
            Arc::new(FileMemoryRepository::new(Arc::clone(&project.projects)));
        let rag: Arc<dyn RagRepository> =
            Arc::new(FileRagRepository::new(Arc::clone(&project.projects)));
        let rag_index: Arc<dyn RagIndexPort> =
            Arc::new(LocalRagIndex::new(Arc::clone(&project.projects), Arc::clone(&rag)));
        let standalone_rag_workspace: Arc<dyn StandaloneRagProjectWorkspace> =
            Arc::new(FsStandaloneRagProjectWorkspace);
        let skills: Arc<dyn SkillRepository> =
            Arc::new(FileSkillRepository::new(Arc::clone(&project.projects)));
        let global_skills: Arc<dyn GlobalSkillRepository> =
            Arc::new(FileGlobalSkillRepository::new(global_skills_root(&base.config_dir)));
        let spec_kit_store: Arc<dyn SpecKitStore> =
            Arc::new(FsSpecKitStore::new(Arc::clone(&project.projects)));
        Self {
            adrs,
            rules,
            memories,
            rag,
            rag_index,
            standalone_rag_workspace,
            skills,
            global_skills,
            spec_kit_store,
        }
    }
}

impl Runtime {
    /// ADR repository port.
    #[must_use]
    pub fn adrs(&self) -> &dyn AdrRepository {
        self.knowledge.adrs.as_ref()
    }

    /// Project rule repository port.
    #[must_use]
    pub fn rules(&self) -> &dyn ProjectRuleRepository {
        self.knowledge.rules.as_ref()
    }

    /// Project memory repository port.
    #[must_use]
    pub fn memories(&self) -> &dyn MemoryRepository {
        self.knowledge.memories.as_ref()
    }

    /// RAG configuration repository.
    #[must_use]
    pub fn rag(&self) -> &dyn RagRepository {
        self.knowledge.rag.as_ref()
    }

    /// RAG FTS index port.
    #[must_use]
    pub fn rag_index(&self) -> &dyn RagIndexPort {
        self.knowledge.rag_index.as_ref()
    }

    /// Standalone RAG project directory preparation.
    #[must_use]
    pub fn standalone_rag_workspace(&self) -> &dyn StandaloneRagProjectWorkspace {
        self.knowledge.standalone_rag_workspace.as_ref()
    }

    /// Project skills repository.
    #[must_use]
    pub fn skills(&self) -> &dyn SkillRepository {
        self.knowledge.skills.as_ref()
    }

    /// Reader of the skills an agent uses.
    #[must_use]
    pub fn skill_reader(&self) -> SkillReader<'_> {
        SkillReader { project: self.skills(), global: self.global_skills() }
    }

    /// Global skills repository (`~/.code/skills`).
    #[must_use]
    pub fn global_skills(&self) -> &dyn GlobalSkillRepository {
        self.knowledge.global_skills.as_ref()
    }

    /// Spec-kit artifact store for card workspaces.
    #[must_use]
    pub fn spec_kit_store(&self) -> &dyn SpecKitStore {
        self.knowledge.spec_kit_store.as_ref()
    }
}
