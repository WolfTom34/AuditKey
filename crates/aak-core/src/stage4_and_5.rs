//! Stage 4 (Presentation & Trust Building `S01..S07`) and Stage 5 (Director Declarations &
//! Auditor Entry `D01..D07`) deterministic state machines.
//!
//! Enforces invariants from `docs/AAK_Etape_4_Pseudocode_Consolide_Verifie.md` and
//! `docs/AAK_Etape_5_Pseudocode_Consolide_et_Verification.md`:
//! - Stage 4 has zero operational effect; draft mode selection never overwrites `confirmed_mode`.
//! - Reviewing (`REVIEW`) a section from `S07` returns directly to `S07` on `Next`.
//! - Stage 5 enforces strict dependency order `D01 -> D02 -> D03 -> D04 -> D05 -> D06 -> D07 -> Handoff`.
//! - Pre-code `BootstrapOnboardingOnly` authority is restricted to `D01..D04` while Director code is absent.
//! - Modifying `D02` (designation) or `D03` (scope) invalidates downstream confirmations without erasing history.
//! - 10-minute inactivity lock is unlockable **only** by the Director code once created.

use aak_ports::{
    AccompanimentMode, AuthorityContext, CredentialEpoch, CredentialPresence, Ipv4Cidr, Revision,
    ScopeVersion,
};

// ============================================================================
// Stage 4 — Presentation & Accompaniment Mode (`S01..S07`)
// ============================================================================

/// The 7 pedagogical presentation sections of Stage 4 (`S01` to `S07`).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub enum Stage4Section {
    /// S01: Welcome and cockpit discovery.
    #[default]
    S01Cockpit = 1,
    /// S02: Roles (Director, Auditor, Alfred, Product).
    S02Roles = 2,
    /// S03: Overall 9-step flow (Step 9 marked out-of-V1).
    S03Flow = 3,
    /// S04: Nature of collected information.
    S04InformationNature = 4,
    /// S05: Coverage and explicit limits.
    S05CoverageLimits = 5,
    /// S06: Accompaniment mode selection (`PAS_A_PAS`, `COMPRENDRE`, `DETAILS`).
    S06Accompaniment = 6,
    /// S07: Synthesis and handoff request to Stage 5.
    S07Synthesis = 7,
}

impl Stage4Section {
    /// Nominal next section in linear order (`S01 -> ... -> S07`).
    #[must_use]
    pub const fn next_nominal(self) -> Self {
        match self {
            Self::S01Cockpit => Self::S02Roles,
            Self::S02Roles => Self::S03Flow,
            Self::S03Flow => Self::S04InformationNature,
            Self::S04InformationNature => Self::S05CoverageLimits,
            Self::S05CoverageLimits => Self::S06Accompaniment,
            Self::S06Accompaniment | Self::S07Synthesis => Self::S07Synthesis,
        }
    }
}

/// Navigation mode inside Stage 4 (`NORMAL` vs anchored `REVIEW` from `S07`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Stage4NavMode {
    /// Standard sequential or summary navigation.
    #[default]
    Normal,
    /// Review opened from `S07` synthesis; `Next` returns directly to `return_anchor`.
    Review {
        /// Anchor section to return to (`S07Synthesis`).
        return_anchor: Stage4Section,
    },
}

/// Typed events handled by the Stage 4 reducer (Chapter 9 of `AAK_Etape_4`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage4Event {
    /// Primary "Next" / "Back to synthesis" button.
    Next,
    /// Direct jump via the table of contents (`S01..S07`).
    JumpToSection(Stage4Section),
    /// Open a section in anchored `Review` mode from `S07Synthesis`.
    ReviewFromSynthesis(Stage4Section),
    /// Select an unconfirmed draft accompaniment mode in `S06`.
    SelectModeDraft(AccompanimentMode),
    /// Confirm the selected accompaniment mode in `S06` and advance to `S07`.
    ConfirmMode,
    /// Pedagogical quiz / comparison / temporary rephrasing (zero business or preference mutation).
    PedagogicalInteractionOnly,
    /// Explicit request on `S07` to complete presentation and open Stage 5 Declarations.
    RequestStage5Handoff,
}

