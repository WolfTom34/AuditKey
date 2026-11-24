//! Stage 6 / Phase 1 — Internal network audit deterministic state machine (`N01` to `N10`).
//!
//! Enforces invariants from `docs/AAK_Etape_6_Pseudocode_Complet_Consolide_Verification.md`:
//! - 13 mandatory pre-launch guards (`ScopeGuard` + journal + approval + budgets + capability).
//! - Automatic asset linking (`AUTO_IDENTIFIERS`) requires both hostname and hardware identifier,
//!   a unique candidate (`matching_candidates == 1`), comparable sources, and zero contradiction.
//! - `NOM-PC-V1` assigns a unique mission display name without renaming the OS hostname or mutating `asset_id`.
//! - Phase 1 freeze/closure requires quiescent workers, no unknown writes, verified integrity, and current version.
//! - Degraded `HOST_ONLY` path requires explicit policy authorization and records coverage reserves.

use aak_ports::{AssetId, AuthorityContext, NetControlId, NetDiscoveryOp};

/// Maximum number of network assets/observations stored in `NetworkAssetSoA`.
pub const MAX_NETWORK_ASSETS: usize = 128;

/// Network execution backend: laboratory double or real bounded adapter.
///
/// `Real` is `TEST` only until the network campaigns are qualified; a mission that requests
/// `Real` in `PRODUCTION` is refused at creation.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum NetworkMode {
    /// Deterministic laboratory double (default).
    #[default]
    Simulated = 0,
    /// Real bounded adapter over operator-declared CIDRs.
    Real = 1,
}

/// Blocking and refusal reasons in Stage 6 (`N01..N10`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage6Error {
    /// One or more of the 13 active launch guards failed.
    LaunchGuardFailed,
    /// Actor is not an authenticated `Auditor` (e.g. `Director` alone or locked session).
    UnauthorizedActor,
    /// `NOM-PC-V1` display name is empty after trimming or exceeds 64 bytes.
    InvalidDisplayName,
    /// `NOM-PC-V1` display name is already assigned to another asset in the mission.
    DuplicateDisplayName,
    /// Asset slot index is out of bounds (`>= count`).
    InvalidAssetSlot,
    /// Cannot freeze/close Phase 1 while workers are running/stopping, writes are unknown, or state is stale.
    ClosureGuardFailed,
    /// Artifact chain step called out of order (`Closure -> Coverage -> Report -> HostRoute`).
    ArtifactChainOrderViolation,
    /// Official Phase 1 coverage calculation requires an explicit coverage profile (`O09`).
    CoverageProfileUnresolved,
    /// Degraded `HOST_ONLY` path is not authorized by policy or phase is not blocked.
    HostOnlyPathNotAllowed,
    /// Pending `UNKNOWN` write or unresolved execution requires reconciliation first.
    ReconciliationRequired,
}

/// The 13 mandatory pre-launch guards for any Stage 6 discovery or active control plan (§27.1).
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NetworkLaunchGuards {
    /// 1. Valid unlocked `Auditor` session and delegation.
    pub access_valid: bool,
    /// 2. Operational key `A` present and verified.
    pub key_present: bool,
    /// 3. Application and mission bundle integrity established.
    pub integrity_ok: bool,
    /// 4. Local network is private (RFC1918 / local link).
    pub private_network: bool,
    /// 5. Network attachment to the audited organization is proven.
    pub authorized_org: bool,
    /// 6. Network is neither public, shared, nor multi-interface/VPN ambiguous.
    pub unambiguous_not_shared: bool,
    /// 7. Scope version matches current Stage 5 declaration.
    pub scope_current: bool,
    /// 8. Local network interface context revision matches the plan preview.
    pub context_current: bool,
    /// 9. Pre-execution `STARTED` intent is durably confirmed in the journal on `Clé A`.
    pub journal_confirmed: bool,
    /// 10. Auditor's explicit plan confirmation is current and unconsumed.
    pub approval_current: bool,
    /// 11. Time and byte budgets are instantiated (`O02`).
    pub budgets_defined: bool,
    /// 12. Underlying OS/protocol adapter is delivered and available (`O11`).
    pub capability_available: bool,
    /// 13. Zero pending `UNKNOWN` writes or conflicting active runs.
    pub no_unknown_write: bool,
}

