//! Knowledge, skills, and specs.

use super::Runtime;
use super::agents::AgentPorts;
use super::foundation::Foundation;
use super::project::ProjectPorts;
use super::test_doubles::TestDoubles;
use application::knowledge::ports::{
    AdrRepository, DocumentSourceRepository, KnowledgeIndex, KnowledgeServer, LocalModel,
    MemoryChoicesRepository, MemoryProposals, MemoryRepository, MemoryUses, ProjectDocuments,
    ProjectRuleRepository, SubjectModel, UnansweredSearches, WordFinder,
};
use application::knowledge::services::{
    AgentSearch, KnowledgeBase, Learning, Recall, SubjectReading, SubjectTroubles, WaitingDocuments,
};
use application::sdd::ports::SpecKitStore;
use application::shared::ports::PortError;
use application::skills::SkillReader;
use application::skills::ports::{GlobalSkillRepository, SkillRepository};
use infrastructure::knowledge::{
    CliWordFinder, CsKnowledgeServer, FileAdrRepository, FileDocumentSourceRepository,
    FileMemoryChoicesRepository, FileMemoryRepository, FileRuleRepository, FsProjectDocuments,
    LocalSubjectModel, ServiceSubjectModel, SqliteKnowledgeIndex, SqliteMemoryProposals,
    SqliteMemoryUses, SqliteUnansweredSearches, SubjectModels,
};
use infrastructure::project::ProjectFiles;
use infrastructure::sdd::FsSpecKitStore;
use infrastructure::skills::{FileGlobalSkillRepository, FileSkillRepository, PersonSkills};
use std::sync::Arc;

/// Knowledge, skills, and specs.
pub(super) struct KnowledgePorts {
    pub(super) adrs: Arc<dyn AdrRepository>,
    pub(super) rules: Arc<dyn ProjectRuleRepository>,
    pub(super) memories: Arc<dyn MemoryRepository>,
    pub(super) memory_uses: Arc<dyn MemoryUses>,
    pub(super) memory_proposals: Arc<dyn MemoryProposals>,
    pub(super) memory_choices: Arc<dyn MemoryChoicesRepository>,
    pub(super) document_sources: Arc<dyn DocumentSourceRepository>,
    pub(super) documents: Arc<dyn ProjectDocuments>,
    pub(super) index: Arc<dyn KnowledgeIndex>,
    pub(super) local_model: Arc<dyn LocalModel>,
    pub(super) subject_model: Arc<dyn SubjectModel>,
    pub(super) unanswered: Arc<dyn UnansweredSearches>,
    pub(super) waiting: WaitingDocuments,
    pub(super) server: Arc<dyn KnowledgeServer>,
    pub(super) words: Arc<dyn WordFinder>,
    pub(super) subject_troubles: SubjectTroubles,
    pub(super) skills: Arc<dyn SkillRepository>,
    pub(super) global_skills: Arc<dyn GlobalSkillRepository>,
    pub(super) spec_kit_store: Arc<dyn SpecKitStore>,
}