/// Errors / guards returned by Stage 4 actions.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage4Error {
    /// Cannot advance from `S06` or exit `S07` without a confirmed accompaniment mode.
    AccompanimentModeRequired,
    /// Cannot select `AccompanimentMode::None` as a valid mode choice.
    InvalidAccompanimentMode,
    /// `ReviewFromSynthesis` or `RequestStage5Handoff` requires being on `S07Synthesis`.
    NotOnSynthesisSection,
    /// Previous checkpoint write returned `UNKNOWN`; reconciliation required before mutation.
    ReconciliationRequired,
}

/// Deterministic Stage 4 view and progression state (`Stage4ViewState`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Stage4State {
    /// Current section (`S01..S07`).
    pub current_section: Stage4Section,
    /// Current navigation mode (`Normal` vs `Review`).
    pub nav_mode: Stage4NavMode,
    /// Unconfirmed draft mode selected on `S06` (cleared on leaving `S06` without confirmation).
    pub selected_mode_draft: AccompanimentMode,
    /// Confirmed accompaniment mode (`NONE` until explicitly confirmed on `S06`).
    pub confirmed_mode: AccompanimentMode,
    /// Bitmask of visited sections (`bit 1..=7`).
    pub opened_sections_mask: u8,
    /// Whether a checkpoint write is currently `UNKNOWN`.
    pub checkpoint_unknown: bool,
    /// Whether the handoff to Stage 5 has been durably confirmed.
    pub handoff_completed: bool,
}

impl Stage4State {
    /// Creates a new Stage 4 state starting at `S01Cockpit`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            current_section: Stage4Section::S01Cockpit,
            nav_mode: Stage4NavMode::Normal,
            selected_mode_draft: AccompanimentMode::None,
            confirmed_mode: AccompanimentMode::None,
            opened_sections_mask: 1u8 << (Stage4Section::S01Cockpit as u8),
            checkpoint_unknown: false,
            handoff_completed: false,
        }
    }

    /// Applies a typed [`Stage4Event`] without recursive loops (`AAK_Etape_4` §9 & §16).
    ///
    /// # Errors
    /// Returns [`Stage4Error`] if a guard rejects the transition (state remains unchanged).
    pub fn apply_event(&mut self, event: Stage4Event) -> Result<(), Stage4Error> {
        if self.checkpoint_unknown {
            return Err(Stage4Error::ReconciliationRequired);
        }
        match event {
            Stage4Event::PedagogicalInteractionOnly => Ok(()),
            Stage4Event::SelectModeDraft(mode) => {
                if mode == AccompanimentMode::None {
                    return Err(Stage4Error::InvalidAccompanimentMode);
                }
                if self.current_section != Stage4Section::S06Accompaniment {
                    return Err(Stage4Error::AccompanimentModeRequired);
                }
                self.selected_mode_draft = mode;
                Ok(())
            }
            Stage4Event::ConfirmMode => {
                if self.current_section != Stage4Section::S06Accompaniment {
                    return Err(Stage4Error::AccompanimentModeRequired);
                }
                let candidate = if self.selected_mode_draft != AccompanimentMode::None {
                    self.selected_mode_draft
                } else {
                    self.confirmed_mode
                };
                if candidate == AccompanimentMode::None {
                    return Err(Stage4Error::AccompanimentModeRequired);
                }
                self.confirmed_mode = candidate;
                self.selected_mode_draft = AccompanimentMode::None;
                self.current_section = Stage4Section::S07Synthesis;
                self.nav_mode = Stage4NavMode::Normal;
                self.opened_sections_mask |= 1u8 << (Stage4Section::S07Synthesis as u8);
                Ok(())
            }
            Stage4Event::Next => {
                if self.current_section == Stage4Section::S06Accompaniment
                    && self.nav_mode == Stage4NavMode::Normal
                    && self.confirmed_mode == AccompanimentMode::None
                {
                    return Err(Stage4Error::AccompanimentModeRequired);
                }
                self.selected_mode_draft = AccompanimentMode::None;
                let dest = match self.nav_mode {
                    Stage4NavMode::Review { return_anchor } => return_anchor,
                    Stage4NavMode::Normal => self.current_section.next_nominal(),
                };
                self.current_section = dest;
                self.nav_mode = Stage4NavMode::Normal;
                self.opened_sections_mask |= 1u8 << (dest as u8);
                Ok(())
            }
            Stage4Event::JumpToSection(target) => {
                if self.current_section == Stage4Section::S06Accompaniment {
                    self.selected_mode_draft = AccompanimentMode::None;
                }
                self.current_section = target;
                self.nav_mode = Stage4NavMode::Normal;
                self.opened_sections_mask |= 1u8 << (target as u8);
                Ok(())
            }
            Stage4Event::ReviewFromSynthesis(target) => {
                if self.current_section != Stage4Section::S07Synthesis {
                    return Err(Stage4Error::NotOnSynthesisSection);
                }
                self.selected_mode_draft = AccompanimentMode::None;
                self.current_section = target;
                self.nav_mode = Stage4NavMode::Review {
                    return_anchor: Stage4Section::S07Synthesis,
                };
                self.opened_sections_mask |= 1u8 << (target as u8);
                Ok(())
            }
            Stage4Event::RequestStage5Handoff => {
                if self.current_section != Stage4Section::S07Synthesis {
                    return Err(Stage4Error::NotOnSynthesisSection);
                }
                if self.confirmed_mode == AccompanimentMode::None {
                    return Err(Stage4Error::AccompanimentModeRequired);
                }
                self.handoff_completed = true;
                Ok(())
            }
        }
    }
}