impl NetworkLaunchGuards {
    /// Returns `true` if and only if all 13 pre-launch guards are satisfied.
    #[must_use]
    pub const fn all_satisfied(&self) -> bool {
        self.access_valid
            && self.key_present
            && self.integrity_ok
            && self.private_network
            && self.authorized_org
            && self.unambiguous_not_shared
            && self.scope_current
            && self.context_current
            && self.journal_confirmed
            && self.approval_current
            && self.budgets_defined
            && self.capability_available
            && self.no_unknown_write
    }
}

/// Deterministic network scope guard (`NET00`/`NET01`): private, authorized, unambiguous.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ScopeGuard {
    /// Network is RFC1918/local-link, not public.
    pub private_network: bool,
    /// Attachment to the audited organization is proven.
    pub authorized_org: bool,
    /// Single active interface; no VPN/shared/ambiguous context.
    pub unambiguous_interface: bool,
    /// Scope version is current.
    pub scope_current: bool,
}

impl ScopeGuard {
    /// Authorizes local network work only when every scope predicate holds.
    ///
    /// # Errors
    /// Returns [`Stage6Error::LaunchGuardFailed`] for a public/shared/ambiguous/stale scope.
    pub const fn authorize(&self) -> Result<(), Stage6Error> {
        if self.private_network
            && self.authorized_org
            && self.unambiguous_interface
            && self.scope_current
        {
            Ok(())
        } else {
            Err(Stage6Error::LaunchGuardFailed)
        }
    }
}

/// Discovery plan (`NET02`–`NET08`); NET07 is strictly passive.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DiscoveryPlan<'a> {
    /// Planned discovery operations.
    pub ops: &'a [NetDiscoveryOp],
    /// Auditor approval for this exact discovery plan.
    pub approved: bool,
}

impl DiscoveryPlan<'_> {
    /// Validates that the plan is non-empty and approved.
    ///
    /// # Errors
    /// Returns [`Stage6Error::LaunchGuardFailed`] if the plan is empty or unapproved.
    pub fn validate(&self) -> Result<(), Stage6Error> {
        if self.ops.is_empty() || !self.approved {
            Err(Stage6Error::LaunchGuardFailed)
        } else {
            Ok(())
        }
    }

    /// Returns `true` when at least one operation emits packets.
    #[must_use]
    pub fn emits_packets(&self) -> bool {
        self.ops.iter().any(|op| !op.is_passive())
    }

    /// Returns `true` when the plan contains only passive operations (NET07).
    #[must_use]
    pub fn is_strictly_passive(&self) -> bool {
        !self.ops.is_empty() && self.ops.iter().all(|op| op.is_passive())
    }
}

/// Control plan (`R01`–`R24`) with a separate R20 approval.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NetworkControlPlan {
    /// Enabled controls by zero-based `R01..R24` index.
    pub controls: [bool; 24],
    /// R20 active probing approval, separate from the discovery/plan approval.
    pub r20_approved_separately: bool,
}

impl NetworkControlPlan {
    /// Creates an empty control plan.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            controls: [false; 24],
            r20_approved_separately: false,
        }
    }

    /// Enables one control.
    pub fn enable(&mut self, control: NetControlId) {
        self.controls[control.index() as usize] = true;
    }

    /// Returns the number of enabled controls.
    #[must_use]
    pub const fn count(&self) -> usize {
        let mut count = 0;
        let mut index = 0;
        while index < 24 {
            if self.controls[index] {
                count += 1;
            }
            index += 1;
        }
        count
    }

    /// Validates the plan and the separate R20 approval.
    ///
    /// # Errors
    /// Returns [`Stage6Error::LaunchGuardFailed`] for an empty plan or R20 without separate approval.
    pub const fn validate(&self) -> Result<(), Stage6Error> {
        if self.count() == 0 {
            return Err(Stage6Error::LaunchGuardFailed);
        }
        if self.controls[19] && !self.r20_approved_separately {
            return Err(Stage6Error::LaunchGuardFailed);
        }
        Ok(())
    }
}

impl Default for NetworkControlPlan {
    fn default() -> Self {
        Self::new()
    }
}

