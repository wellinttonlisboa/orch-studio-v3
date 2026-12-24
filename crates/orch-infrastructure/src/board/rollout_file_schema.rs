//! Persistence schema for [`CardRolloutRecord`].

use orch_domain::{
    CardId, CardRolloutRecord, DeploymentStatus, RolloutDeployment, RolloutDeploymentPatch,
    RolloutEnvironment, RolloutPercentage, RolloutPipelineUrl, RolloutValidationItem,
    ValidationCheckKind, ValidationCheckStatus,
};

const SCHEMA_VERSION: u32 = 1;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct StoredRolloutRecord {
    schema_version: u32,
    card_id: String,
    homolog: Option<StoredDeployment>,
    production: Option<StoredDeployment>,
    validations: Vec<StoredValidationItem>,
    release_notes_generated: bool,
    postmortem_generated: bool,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct StoredDeployment {
    environment: String,
    version: String,
    feature_flag: String,
    rollout_percentage: u8,
    pipeline_url: Option<String>,
    status: String,
    deployed_at: Option<String>,
    notes: String,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct StoredValidationItem {
    id: String,
    kind: String,
    code: String,
    label: String,
    status: String,
    evidence_note: String,
}

impl StoredRolloutRecord {
    pub fn from_domain(record: &CardRolloutRecord) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            card_id: record.card_id().as_str().to_owned(),
            homolog: record.homolog().map(StoredDeployment::from_domain),
            production: record.production().map(StoredDeployment::from_domain),
            validations: record
                .validations()
                .iter()
                .map(StoredValidationItem::from_domain)
                .collect(),
            release_notes_generated: record.release_notes_generated(),
            postmortem_generated: record.postmortem_generated(),
        }
    }

    pub fn into_domain(self, fallback_card_id: &CardId) -> Result<CardRolloutRecord, String> {
        if self.schema_version != SCHEMA_VERSION {
            return Err(format!("unsupported rollout schema {}", self.schema_version));
        }
        let card_id = CardId::new(self.card_id).unwrap_or_else(|_| fallback_card_id.clone());
        let validations: Vec<RolloutValidationItem> =
            self.validations.into_iter().map(StoredValidationItem::into_domain).collect();
        let mut record = CardRolloutRecord::empty(card_id, validations);
        if let Some(dep) = self.homolog {
            record.record_deployment(dep.into_domain()?);
        }
        if let Some(dep) = self.production {
            record.record_deployment(dep.into_domain()?);
        }
        if self.release_notes_generated {
            record.mark_release_generated(self.postmortem_generated);
        }
        Ok(record)
    }
}

impl StoredDeployment {
    fn from_domain(dep: &RolloutDeployment) -> Self {
        Self {
            environment: dep.environment().as_str().to_owned(),
            version: dep.version().to_owned(),
            feature_flag: dep.feature_flag().to_owned(),
            rollout_percentage: dep.rollout_percentage().value(),
            pipeline_url: dep.pipeline_url().map(|u| u.as_str().to_owned()),
            status: dep.status().as_str().to_owned(),
            deployed_at: dep.deployed_at().map(str::to_owned),
            notes: dep.notes().to_owned(),
        }
    }

    fn into_domain(self) -> Result<RolloutDeployment, String> {
        let environment = RolloutEnvironment::from_str_token(&self.environment)
            .ok_or_else(|| format!("invalid environment {}", self.environment))?;
        let mut dep = RolloutDeployment::new(environment, self.version);
        let percentage =
            RolloutPercentage::new(self.rollout_percentage).map_err(|e| e.to_string())?;
        let pipeline = match self.pipeline_url {
            Some(url) if !url.trim().is_empty() => {
                Some(RolloutPipelineUrl::new(url).map_err(|e| e.to_string())?)
            }
            _ => None,
        };
        let status = DeploymentStatus::from_str_token(&self.status)
            .ok_or_else(|| format!("invalid deployment status {}", self.status))?;
        let patch = RolloutDeploymentPatch::new(
            dep.version().to_owned(),
            self.feature_flag,
            percentage,
            pipeline,
            status,
            self.deployed_at,
            self.notes,
        );
        dep.apply_patch(patch);
        Ok(dep)
    }
}

impl StoredValidationItem {
    fn from_domain(item: &RolloutValidationItem) -> Self {
        Self {
            id: item.id().to_owned(),
            kind: item.kind().as_str().to_owned(),
            code: item.code().to_owned(),
            label: item.label().to_owned(),
            status: item.status().as_str().to_owned(),
            evidence_note: item.evidence_note().to_owned(),
        }
    }

    fn into_domain(self) -> RolloutValidationItem {
        let kind = ValidationCheckKind::from_str_token(&self.kind)
            .unwrap_or(ValidationCheckKind::Criterion);
        let mut item = RolloutValidationItem::new(self.id, kind, self.code, self.label);
        let status = ValidationCheckStatus::from_str_token(&self.status)
            .unwrap_or(ValidationCheckStatus::Pending);
        item.apply_status(status, self.evidence_note);
        item
    }
}