// ============================================================================
// Stage 5 — Director Declarations & Auditor Entry (`D01..D07`)
// ============================================================================

/// Perceived risk scale declared in `D01` before any technical restitution (`AAK_Etape_5` §8).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PerceivedRiskLevel {
    /// Low perceived risk ("Faible").
    Faible = 1,
    /// Moderate perceived risk ("Modéré").
    Modere = 2,
    /// High perceived risk ("Élevé").
    Eleve = 3,
    /// Very high perceived risk ("Très élevé").
    TresEleve = 4,
    /// Unable to evaluate ("Je ne sais pas l'évaluer" — never defaults to `Faible`).
    NeSaitPas = 5,
}

/// Designation mode for the Auditor in `D02` (`SELF` vs `OTHER`).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AuditorDesignationKind {
    /// Director also performs the operational audit (`SELF`), using a distinct `AUDITOR` session.
    SelfDirectorIsAuditor = 1,
    /// Separate designated person (`OTHER`).
    OtherPerson = 2,
}

/// Status of the auditor code handover in `D06` (`NOT_HANDLED`, `DECLARED_DELIVERED`, `SELF_ACCESS_PREPARED`).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum HandoverStatus {
    /// Code generated, but handover not yet declared (`NOT_HANDLED`).
    #[default]
    NotHandled = 0,
    /// Handover to `OTHER` auditor explicitly declared by Director (`DECLARED_DELIVERED`).
    DeclaredDelivered = 1,
    /// Self-access prepared when `designation == SelfDirectorIsAuditor` (`SELF_ACCESS_PREPARED`).
    SelfAccessPrepared = 2,
}

/// Blocking / refusal reasons for Stage 5 actions (`AAK_Etape_5` §9–§24).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage5Error {
    /// Pending `UNKNOWN` write requires reconciliation before any new mutation.
    ReconciliationRequired,
    /// Session is locked due to 10-minute inactivity; requires Director code unlock.
    SessionLockedInactivity,
    /// Insufficient or wrong role authority for the requested declaration step.
    UnauthorizedActor,
    /// Required upstream declaration step (`D01..D07`) is missing or unverified.
    PreconditionMissing(&'static str),
    /// Scope declaration contains contradictory inclusions/exclusions or unauthorized BYOD.
    ContradictoryOrUnauthorizedScope,
    /// Director code already exists (`D04` initial creation cannot overwrite an existing code).
    DirectorCodeAlreadyExists,
    /// Staff information declaration (`D05`) was negative or uncertain.
    InformationNotConfirmed,
    /// Bound version (`scope_version`, `designation_version`, or `credential_epoch`) is stale.
    VersionOrEpochMismatch,
    /// Open policy parameter (`OPEN-72H`, `OPEN-BOOTSTRAP`, etc.) is unresolved.
    PolicyUnresolved,
    /// Handover mode does not match `SELF` vs `OTHER` auditor designation.
    InvalidHandoverMode,
    /// Declared scope CIDR list is empty or exceeds the bounded capacity.
    ScopeCidrInvalid,
}