/// Outcome of evaluating whether a network observation can be auto-linked (`N06` / §16).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AutoLinkDecision {
    /// Automatically linked via concordant hostname and hardware identifier (`AUTO_IDENTIFIERS`).
    AutoLinkedUniqueCandidate,
    /// Must go through human physical confirmation (`HUMAN_PHYSICAL` / review).
    HumanPhysicalReviewRequired,
}

/// Evaluates automatic asset linking (`N06` `EvaluateAutoLink`).
///
/// Invariant (`AAK_Etape_6` §2 & §16):
/// Auto-linking requires both hostname and hardware identifier to be present, comparable sources,
/// zero contradiction, and a single unique candidate (`matching_candidates == 1`).
/// OUI vendor prefix or probable device classification alone is never sufficient.
#[must_use]
pub const fn evaluate_auto_link(
    has_hostname: bool,
    has_hardware_id: bool,
    matching_candidates: usize,
    has_contradiction: bool,
    sources_comparable: bool,
) -> AutoLinkDecision {
    if has_hostname
        && has_hardware_id
        && matching_candidates == 1
        && !has_contradiction
        && sources_comparable
    {
        AutoLinkDecision::AutoLinkedUniqueCandidate
    } else {
        AutoLinkDecision::HumanPhysicalReviewRequired
    }
}

/// Status of an observed network asset's identity link (`N06`).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AssetLinkStatus {
    /// Unconfirmed observation ("à identifier" or "à qualifier").
    #[default]
    ToIdentify = 0,
    /// Confirmed via `AUTO_IDENTIFIERS`.
    LinkedAuto = 1,
    /// Confirmed physically in front of the machine (`HUMAN_PHYSICAL`).
    LinkedPhysical = 2,
}

/// Structure of Arrays (SoA) for Stage 6 network assets and `NOM-PC-V1` naming (`5,312` B = 83 cache lines).
#[repr(C, align(64))]
#[derive(Clone, Copy, Debug)]
pub struct NetworkAssetSoA {
    /// Stable internal asset identifiers (`asset_id`, never mutated on rename).
    pub asset_ids: [AssetId; MAX_NETWORK_ASSETS],
    /// Observed technical OS hostname hashes (never mutated by `NOM-PC-V1`).
    pub hostname_hashes: [u64; MAX_NETWORK_ASSETS],
    /// Normalized case-insensitive comparison hashes of `NOM-PC-V1` (`0` if unnamed).
    pub display_name_hashes: [u64; MAX_NETWORK_ASSETS],
    /// Bitmasks (`bits 0..=23`) of applicable network controls `R01..R24` per asset.
    pub r_applicable_mask: [u32; MAX_NETWORK_ASSETS],
    /// Bitmasks (`bits 0..=23`) of covered network controls `R01..R24` per asset.
    pub r_covered_mask: [u32; MAX_NETWORK_ASSETS],
    /// Link confirmation status per asset.
    pub link_status: [AssetLinkStatus; MAX_NETWORK_ASSETS],
    /// Number of populated asset slots (`0..=128`).
    pub count: u16,
    /// Explicit padding to keep total structure size an exact multiple of 64 bytes (`5,312 B`).
    pub pad: [u8; 62],
}

impl Default for NetworkAssetSoA {
    fn default() -> Self {
        Self::new()
    }
}

