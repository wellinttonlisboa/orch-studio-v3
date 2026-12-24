//! [`CardRolloutRecord`] — homolog → production rollout aggregate.

use super::RolloutDeploymentPatch;
use super::card_id::CardId;
use super::deployment_status::DeploymentStatus;
use super::error::BoardError;
use super::rollout_deployment::RolloutDeployment;
use super::rollout_environment::RolloutEnvironment;
use super::rollout_spec_criteria::bootstrap_rollout_validation_items;
use super::rollout_validation_item::RolloutValidationItem;
use super::validation_check_status::ValidationCheckStatus;

/// Persisted rollout state for one card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardRolloutRecord {
    card_id: CardId,
    homolog: Option<RolloutDeployment>,
    production: Option<RolloutDeployment>,
    validations: Vec<RolloutValidationItem>,
    release_notes_generated: bool,
    postmortem_generated: bool,
}

impl CardRolloutRecord {
    /// Empty rollout for a card (validation rows bootstrapped separately).
    #[must_use]
    pub fn empty(card_id: CardId, validations: Vec<RolloutValidationItem>) -> Self {
        Self {
            card_id,
            homolog: None,
            production: None,
            validations,
            release_notes_generated: false,
            postmortem_generated: false,
        }
    }

    /// Bootstraps rollout with default validation rows from `spec.md`.
    #[must_use]
    pub fn bootstrap(card_id: CardId, spec_md: Option<&str>) -> Self {
        Self::empty(card_id, bootstrap_rollout_validation_items(spec_md))
    }

    /// Card id.
    #[must_use]
    pub fn card_id(&self) -> &CardId {
        &self.card_id
    }

    /// Homolog deployment when recorded.
    #[must_use]
    pub fn homolog(&self) -> Option<&RolloutDeployment> {
        self.homolog.as_ref()
    }

    /// Production deployment when recorded.
    #[must_use]
    pub fn production(&self) -> Option<&RolloutDeployment> {
        self.production.as_ref()
    }

    /// Validation checklist rows.
    #[must_use]
    pub fn validations(&self) -> &[RolloutValidationItem] {
        &self.validations
    }

    /// Mutable validation rows.
    pub fn validations_mut(&mut self) -> &mut Vec<RolloutValidationItem> {
        &mut self.validations
    }

    /// Whether `release.md` was generated for this rollout.
    #[must_use]
    pub const fn release_notes_generated(&self) -> bool {
        self.release_notes_generated
    }

    /// Whether `postmortem.md` was generated (hotfix cards).
    #[must_use]
    pub const fn postmortem_generated(&self) -> bool {
        self.postmortem_generated
    }

    /// Records or updates a deployment for an environment.
    pub fn record_deployment(&mut self, deployment: RolloutDeployment) {
        match deployment.environment() {
            RolloutEnvironment::Homolog => self.homolog = Some(deployment),
            RolloutEnvironment::Production => self.production = Some(deployment),
        }
    }

    /// Marks release artifacts generated.
    pub fn mark_release_generated(&mut self, postmortem: bool) {
        self.release_notes_generated = true;
        if postmortem {
            self.postmortem_generated = true;
        }
    }

    /// Whether every validation row passed.
    #[must_use]
    pub fn all_validations_passed(&self) -> bool {
        !self.validations.is_empty()
            && self.validations.iter().all(|item| item.status() == ValidationCheckStatus::Passed)
    }

    /// Whether the homolog deployment is deployed or verified (ignores validation rows).
    #[must_use]
    pub fn homolog_deployment_live(&self) -> bool {
        self.homolog
            .as_ref()
            .is_some_and(|dep| dep.status().satisfies_homolog_promotion())
    }

    /// Whether homolog deployment is ready for production promotion.
    #[must_use]
    pub fn homolog_promotion_ready(&self) -> bool {
        self.homolog_deployment_live() && self.all_validations_passed()
    }

    /// Asserts promotion prerequisites.
    pub fn ensure_homolog_promotion_ready(&self) -> Result<(), BoardError> {
        let Some(dep) = self.homolog.as_ref() else {
            return Err(BoardError::RolloutPromotionBlocked(
                "homolog deployment is required".to_owned(),
            ));
        };
        if !dep.status().satisfies_homolog_promotion() {
            return Err(BoardError::RolloutPromotionBlocked(
                "homolog deployment must be deployed or verified".to_owned(),
            ));
        }
        if !self.all_validations_passed() {
            return Err(BoardError::RolloutPromotionBlocked(
                "all homolog validation checks must pass".to_owned(),
            ));
        }
        Ok(())
    }

    /// Whether production release can be completed.
    #[must_use]
    pub fn production_release_ready(&self) -> bool {
        self.production.as_ref().is_some_and(|dep| {
            matches!(dep.status(), DeploymentStatus::Deployed | DeploymentStatus::Verified)
        })
    }

    /// Asserts release completion prerequisites.
    pub fn ensure_production_release_ready(&self) -> Result<(), BoardError> {
        if !self.production_release_ready() {
            return Err(BoardError::RolloutReleaseBlocked(
                "production deployment must be deployed or verified".to_owned(),
            ));
        }
        Ok(())
    }

    /// Marks production deployment verified after release generation.
    pub fn mark_production_verified(&mut self) {
        if let Some(dep) = self.production.as_mut() {
            let patch = RolloutDeploymentPatch::new(
                dep.version().to_owned(),
                dep.feature_flag().to_owned(),
                dep.rollout_percentage(),
                dep.pipeline_url().cloned(),
                DeploymentStatus::Verified,
                dep.deployed_at().map(str::to_owned),
                dep.notes().to_owned(),
            );
            dep.apply_patch(patch);
        }
    }
}