/// Snapshot of Stage 5 declarations and access bindings (`Stage5Snapshot`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Stage5State {
    /// Current state revision on `Clé A`.
    pub revision: Revision,
    /// Whether a write is currently `UNKNOWN`.
    pub pending_write_unknown: bool,
    /// Whether the session is locked after 10 minutes of inactivity.
    pub inactivity_locked: bool,
    /// `D01`: Verified company version (`0` if absent).
    pub company_version: u32,
    /// `D01`: Declared perceived risk before technical restitution.
    pub perceived_risk: Option<PerceivedRiskLevel>,
    /// `D02`: Verified auditor designation version (`0` if absent).
    pub designation_version: u32,
    /// `D02`: Designated auditor mode (`Self` vs `Other`).
    pub designation_kind: Option<AuditorDesignationKind>,
    /// `D03`: Verified scope version (`ScopeVersion(0)` if absent).
    pub scope_version: ScopeVersion,
    /// `D03`: Whether personal BYOD devices are explicitly authorized (default `false`).
    pub byod_explicitly_authorized: bool,
    /// `D03`: Declared authorized IPv4 CIDRs (bounded, `None` slots unused).
    pub authorized_cidrs: [Option<Ipv4Cidr>; 16],
    /// `D04`: Authoritative state of the Director credential.
    pub director_credential: CredentialPresence,
    /// `D05`: Scope version bound to the Director's staff-information confirmation (`None` if unconfirmed).
    pub info_confirmed_scope: Option<ScopeVersion>,
    /// `D06`: Authoritative state of the 72-hour Auditor credential.
    pub auditor_credential: CredentialPresence,
    /// `D06`: Active delegation epoch (`CredentialEpoch(0)` if none).
    pub credential_epoch: CredentialEpoch,
    /// `D06`: Designation version bound to the current auditor credential.
    pub credential_designation_bound: u32,
    /// `D06`: Scope version bound to the current auditor credential.
    pub credential_scope_bound: ScopeVersion,
    /// `D06`: Handover state of the current auditor credential.
    pub handover: HandoverStatus,
    /// `D07`: Confirmed auditor entry binding `(scope_version, designation_version, epoch)`.
    pub auditor_entry_bound: Option<(ScopeVersion, u32, CredentialEpoch)>,
    /// Final Stage 5 completion flag routing to Stage 6 Network Preparation (zero scan started).
    pub declarations_completed: bool,
}

impl Stage5State {
    /// Declares the authorized IPv4 CIDRs of the mission scope.
    ///
    /// The list is bounded to 16 entries; an empty list is refused because a mission scope must
    /// name at least one authorized network. No CIDR is ever derived from the host address.
    /// Every CIDR must lie inside RFC1918 or IPv4 link-local space.
    ///
    /// # Errors
    /// Returns [`Stage5Error::ScopeCidrInvalid`] for an empty, oversized, or non-private list.
    pub fn set_authorized_cidrs(&mut self, cidrs: &[Ipv4Cidr]) -> Result<(), Stage5Error> {
        Self::validate_authorized_cidrs(cidrs)?;
        self.authorized_cidrs = [None; 16];
        for (slot, cidr) in self.authorized_cidrs.iter_mut().zip(cidrs) {
            *slot = Some(*cidr);
        }
        Ok(())
    }

    fn validate_authorized_cidrs(cidrs: &[Ipv4Cidr]) -> Result<(), Stage5Error> {
        if cidrs.is_empty()
            || cidrs.len() > 16
            || cidrs.iter().any(|cidr| !cidr.is_private_or_link_local())
        {
            return Err(Stage5Error::ScopeCidrInvalid);
        }
        Ok(())
    }

    /// Records `D03` with the declared private CIDR list atomically.
    ///
    /// The CIDR list is validated before D03 mutates any state, so a refused scope leaves the
    /// previous declaration intact.
    ///
    /// # Errors
    /// Returns [`Stage5Error::ScopeCidrInvalid`] for an invalid CIDR list or the standard D03
    /// guards otherwise.
    pub fn record_d03_scope_with_cidrs(
        &mut self,
        actor: AuthorityContext,
        has_contradiction: bool,
        include_byod: bool,
        byod_policy_resolved: bool,
        cidrs: &[Ipv4Cidr],
    ) -> Result<(), Stage5Error> {
        Self::validate_authorized_cidrs(cidrs)?;
        self.record_d03_scope(actor, has_contradiction, include_byod, byod_policy_resolved)?;
        self.set_authorized_cidrs(cidrs)?;
        Ok(())
    }