impl NetworkAssetSoA {
    /// Creates an empty `NetworkAssetSoA`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            asset_ids: [AssetId([0; 16]); MAX_NETWORK_ASSETS],
            hostname_hashes: [0; MAX_NETWORK_ASSETS],
            display_name_hashes: [0; MAX_NETWORK_ASSETS],
            r_applicable_mask: [0; MAX_NETWORK_ASSETS],
            r_covered_mask: [0; MAX_NETWORK_ASSETS],
            link_status: [AssetLinkStatus::ToIdentify; MAX_NETWORK_ASSETS],
            count: 0,
            pad: [0; 62],
        }
    }

    /// Registers a network asset slot and returns its index (`0..128`).
    #[must_use]
    pub fn push_asset(
        &mut self,
        asset_id: AssetId,
        hostname_hash: u64,
        link: AssetLinkStatus,
    ) -> Option<u16> {
        let idx = self.count as usize;
        if idx >= MAX_NETWORK_ASSETS {
            return None;
        }
        self.asset_ids[idx] = asset_id;
        self.hostname_hashes[idx] = hostname_hash;
        self.display_name_hashes[idx] = 0;
        self.link_status[idx] = link;
        self.count += 1;
        Some(idx as u16)
    }

    /// Assigns or updates the `NOM-PC-V1` audit display name for `slot` (§17).
    ///
    /// Rules:
    /// - Trims outer ASCII spaces, rejects empty or `> 64` byte names.
    /// - Enforces case-insensitive ASCII uniqueness across all other assets in the mission.
    /// - Assigning the same name to the same asset is idempotent (`Ok(())`).
    /// - Never modifies `asset_ids[slot]`, `hostname_hashes[slot]`, or `count`.
    ///
    /// # Errors
    /// Returns [`Stage6Error`] if `slot` is invalid, name is empty, or another asset owns the name.
    pub fn assign_nom_pc_v1(&mut self, slot: u16, display_name: &str) -> Result<(), Stage6Error> {
        let idx = slot as usize;
        if idx >= self.count as usize {
            return Err(Stage6Error::InvalidAssetSlot);
        }
        let Some(name_hash) = hash_nom_pc_v1_casefold(display_name) else {
            return Err(Stage6Error::InvalidDisplayName);
        };
        let active_len = self.count as usize;
        for (other_idx, &existing_hash) in self.display_name_hashes[..active_len].iter().enumerate()
        {
            if other_idx != idx && existing_hash == name_hash {
                return Err(Stage6Error::DuplicateDisplayName);
            }
        }
        self.display_name_hashes[idx] = name_hash;
        Ok(())
    }
}

fn hash_nom_pc_v1_casefold(raw: &str) -> Option<u64> {
    let trimmed = raw.trim_matches(' ').as_bytes();
    if trimmed.is_empty() || trimmed.len() > 64 {
        return None;
    }
    // FNV-1a 64-bit over ASCII-lowercased bytes (never returns 0 for non-empty input)
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in trimmed {
        if b.is_ascii_control() {
            return None;
        }
        hash ^= u64::from(b.to_ascii_lowercase());
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    Some(if hash == 0 { 1 } else { hash })
}

/// Deterministic qualification of specific network rules (`R06`, `R13`, `R14`, `R17`, `R21`) (§20 & §27.1).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NetworkRuleVerdict {
    /// Evidence is insufficient or ambiguous; conclusion remains `Unknown` (never assumed compliant).
    Unknown,
    /// Exact local reference matched or announcement observed; produces the expected finding.
    ConfirmedFinding,
    /// Sufficient evidence of non-exposure / compliance.
    ConfirmedCompliant,
}

/// Evaluates conservative network rule preconditions (`R06`, `R13`, `R14`, `R17`, `R21` — §20 & §27.1).
#[must_use]
pub const fn evaluate_conservative_network_rule(
    rule_number: u8,
    evidence_complete: bool,
    local_reference_available: bool,
    positive_indicator_observed: bool,
) -> NetworkRuleVerdict {
    if !evidence_complete || rule_number < 1 || rule_number > 24 {
        return NetworkRuleVerdict::Unknown;
    }
    match rule_number {
        // R14 (SSDP): absence of passive announcement remains Unknown, never NotExposed
        14 => {
            if positive_indicator_observed {
                NetworkRuleVerdict::ConfirmedFinding
            } else {
                NetworkRuleVerdict::Unknown
            }
        }
        // R17 (CVE banner) & R21 (DHCP/DNS reference) & R13 (Time calendar): require local reference
        13 | 17 | 21 => {
            if !local_reference_available {
                NetworkRuleVerdict::Unknown
            } else if positive_indicator_observed {
                NetworkRuleVerdict::ConfirmedFinding
            } else {
                NetworkRuleVerdict::ConfirmedCompliant
            }
        }
        // R06 (SMB anonymous): password prompt does not prove anonymous access
        _ => {
            if positive_indicator_observed {
                NetworkRuleVerdict::ConfirmedFinding
            } else {
                NetworkRuleVerdict::ConfirmedCompliant
            }
        }
    }
}