impl KnowledgePorts {
    pub(super) fn wire(
        base: &Foundation,
        agents: &AgentPorts,
        project: &ProjectPorts,
        doubles: &TestDoubles,
    ) -> Result<Self, PortError> {
        let local_model = LocalSubjectModel::new(&base.config_dir);
        let subject_model: Arc<dyn SubjectModel> = match &doubles.subject_model {
            Some(double) => Arc::clone(double),
            None => Arc::new(SubjectModels {
                local: local_model.clone(),
                services: ServiceSubjectModel::new()?,
            }),
        };
        let commands = agents.commands(base, doubles);
        let adrs: Arc<dyn AdrRepository> =
            Arc::new(FileAdrRepository::new(Arc::clone(&project.projects)));
        let rules: Arc<dyn ProjectRuleRepository> =
            Arc::new(FileRuleRepository::new(Arc::clone(&project.projects)));
        let memories: Arc<dyn MemoryRepository> =
            Arc::new(FileMemoryRepository::new(Arc::clone(&project.projects), &base.config_dir));
        let document_sources: Arc<dyn DocumentSourceRepository> = Arc::new(
            FileDocumentSourceRepository::new(ProjectFiles::new(Arc::clone(&project.projects))),
        );
        let others =
            if base.isolated { PersonSkills::default() } else { PersonSkills::of_this_computer() };
        let skills: Arc<dyn SkillRepository> = Arc::new(FileSkillRepository::new(
            Arc::clone(&project.projects),
            others.claude_code.clone(),
        ));
        let global_skills: Arc<dyn GlobalSkillRepository> =
            Arc::new(FileGlobalSkillRepository::new(&base.config_dir, others));
        let spec_kit_store: Arc<dyn SpecKitStore> =
            Arc::new(FsSpecKitStore::new(Arc::clone(&project.projects)));
        Ok(Self {
            adrs,
            rules,
            memories,
            memory_uses: Arc::new(SqliteMemoryUses::new(base.database.clone())),
            memory_proposals: Arc::new(SqliteMemoryProposals::new(base.database.clone())),
            memory_choices: Arc::new(FileMemoryChoicesRepository::new(&base.config_dir)),
            document_sources,
            documents: Arc::new(FsProjectDocuments),
            index: Arc::new(SqliteKnowledgeIndex::new(&base.config_dir)),
            skills,
            global_skills,
            spec_kit_store,
            local_model: Arc::new(local_model),
            subject_model,
            unanswered: Arc::new(SqliteUnansweredSearches::new(base.database.clone())),
            waiting: WaitingDocuments::default(),
            server: doubles
                .knowledge_server
                .clone()
                .unwrap_or_else(|| Arc::new(CsKnowledgeServer::of_this_program())),
            words: Arc::new(CliWordFinder::new(commands, &base.config_dir)),
            subject_troubles: SubjectTroubles::default(),
        })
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

    /// Where each memory was of use.
    #[must_use]
    pub fn memory_uses(&self) -> &dyn MemoryUses {
        self.knowledge.memory_uses.as_ref()
    }

    /// What the person chose about the memory.
    #[must_use]
    pub fn memory_choices(&self) -> &dyn MemoryChoicesRepository {
        self.knowledge.memory_choices.as_ref()
    }

    /// Documents that were chosen for the memory.
    #[must_use]
    pub fn document_sources(&self) -> &dyn DocumentSourceRepository {
        self.knowledge.document_sources.as_ref()
    }

    /// Documents of the projects.
    #[must_use]
    pub fn project_documents(&self) -> &dyn ProjectDocuments {
        self.knowledge.documents.as_ref()
    }

    /// Everything that is known about a project, in one search.
    #[must_use]
    pub fn knowledge_base(&self) -> KnowledgeBase<'_> {
        KnowledgeBase {
            memories: self.memories(),
            decisions: self.adrs(),
            sources: self.document_sources(),
            documents: self.project_documents(),
            boards: self.boards(),
            index: self.knowledge.index.as_ref(),
            subjects: self.subjects(),
            waiting: self.waiting_documents(),
        }
    }

    /// What agents looked for and nobody wrote.
    #[must_use]
    pub fn unanswered_searches(&self) -> &dyn UnansweredSearches {
        self.knowledge.unanswered.as_ref()
    }

    /// Projects with documents that take long to read.
    #[must_use]
    pub const fn waiting_documents(&self) -> &WaitingDocuments {
        &self.knowledge.waiting
    }

    /// Lets agents search what is known while they work.
    #[must_use]
    pub fn agent_search(&self) -> AgentSearch<'_> {
        AgentSearch { choices: self.memory_choices(), server: self.knowledge.server.as_ref() }
    }

    /// Reads the subjects of what is known.
    #[must_use]
    pub fn subjects(&self) -> SubjectReading<'_> {
        SubjectReading {
            choices: self.memory_choices(),
            model: self.knowledge.subject_model.as_ref(),
            words: self.knowledge.words.as_ref(),
            local: self.knowledge.local_model.as_ref(),
            index: self.knowledge.index.as_ref(),
            metadata: self.secret_metadata(),
            store: self.secret_store(),
            troubles: &self.knowledge.subject_troubles,
        }
    }

    /// What agents learned and waits for a person.
    #[must_use]
    pub fn memory_proposals(&self) -> &dyn MemoryProposals {
        self.knowledge.memory_proposals.as_ref()
    }

    /// Takes what agents learned to the memory.
    #[must_use]
    pub fn learning(&self) -> Learning<'_> {
        Learning {
            memories: self.memories(),
            proposals: self.memory_proposals(),
            choices: self.memory_choices(),
            clock: self.clock(),
        }
    }

    /// Reminds agents of what is known about a project.
    #[must_use]
    pub fn recall(&self) -> Recall<'_> {
        Recall {
            base: self.knowledge_base(),
            choices: self.memory_choices(),
            uses: self.memory_uses(),
            clock: self.clock(),
        }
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