    /// Declared authorized IPv4 CIDRs, in declaration order.
    #[must_use]
    pub fn declared_cidrs(&self) -> Vec<Ipv4Cidr> {
        self.authorized_cidrs.iter().flatten().copied().collect()
    }

    /// Creates an initial empty Stage 5 state (`VERIFIED_INITIAL_EMPTY`) with `AbsentVerified` Director code.
    #[must_use]
    pub const fn new_initial() -> Self {
        Self {
            revision: Revision(1),
            pending_write_unknown: false,
            inactivity_locked: false,
            company_version: 0,
            perceived_risk: None,
            designation_version: 0,
            designation_kind: None,
            scope_version: ScopeVersion(0),
            byod_explicitly_authorized: false,
            authorized_cidrs: [None; 16],
            director_credential: CredentialPresence::AbsentVerified,
            info_confirmed_scope: None,
            auditor_credential: CredentialPresence::AbsentVerified,
            credential_epoch: CredentialEpoch(0),
            credential_designation_bound: 0,
            credential_scope_bound: ScopeVersion(0),
            handover: HandoverStatus::NotHandled,
            auditor_entry_bound: None,
            declarations_completed: false,
        }
    }

    const fn check_common_guards(&self) -> Result<(), Stage5Error> {
        if self.pending_write_unknown {
            return Err(Stage5Error::ReconciliationRequired);
        }
        if self.inactivity_locked {
            return Err(Stage5Error::SessionLockedInactivity);
        }
        Ok(())
    }

    const fn check_bootstrap_or_director(
        &self,
        actor: AuthorityContext,
    ) -> Result<(), Stage5Error> {
        match (self.director_credential, actor) {
            (CredentialPresence::AbsentVerified, AuthorityContext::BootstrapOnboardingOnly)
            | (CredentialPresence::PresentVerified, AuthorityContext::Director { .. }) => Ok(()),
            _ => Err(Stage5Error::UnauthorizedActor),
        }
    }

    /// Unlocks a 10-minute inactivity lock (`IT27` / `IT28`).
    ///
    /// Invariant: Once the Director code exists (`PresentVerified`), **only** `AuthorityContext::Director`
    /// can unlock the session; an `Auditor` code is strictly rejected.
    ///
    /// # Errors
    /// Returns [`Stage5Error`] if `pending_write_unknown` is set or `actor` lacks unlock authority.
    pub fn unlock_inactivity(&mut self, actor: AuthorityContext) -> Result<(), Stage5Error> {
        if self.pending_write_unknown {
            return Err(Stage5Error::ReconciliationRequired);
        }
        match (self.director_credential, actor) {
            (CredentialPresence::PresentVerified, AuthorityContext::Director { .. })
            | (CredentialPresence::AbsentVerified, AuthorityContext::BootstrapOnboardingOnly) => {
                self.inactivity_locked = false;
                Ok(())
            }
            _ => Err(Stage5Error::UnauthorizedActor),
        }
    }

    /// `D01`: Records company presentation and perceived risk prior to any technical restitution.
    ///
    /// # Errors
    /// Returns [`Stage5Error`] if guards fail or `actor` is unauthorized.
    pub fn record_d01_company(
        &mut self,
        actor: AuthorityContext,
        risk: PerceivedRiskLevel,
    ) -> Result<(), Stage5Error> {
        self.check_common_guards()?;
        self.check_bootstrap_or_director(actor)?;
        self.company_version = self.company_version.saturating_add(1);
        self.perceived_risk = Some(risk);
        Ok(())
    }

    /// `D02`: Records or updates the Auditor designation (`SELF` or `OTHER`).
    ///
    /// Invalidation rule (§19): Changing the auditor designation invalidates any existing auditor
    /// credential, handover, and auditor entry confirmation.
    ///
    /// # Errors
    /// Returns [`Stage5Error`] if `D01` is missing or `actor` is unauthorized.
    pub fn record_d02_designation(
        &mut self,
        actor: AuthorityContext,
        kind: AuditorDesignationKind,
    ) -> Result<(), Stage5Error> {
        self.check_common_guards()?;
        self.check_bootstrap_or_director(actor)?;
        if self.company_version == 0 {
            return Err(Stage5Error::PreconditionMissing("D01_COMPANY"));
        }
        self.designation_version = self.designation_version.saturating_add(1);
        self.designation_kind = Some(kind);
        if self.auditor_credential == CredentialPresence::PresentVerified {
            self.auditor_credential = CredentialPresence::ExpiredOrRevoked;
        }
        self.handover = HandoverStatus::NotHandled;
        self.auditor_entry_bound = None;
        self.declarations_completed = false;
        Ok(())
    }