/// Stage 6 end-of-phase artifact and routing state (`PhaseArtifacts` §5 & §22–§24).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Stage6ArtifactsState {
    /// Whether Phase 1 is blocked (e.g. network refused or shared/public).
    pub phase_blocked: bool,
    /// Whether a verified blocked-phase record with coverage reserves has been stored.
    pub blocked_record_verified: bool,
    /// Whether the Auditor has confirmed Phase 1 closure (`closure_status == CONFIRMED`).
    pub closure_confirmed: bool,
    /// Whether Phase 1 network coverage has been calculated (`coverage_status == READY`).
    pub coverage_ready: bool,
    /// Whether the Phase 1 intermediate report is stored and verified (`VERIFIED_STORED`).
    pub intermediate_report_verified: bool,
    /// Whether routing to Stage 7 Host Preparation is confirmed (`HOST_PREPARATION_CONFIRMED`).
    pub host_preparation_routed: bool,
    /// Whether a pending write or intermediate report write is `UNKNOWN`.
    pub pending_unknown: bool,
}

impl Stage6ArtifactsState {
    /// Confirms Phase 1 freeze and closure (`N10` §22).
    ///
    /// Idempotent if already confirmed; refuses if workers are running/stopping, state is `UNKNOWN`,
    /// integrity is not established, or data version is stale.
    ///
    /// # Errors
    /// Returns [`Stage6Error`] if any closure guard fails.
    pub fn confirm_closure(
        &mut self,
        actor: AuthorityContext,
        running_workers: u16,
        stop_pending_workers: u16,
        integrity_ok: bool,
        version_current: bool,
    ) -> Result<(), Stage6Error> {
        if self.pending_unknown {
            return Err(Stage6Error::ReconciliationRequired);
        }
        if !matches!(actor, AuthorityContext::Auditor { .. }) {
            return Err(Stage6Error::UnauthorizedActor);
        }
        if self.phase_blocked
            || running_workers > 0
            || stop_pending_workers > 0
            || !integrity_ok
            || !version_current
        {
            return Err(Stage6Error::ClosureGuardFailed);
        }
        self.closure_confirmed = true;
        Ok(())
    }

    /// Computes Phase 1 network coverage after closure confirmation (§23).
    ///
    /// # Errors
    /// Returns [`Stage6Error`] if closure is not confirmed or the coverage profile is unresolved.
    pub fn compute_coverage(&mut self, profile_resolved: bool) -> Result<(), Stage6Error> {
        if self.pending_unknown {
            return Err(Stage6Error::ReconciliationRequired);
        }
        if !self.closure_confirmed {
            return Err(Stage6Error::ArtifactChainOrderViolation);
        }
        if !profile_resolved {
            return Err(Stage6Error::CoverageProfileUnresolved);
        }
        self.coverage_ready = true;
        Ok(())
    }

    /// Marks the Phase 1 intermediate report as generated and verified on `Clé A` (§23).
    ///
    /// # Errors
    /// Returns [`Stage6Error`] if coverage is not ready or state is `UNKNOWN`.
    pub fn record_verified_intermediate_report(&mut self) -> Result<(), Stage6Error> {
        if self.pending_unknown {
            return Err(Stage6Error::ReconciliationRequired);
        }
        if !self.closure_confirmed || !self.coverage_ready {
            return Err(Stage6Error::ArtifactChainOrderViolation);
        }
        self.intermediate_report_verified = true;
        Ok(())
    }

    /// Resolves a blocked network phase via the degraded `HOST_ONLY` path with reserves (§24).
    ///
    /// # Errors
    /// Returns [`Stage6Error`] if the phase is not blocked or `host_only_policy_allowed` is false.
    pub fn authorize_degraded_host_only_path(
        &mut self,
        actor: AuthorityContext,
        host_only_policy_allowed: bool,
    ) -> Result<(), Stage6Error> {
        if self.pending_unknown {
            return Err(Stage6Error::ReconciliationRequired);
        }
        if !matches!(actor, AuthorityContext::Auditor { .. }) {
            return Err(Stage6Error::UnauthorizedActor);
        }
        if !self.phase_blocked || !host_only_policy_allowed {
            return Err(Stage6Error::HostOnlyPathNotAllowed);
        }
        self.blocked_record_verified = true;
        Ok(())
    }