    /// `D03`: Validates the declared audit scope (exclusions, BYOD default exclusion).
    ///
    /// Invalidation rule (§19): Modifying the scope invalidates `D05` information confirmation
    /// and `D07` auditor entry confirmation for the previous scope version.
    ///
    /// # Errors
    /// Returns [`Stage5Error`] if `D02` is missing, scope is contradictory, or BYOD lacks justification.
    pub fn record_d03_scope(
        &mut self,
        actor: AuthorityContext,
        has_contradiction: bool,
        include_byod: bool,
        byod_policy_resolved: bool,
    ) -> Result<(), Stage5Error> {
        self.check_common_guards()?;
        self.check_bootstrap_or_director(actor)?;
        if self.designation_version == 0 {
            return Err(Stage5Error::PreconditionMissing("D02_DESIGNATION"));
        }
        if has_contradiction || (include_byod && !byod_policy_resolved) {
            return Err(Stage5Error::ContradictoryOrUnauthorizedScope);
        }
        self.scope_version = ScopeVersion(self.scope_version.0.saturating_add(1));
        self.byod_explicitly_authorized = include_byod;
        self.info_confirmed_scope = None;
        self.auditor_entry_bound = None;
        self.declarations_completed = false;
        Ok(())
    }

    /// `D04`: Creates the initial Director credential (`ABSENT_VERIFIED -> PRESENT_VERIFIED`).
    ///
    /// # Errors
    /// Returns [`Stage5Error`] if `D03` is missing, code already exists, or `actor` is not bootstrap.
    pub fn record_d04_create_director_code(
        &mut self,
        actor: AuthorityContext,
    ) -> Result<(), Stage5Error> {
        self.check_common_guards()?;
        if self.scope_version.0 == 0 {
            return Err(Stage5Error::PreconditionMissing("D03_SCOPE"));
        }
        if self.director_credential != CredentialPresence::AbsentVerified {
            return Err(Stage5Error::DirectorCodeAlreadyExists);
        }
        if actor != AuthorityContext::BootstrapOnboardingOnly {
            return Err(Stage5Error::UnauthorizedActor);
        }
        self.director_credential = CredentialPresence::PresentVerified;
        Ok(())
    }

    /// `D05`: Confirms staff prior information signed with the Director code for the current scope.
    ///
    /// # Errors
    /// Returns [`Stage5Error`] if Director is not authenticated, `D04` is missing, or `confirmed` is false.
    pub fn record_d05_confirm_information(
        &mut self,
        actor: AuthorityContext,
        confirmed: bool,
    ) -> Result<(), Stage5Error> {
        self.check_common_guards()?;
        if self.director_credential != CredentialPresence::PresentVerified {
            return Err(Stage5Error::PreconditionMissing("D04_DIRECTOR_CODE"));
        }
        if !matches!(actor, AuthorityContext::Director { .. }) {
            return Err(Stage5Error::UnauthorizedActor);
        }
        if !confirmed {
            self.info_confirmed_scope = None;
            return Err(Stage5Error::InformationNotConfirmed);
        }
        self.info_confirmed_scope = Some(self.scope_version);
        Ok(())
    }

    /// `D06`: Generates or renews the 72-hour Auditor credential, invalidating any prior epoch.
    ///
    /// # Errors
    /// Returns [`Stage5Error`] if `D05` does not match the current scope or `policy_72h_resolved` is false.
    pub fn record_d06_issue_auditor_code(
        &mut self,
        actor: AuthorityContext,
        policy_72h_resolved: bool,
    ) -> Result<CredentialEpoch, Stage5Error> {
        self.check_common_guards()?;
        if !matches!(actor, AuthorityContext::Director { .. }) {
            return Err(Stage5Error::UnauthorizedActor);
        }
        if self.info_confirmed_scope != Some(self.scope_version) {
            return Err(Stage5Error::PreconditionMissing(
                "D05_INFORMATION_CURRENT_SCOPE",
            ));
        }
        if !policy_72h_resolved {
            return Err(Stage5Error::PolicyUnresolved);
        }
        self.credential_epoch = CredentialEpoch(self.credential_epoch.0.saturating_add(1));
        self.auditor_credential = CredentialPresence::PresentVerified;
        self.credential_designation_bound = self.designation_version;
        self.credential_scope_bound = self.scope_version;
        self.handover = HandoverStatus::NotHandled;
        self.auditor_entry_bound = None;
        self.declarations_completed = false;
        Ok(self.credential_epoch)
    }

    /// `D06` (Step 2): Records the separate handover of the Auditor code (`OTHER` vs `SELF`).
    ///
    /// # Errors
    /// Returns [`Stage5Error`] if no active Auditor code exists or handover mismatches designation.
    pub fn record_d06_handover(
        &mut self,
        actor: AuthorityContext,
        handover: HandoverStatus,
    ) -> Result<(), Stage5Error> {
        self.check_common_guards()?;
        if !matches!(actor, AuthorityContext::Director { .. }) {
            return Err(Stage5Error::UnauthorizedActor);
        }
        if self.auditor_credential != CredentialPresence::PresentVerified {
            return Err(Stage5Error::PreconditionMissing("D06_AUDITOR_CREDENTIAL"));
        }
        match (self.designation_kind, handover) {
            (Some(AuditorDesignationKind::OtherPerson), HandoverStatus::DeclaredDelivered)
            | (
                Some(AuditorDesignationKind::SelfDirectorIsAuditor),
                HandoverStatus::SelfAccessPrepared,
            ) => {
                self.handover = handover;
                Ok(())
            }
            _ => Err(Stage5Error::InvalidHandoverMode),
        }
    }

    /// `D07`: Confirms Auditor entry into the mission under an authenticated `Auditor` session.
    ///
    /// Invariant: Even when `designation == SelfDirectorIsAuditor`, `actor` MUST be
    /// `AuthorityContext::Auditor` (Director role alone never satisfies `D07`).
    ///
    /// # Errors
    /// Returns [`Stage5Error`] if handover is missing, role is not `Auditor`, or versions mismatch.
    pub fn record_d07_auditor_entry(&mut self, actor: AuthorityContext) -> Result<(), Stage5Error> {
        self.check_common_guards()?;
        if self.auditor_credential != CredentialPresence::PresentVerified {
            return Err(Stage5Error::PreconditionMissing("D06_AUDITOR_CREDENTIAL"));
        }
        if self.handover == HandoverStatus::NotHandled {
            return Err(Stage5Error::PreconditionMissing("D06_HANDOVER"));
        }
        let AuthorityContext::Auditor { epoch, scope_bound } = actor else {
            return Err(Stage5Error::UnauthorizedActor);
        };
        if epoch != self.credential_epoch
            || scope_bound != self.scope_version
            || self.credential_scope_bound != self.scope_version
            || self.credential_designation_bound != self.designation_version
        {
            return Err(Stage5Error::VersionOrEpochMismatch);
        }
        self.auditor_entry_bound = Some((self.scope_version, self.designation_version, epoch));
        Ok(())
    }

    /// Completes Stage 5 and routes to Stage 6 Network Preparation (`scan_started = false`).
    ///
    /// # Errors
    /// Returns [`Stage5Error`] if any declaration, handover, or entry binding is incomplete or stale.
    pub fn request_network_preparation(
        &mut self,
        actor: AuthorityContext,
    ) -> Result<(), Stage5Error> {
        self.check_common_guards()?;
        if self.company_version == 0
            || self.designation_version == 0
            || self.scope_version.0 == 0
            || self.director_credential != CredentialPresence::PresentVerified
            || self.info_confirmed_scope != Some(self.scope_version)
            || self.auditor_credential != CredentialPresence::PresentVerified
            || self.handover == HandoverStatus::NotHandled
        {
            return Err(Stage5Error::PreconditionMissing("STAGE5_INCOMPLETE"));
        }
        let AuthorityContext::Auditor { epoch, scope_bound } = actor else {
            return Err(Stage5Error::UnauthorizedActor);
        };
        if self.auditor_entry_bound != Some((self.scope_version, self.designation_version, epoch))
            || scope_bound != self.scope_version
            || epoch != self.credential_epoch
        {
            return Err(Stage5Error::VersionOrEpochMismatch);
        }
        self.declarations_completed = true;
        Ok(())
    }
}