    /// Routes from Stage 6 to Stage 7 Host Preparation (`RequestHostPreparation` §24).
    ///
    /// Requires either the full nominal artifact chain (`closure + coverage + report`) or
    /// a verified blocked-phase record under an approved `HOST_ONLY` policy.
    ///
    /// # Errors
    /// Returns [`Stage6Error`] if prerequisites are not met.
    pub fn request_host_preparation(
        &mut self,
        actor: AuthorityContext,
        running_workers: u16,
    ) -> Result<(), Stage6Error> {
        if self.pending_unknown || running_workers > 0 {
            return Err(Stage6Error::ReconciliationRequired);
        }
        if !matches!(actor, AuthorityContext::Auditor { .. }) {
            return Err(Stage6Error::UnauthorizedActor);
        }
        if self.phase_blocked {
            if !self.blocked_record_verified {
                return Err(Stage6Error::HostOnlyPathNotAllowed);
            }
        } else if !self.closure_confirmed
            || !self.coverage_ready
            || !self.intermediate_report_verified
        {
            return Err(Stage6Error::ArtifactChainOrderViolation);
        }
        self.host_preparation_routed = true;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aak_ports::{CredentialEpoch, NetDiscoveryOp, ScopeVersion};
    use core::mem::align_of;

    #[test]
    fn stage6_all_8192_launch_guard_combinations_match_boolean_oracle() {
        for mask in 0u16..(1u16 << 13) {
            let g = NetworkLaunchGuards {
                access_valid: (mask & (1 << 0)) != 0,
                key_present: (mask & (1 << 1)) != 0,
                integrity_ok: (mask & (1 << 2)) != 0,
                private_network: (mask & (1 << 3)) != 0,
                authorized_org: (mask & (1 << 4)) != 0,
                unambiguous_not_shared: (mask & (1 << 5)) != 0,
                scope_current: (mask & (1 << 6)) != 0,
                context_current: (mask & (1 << 7)) != 0,
                journal_confirmed: (mask & (1 << 8)) != 0,
                approval_current: (mask & (1 << 9)) != 0,
                budgets_defined: (mask & (1 << 10)) != 0,
                capability_available: (mask & (1 << 11)) != 0,
                no_unknown_write: (mask & (1 << 12)) != 0,
            };
            assert_eq!(g.all_satisfied(), mask == 0x1FFF);
        }
        assert!(NetDiscoveryOp::Net07PassiveBroadcastListen.is_passive());
        assert!(!NetDiscoveryOp::Net03SubnetSweep.is_passive());
    }

    #[test]
    fn stage6_auto_linking_and_nom_pc_v1_preserve_invariants() {
        assert_eq!(align_of::<NetworkAssetSoA>(), 64);
        assert_eq!(
            evaluate_auto_link(true, true, 1, false, true),
            AutoLinkDecision::AutoLinkedUniqueCandidate
        );
        // Missing hostname, missing HW ID, 0 or 2 candidates, contradiction, or incomparable sources -> review
        assert_eq!(
            evaluate_auto_link(false, true, 1, false, true),
            AutoLinkDecision::HumanPhysicalReviewRequired
        );
        assert_eq!(
            evaluate_auto_link(true, false, 1, false, true),
            AutoLinkDecision::HumanPhysicalReviewRequired
        );
        assert_eq!(
            evaluate_auto_link(true, true, 0, false, true),
            AutoLinkDecision::HumanPhysicalReviewRequired
        );
        assert_eq!(
            evaluate_auto_link(true, true, 2, false, true),
            AutoLinkDecision::HumanPhysicalReviewRequired
        );
        assert_eq!(
            evaluate_auto_link(true, true, 1, true, true),
            AutoLinkDecision::HumanPhysicalReviewRequired
        );
        assert_eq!(
            evaluate_auto_link(true, true, 1, false, false),
            AutoLinkDecision::HumanPhysicalReviewRequired
        );

        let mut soa = NetworkAssetSoA::new();
        let slot0 = soa
            .push_asset(AssetId([1; 16]), 0xAAAA, AssetLinkStatus::LinkedAuto)
            .unwrap();
        let slot1 = soa
            .push_asset(AssetId([2; 16]), 0xBBBB, AssetLinkStatus::LinkedPhysical)
            .unwrap();

        assert_eq!(
            soa.assign_nom_pc_v1(slot0, "   "),
            Err(Stage6Error::InvalidDisplayName)
        );
        assert!(soa.assign_nom_pc_v1(slot0, "PC-COMPTA-01").is_ok());
        // Idempotent on same asset (case-insensitive)
        assert!(soa.assign_nom_pc_v1(slot0, "  pc-compta-01 ").is_ok());
        // Duplicate on another asset refused
        assert_eq!(
            soa.assign_nom_pc_v1(slot1, "pc-compta-01"),
            Err(Stage6Error::DuplicateDisplayName)
        );
        // Renaming preserves asset_id, OS hostname hash, and count
        assert!(soa.assign_nom_pc_v1(slot0, "PC-DIRECTION-01").is_ok());
        assert_eq!(soa.asset_ids[slot0 as usize], AssetId([1; 16]));
        assert_eq!(soa.hostname_hashes[slot0 as usize], 0xAAAA);
        assert_eq!(soa.count, 2);
    }

    #[test]
    fn stage6_conservative_rules_closure_artifact_chain_and_host_only_path() {
        // R14 without announcement stays Unknown; with announcement produces finding
        assert_eq!(
            evaluate_conservative_network_rule(14, true, true, false),
            NetworkRuleVerdict::Unknown
        );
        assert_eq!(
            evaluate_conservative_network_rule(14, true, true, true),
            NetworkRuleVerdict::ConfirmedFinding
        );
        // R17 / R21 / R13 without local reference stay Unknown
        assert_eq!(
            evaluate_conservative_network_rule(17, true, false, true),
            NetworkRuleVerdict::Unknown
        );
        assert_eq!(
            evaluate_conservative_network_rule(21, true, false, false),
            NetworkRuleVerdict::Unknown
        );

        let auditor = AuthorityContext::Auditor {
            epoch: CredentialEpoch(1),
            scope_bound: ScopeVersion(1),
        };
        let mut art = Stage6ArtifactsState::default();
        // Freeze refused if running or stop_pending or unknown or integrity false or stale version
        assert_eq!(
            art.confirm_closure(auditor, 1, 0, true, true),
            Err(Stage6Error::ClosureGuardFailed)
        );
        assert_eq!(
            art.confirm_closure(auditor, 0, 1, true, true),
            Err(Stage6Error::ClosureGuardFailed)
        );
        assert_eq!(
            art.confirm_closure(auditor, 0, 0, false, true),
            Err(Stage6Error::ClosureGuardFailed)
        );
        assert_eq!(
            art.confirm_closure(auditor, 0, 0, true, false),
            Err(Stage6Error::ClosureGuardFailed)
        );
        // Report before coverage refused
        assert!(art.confirm_closure(auditor, 0, 0, true, true).is_ok());
        assert_eq!(
            art.record_verified_intermediate_report(),
            Err(Stage6Error::ArtifactChainOrderViolation)
        );
        assert_eq!(
            art.compute_coverage(false),
            Err(Stage6Error::CoverageProfileUnresolved)
        );
        assert!(art.compute_coverage(true).is_ok());
        assert!(art.record_verified_intermediate_report().is_ok());
        assert!(art.request_host_preparation(auditor, 0).is_ok());
        assert!(art.host_preparation_routed);

        // Blocked phase degraded HOST_ONLY path
        let mut blocked = Stage6ArtifactsState {
            phase_blocked: true,
            ..Default::default()
        };
        assert_eq!(
            blocked.request_host_preparation(auditor, 0),
            Err(Stage6Error::HostOnlyPathNotAllowed)
        );
        assert!(blocked
            .authorize_degraded_host_only_path(auditor, true)
            .is_ok());
        assert!(blocked.request_host_preparation(auditor, 0).is_ok());
    }

    #[test]
    fn stage6_nom_pc_v1_bounds_control_chars_and_soa_capacity_limit() {
        let mut soa = NetworkAssetSoA::default();
        assert_eq!(
            soa.assign_nom_pc_v1(0, "PC-01"),
            Err(Stage6Error::InvalidAssetSlot)
        );

        for i in 0..MAX_NETWORK_ASSETS {
            let slot = soa.push_asset(
                AssetId([i as u8; 16]),
                i as u64,
                AssetLinkStatus::LinkedAuto,
            );
            assert_eq!(slot, Some(i as u16));
        }
        assert_eq!(soa.count as usize, MAX_NETWORK_ASSETS);
        assert_eq!(
            soa.push_asset(AssetId([0xFF; 16]), 0xFFFF, AssetLinkStatus::ToIdentify),
            None
        );
        assert_eq!(
            soa.assign_nom_pc_v1(MAX_NETWORK_ASSETS as u16, "PC-OOB"),
            Err(Stage6Error::InvalidAssetSlot)
        );

        let exact_64 = "A".repeat(64);
        let over_64 = "A".repeat(65);
        assert!(soa.assign_nom_pc_v1(0, &exact_64).is_ok());
        assert_eq!(
            soa.assign_nom_pc_v1(0, &over_64),
            Err(Stage6Error::InvalidDisplayName)
        );
        for bad in ["PC\t01", "PC\n01", "PC\x0001", "PC\x7f01"] {
            assert_eq!(
                soa.assign_nom_pc_v1(0, bad),
                Err(Stage6Error::InvalidDisplayName)
            );
        }
    }

    #[test]
    fn stage6_unauthorized_actors_and_pending_unknown_block_all_transitions() {
        let director = AuthorityContext::Director {
            auth_revision: aak_ports::Revision(1),
        };
        let bootstrap = AuthorityContext::BootstrapOnboardingOnly;
        let auditor = AuthorityContext::Auditor {
            epoch: CredentialEpoch(1),
            scope_bound: ScopeVersion(1),
        };

        let mut art = Stage6ArtifactsState {
            phase_blocked: true,
            ..Default::default()
        };
        for actor in [director, bootstrap] {
            assert_eq!(
                art.confirm_closure(actor, 0, 0, true, true),
                Err(Stage6Error::UnauthorizedActor)
            );
            assert_eq!(
                art.authorize_degraded_host_only_path(actor, true),
                Err(Stage6Error::UnauthorizedActor)
            );
            assert_eq!(
                art.request_host_preparation(actor, 0),
                Err(Stage6Error::UnauthorizedActor)
            );
        }
        assert_eq!(
            art.authorize_degraded_host_only_path(auditor, false),
            Err(Stage6Error::HostOnlyPathNotAllowed)
        );

        art.pending_unknown = true;
        assert_eq!(
            art.confirm_closure(auditor, 0, 0, true, true),
            Err(Stage6Error::ReconciliationRequired)
        );
        assert_eq!(
            art.compute_coverage(true),
            Err(Stage6Error::ReconciliationRequired)
        );
        assert_eq!(
            art.record_verified_intermediate_report(),
            Err(Stage6Error::ReconciliationRequired)
        );
        assert_eq!(
            art.authorize_degraded_host_only_path(auditor, true),
            Err(Stage6Error::ReconciliationRequired)
        );
        assert_eq!(
            art.request_host_preparation(auditor, 0),
            Err(Stage6Error::ReconciliationRequired)
        );
    }

    #[test]
    fn stage6_conservative_rule_edges_and_artifact_order_guards() {
        assert_eq!(
            evaluate_conservative_network_rule(6, false, true, true),
            NetworkRuleVerdict::Unknown
        );
        assert_eq!(
            evaluate_conservative_network_rule(13, true, true, false),
            NetworkRuleVerdict::ConfirmedCompliant
        );
        assert_eq!(
            evaluate_conservative_network_rule(17, true, true, true),
            NetworkRuleVerdict::ConfirmedFinding
        );
        assert_eq!(
            evaluate_conservative_network_rule(6, true, false, false),
            NetworkRuleVerdict::ConfirmedCompliant
        );

        let auditor = AuthorityContext::Auditor {
            epoch: CredentialEpoch(1),
            scope_bound: ScopeVersion(1),
        };
        let mut art = Stage6ArtifactsState::default();
        assert_eq!(
            art.compute_coverage(true),
            Err(Stage6Error::ArtifactChainOrderViolation)
        );
        assert_eq!(
            art.authorize_degraded_host_only_path(auditor, true),
            Err(Stage6Error::HostOnlyPathNotAllowed)
        );
        assert_eq!(
            art.request_host_preparation(auditor, 1),
            Err(Stage6Error::ReconciliationRequired)
        );
        assert_eq!(
            art.request_host_preparation(auditor, 0),
            Err(Stage6Error::ArtifactChainOrderViolation)
        );
    }
}
