//! Stage 7 / Phase 2 — Local host audit deterministic state machine and `HostCoverageSoA`
//! (`HST01` to `HST08`, `M01..M08`, `H01..H26`, and 27 actions including 6 `EC` `REM01..REM06`).
//!
//! Enforces invariants from `docs/AAK_Etape_7_Pseudocode_Complet_Faisabilite_Verification.md`:
//! - **Guard P1**: Host initial baseline collection (`M01..M08`) must be closed and persisted
//!   (`BaselineStatus::ClosedVerified`) before any corrective action (`EC`).
//! - **Guard P2**: Initial baseline findings (`unfavorable_mask`) are write-once and never overwritten
//!   by subsequent remediation attempts or rollbacks.
//! - **Guard P3**: Only the 6 `EC` actions (`REM01..REM06`) can execute via the remediation engine
//!   (the 15 `AM` are manual declarations and the 6 `HV1` are out-of-V1 recommendations), requiring
//!   all 14 admissibility guards and an independent post-execution readback verification.

use aak_ports::{
    AssetId, CapabilitySupport, DataQuality, DeterministicFinding, EcExecutionProfile,
    EcRemediationId, EvidenceOrigin, HostControlId,
};

/// Maximum number of included hosts tracked in `HostCoverageSoA` (`64` hosts).
pub const MAX_INCLUDED_HOSTS: usize = 64;

/// Bitmask covering all 26 host controls `H01..=H26` (`(1 << 26) - 1 = 0x03FF_FFFF`).
pub const ALL_26_HOST_CONTROLS_MASK: u32 = (1u32 << 26) - 1;

/// Permanent product non-goals excluded from host coverage (`H23/CVE`, OD-17).
pub const EXCLUDED_PRODUCT_CONTROLS_MASK: u32 = HostControlId::H23.bit();

/// Baseline collection status for a single host (`HostRun.baseline.status`).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum BaselineStatus {
    /// Initial collection is still open (`OPEN`).
    #[default]
    Open = 0,
    /// Initial collection is closed and durably persisted on `Clé A` (`CLOSED_VERIFIED` — Guard P1).
    ClosedVerified = 1,
}

/// Calculated host status at `HST08` (`HostRun.summary.post_status`).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum HostPostStatus {
    /// Status cannot be determined because the completeness profile (`O05`) is unresolved.
    #[default]
    Undetermined = 0,
    /// Host audit meets the completeness profile ("Complet" — does NOT mean all findings fixed).
    Complet = 1,
    /// Host audit has remaining uncollected or deferred items ("À terminer").
    ATerminer = 2,
}

/// Errors and guard refusals in Stage 7 (`HST01..HST08`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage7Error {
    /// Host slot index is out of bounds (`>= included_count`).
    InvalidHostSlot,
    /// Cannot mutate baseline once `BaselineStatus::ClosedVerified` (Guard P2 immutability).
    BaselineAlreadyClosedImmutable,
    /// Cannot close baseline while workers are running, writes are `UNKNOWN`, evidence is unpersisted,
    /// or any of the 8 modules `M01..M08` lacks an explicit disposition.
    BaselineCloseGuardFailed,
    /// `EC` execution refused because one of the 14 admissibility guards failed or mode is `AM`/`HV1`.
    EcAdmissibilityRefused,
    /// Host summary or transition blocked due to pending `UNKNOWN` writes or unresolved effects.
    UnknownWritesOrEffectsPending,
    /// The 64-host capacity is exhausted.
    HostCapacity,
    /// The same asset is already included in the mission.
    HostAlreadyIncluded,
    /// The display name is empty, exceeds 120 characters, or contains control/bidi characters.
    HostNameInvalid,
    /// Another host already has an open baseline.
    BaselineAlreadyOpen,
    /// The requested host is not the active baseline host.
    HostNotActive,
    /// The host session is not in the state required by the transition.
    InvalidHostState,
    /// The baseline is not open for this host.
    BaselineNotOpen,
    /// The baseline is not closed yet.
    BaselineNotClosed,
    /// A host would exceed the 26-control record span bound.
    RecordSpanOverflow,
    /// The coverage SoA and the session registry are not in lockstep.
    HostRegistryInconsistent,
}

/// Structure of Arrays (SoA) tracking baseline coverage, findings, and `EC` verification across
/// up to 64 included hosts (`2,560 bytes` = 40 cache lines, `#[repr(C, align(64))]`).
#[repr(C, align(64))]
#[derive(Clone, Copy, Debug)]
pub struct HostCoverageSoA {
    /// Included host asset identifiers (`16 B * 64 = 1024 B`).
    pub asset_ids: [AssetId; MAX_INCLUDED_HOSTS],
    /// Bit `0..=25` = `1` if `H01..H26` is applicable to host `i` (`4 B * 64 = 256 B`).
    pub applicable_mask: [u32; MAX_INCLUDED_HOSTS],
    /// Bit `0..=25` = `1` if `H01..H26` has sufficient evidence for a precise conclusion (`256 B`).
    pub covered_mask: [u32; MAX_INCLUDED_HOSTS],
    /// Bit `0..=25` = `1` if `H01..H26` was refused, failed, unknown, or collector absent (`256 B`).
    pub unknown_fail_mask: [u32; MAX_INCLUDED_HOSTS],
    /// Bit `0..=25` = `1` if baseline finding is unfavorable (immutable once baseline closed — P2) (`256 B`).
    pub unfavorable_mask: [u32; MAX_INCLUDED_HOSTS],
    /// Bit `0..=25` = `1` if evidence came from `EvidenceOrigin::Simulated` (`256 B`).
    pub origin_sim_mask: [u32; MAX_INCLUDED_HOSTS],
    /// Baseline status (`Open` vs `ClosedVerified`) per host (`64 B`).
    pub baseline_state: [BaselineStatus; MAX_INCLUDED_HOSTS],
    /// Bitmask (`0..=7` for `M01..M08`) of modules with an explicit disposition (`64 B`).
    pub modules_disposition_mask: [u8; MAX_INCLUDED_HOSTS],
    /// Bitmask (`0..=5` for `REM01..REM06`) of `EC` remediations verified by independent check (`64 B`).
    pub ec_verified_mask: [u8; MAX_INCLUDED_HOSTS],
    /// Number of included hosts registered in the scope (`0..=64`).
    pub included_count: u16,
    /// Explicit padding to keep total structure size an exact multiple of 64 bytes (`2,560 B`).
    pub pad: [u8; 62],
}

impl Default for HostCoverageSoA {
    fn default() -> Self {
        Self::new()
    }
}

impl HostCoverageSoA {
    /// Creates an empty `HostCoverageSoA`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            asset_ids: [AssetId([0; 16]); MAX_INCLUDED_HOSTS],
            applicable_mask: [0; MAX_INCLUDED_HOSTS],
            covered_mask: [0; MAX_INCLUDED_HOSTS],
            unknown_fail_mask: [0; MAX_INCLUDED_HOSTS],
            unfavorable_mask: [0; MAX_INCLUDED_HOSTS],
            origin_sim_mask: [0; MAX_INCLUDED_HOSTS],
            baseline_state: [BaselineStatus::Open; MAX_INCLUDED_HOSTS],
            modules_disposition_mask: [0; MAX_INCLUDED_HOSTS],
            ec_verified_mask: [0; MAX_INCLUDED_HOSTS],
            included_count: 0,
            pad: [0; 62],
        }
    }

    /// Registers an included host in the scope with all 26 controls applicable and uncovered by default.
    ///
    /// Invariant: An unaudited included host sets all 26 mask bits, but the Stage 8 denominator
    /// excludes permanent product non-goals (`H23`) via `EXCLUDED_PRODUCT_CONTROLS_MASK`.
    #[must_use]
    pub fn register_included_host(&mut self, asset_id: AssetId) -> Option<u16> {
        let idx = self.included_count as usize;
        if idx >= MAX_INCLUDED_HOSTS {
            return None;
        }
        self.asset_ids[idx] = asset_id;
        self.applicable_mask[idx] = ALL_26_HOST_CONTROLS_MASK;
        self.covered_mask[idx] = 0;
        self.unknown_fail_mask[idx] = ALL_26_HOST_CONTROLS_MASK;
        self.unfavorable_mask[idx] = 0;
        self.origin_sim_mask[idx] = 0;
        self.baseline_state[idx] = BaselineStatus::Open;
        self.modules_disposition_mask[idx] = 0;
        self.ec_verified_mask[idx] = 0;
        self.included_count += 1;
        Some(idx as u16)
    }

    /// Records the disposition (`COLLECTED`, `SKIPPED`, or `UNAVAILABLE`) of module `m_idx` (`0..=7`).
    ///
    /// # Errors
    /// Returns [`Stage7Error`] if `slot` is invalid or the baseline is already closed.
    pub fn mark_module_disposition(&mut self, slot: u16, m_idx: u8) -> Result<(), Stage7Error> {
        let idx = slot as usize;
        if idx >= self.included_count as usize {
            return Err(Stage7Error::InvalidHostSlot);
        }
        if self.baseline_state[idx] == BaselineStatus::ClosedVerified {
            return Err(Stage7Error::BaselineAlreadyClosedImmutable);
        }
        if m_idx >= 8 {
            return Err(Stage7Error::BaselineCloseGuardFailed);
        }
        self.modules_disposition_mask[idx] |= 1u8 << m_idx;
        Ok(())
    }

    /// Records a baseline control outcome (`H01..H26`) while the host baseline is `Open`.
    ///
    /// Enforces:
    /// - Guard P2: Refuses to overwrite baseline data once `BaselineStatus::ClosedVerified`.
    /// - `NotApplicableWithReason` removes the bit from `applicable_mask` (e.g. `H15` UAC on macOS).
    /// - Refusals, failures, unknowns, and missing collectors stay in `applicable_mask` and `unknown_fail_mask`.
    /// - Proven unfavorable findings set both `covered_mask` and `unfavorable_mask`!
    ///
    /// # Errors
    /// Returns [`Stage7Error`] if `slot` is invalid or the baseline is already closed.
    pub fn record_baseline_control(
        &mut self,
        slot: u16,
        control: HostControlId,
        support: CapabilitySupport,
        quality: DataQuality,
        origin: EvidenceOrigin,
        finding: DeterministicFinding,
    ) -> Result<(), Stage7Error> {
        let idx = slot as usize;
        if idx >= self.included_count as usize {
            return Err(Stage7Error::InvalidHostSlot);
        }
        if self.baseline_state[idx] == BaselineStatus::ClosedVerified {
            return Err(Stage7Error::BaselineAlreadyClosedImmutable);
        }
        let bit = control.bit();
        if matches!(origin, EvidenceOrigin::Simulated { .. }) {
            self.origin_sim_mask[idx] |= bit;
        }
        if matches!(support, CapabilitySupport::NotApplicableWithReason { .. }) {
            self.applicable_mask[idx] &= !bit;
            self.covered_mask[idx] &= !bit;
            self.unknown_fail_mask[idx] &= !bit;
            self.unfavorable_mask[idx] &= !bit;
            return Ok(());
        }
        self.applicable_mask[idx] |= bit;
        if matches!(
            support,
            CapabilitySupport::AvailableVerified
                | CapabilitySupport::ImplementedUntested
                | CapabilitySupport::SimulatedTestOnly
                | CapabilitySupport::Declared
        ) && quality != DataQuality::Unknown
            && finding.is_covered
        {
            self.covered_mask[idx] |= bit;
            self.unknown_fail_mask[idx] &= !bit;
            if finding.is_unfavorable {
                self.unfavorable_mask[idx] |= bit;
            } else {
                self.unfavorable_mask[idx] &= !bit;
            }
        } else {
            self.covered_mask[idx] &= !bit;
            self.unknown_fail_mask[idx] |= bit;
        }
        Ok(())
    }

    /// Closes and freezes the initial baseline collection of host `slot` (`HST04` — Guard P1 & P2).
    ///
    /// # Errors
    /// Returns [`Stage7Error::BaselineCloseGuardFailed`] if workers are active, writes are `UNKNOWN`,
    /// evidence is not persisted, or any of `M01..M08` lacks a disposition (`mask != 0xFF`).
    pub fn close_host_baseline(
        &mut self,
        slot: u16,
        running_workers: u16,
        has_unknown_write: bool,
        all_evidence_persisted: bool,
    ) -> Result<(), Stage7Error> {
        let idx = slot as usize;
        if idx >= self.included_count as usize {
            return Err(Stage7Error::InvalidHostSlot);
        }
        if running_workers > 0
            || has_unknown_write
            || !all_evidence_persisted
            || self.modules_disposition_mask[idx] != 0xFF
        {
            return Err(Stage7Error::BaselineCloseGuardFailed);
        }
        self.baseline_state[idx] = BaselineStatus::ClosedVerified;
        Ok(())
    }

    /// Records the outcome of an `EC` remediation attempt and its independent verification (`HST07`).
    ///
    /// Invariant (Guard P2): Never modifies `unfavorable_mask[slot]`, `applicable_mask[slot]`,
    /// or `covered_mask[slot]`. Sets `ec_verified_mask[slot]` only for `VerifiedSuccess` and
    /// clears it for `RolledBack`/`RollbackFailed`.
    ///
    /// # Errors
    /// Returns [`Stage7Error`] if `slot` is invalid or baseline is not closed (Guard P1).
    pub fn record_ec_verification_outcome(
        &mut self,
        slot: u16,
        remediation: EcRemediationId,
        outcome: RemediationLifecycleStatus,
    ) -> Result<(), Stage7Error> {
        let idx = slot as usize;
        if idx >= self.included_count as usize {
            return Err(Stage7Error::InvalidHostSlot);
        }
        if self.baseline_state[idx] != BaselineStatus::ClosedVerified {
            return Err(Stage7Error::EcAdmissibilityRefused);
        }
        match outcome {
            RemediationLifecycleStatus::VerifiedSuccess => {
                self.ec_verified_mask[idx] |= remediation.bit();
            }
            RemediationLifecycleStatus::RolledBack | RemediationLifecycleStatus::RollbackFailed => {
                self.ec_verified_mask[idx] &= !remediation.bit();
            }
            _ => {}
        }
        Ok(())
    }

    /// Returns `true` if any recorded host evidence across the mission used a `Simulated` double.
    #[must_use]
    pub fn contains_any_simulated_evidence(&self) -> bool {
        let n = self.included_count as usize;
        let mut acc = 0u32;
        for &mask in &self.origin_sim_mask[..n] {
            acc |= mask;
        }
        acc != 0
    }
}

/// Treatment mode of a catalogued remediation action (`EC` vs `AM` vs `HV1` — §15 & §17).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ActionMode {
    /// Executable under strict guards (`REM01` to `REM06` — 6 actions).
    EcExecutable = 1,
    /// Manual action declared by the auditor (`M1..M8` / `A1..A7` — 15 actions).
    AmManual = 2,
    /// Out-of-V1 recommendation only (6 actions).
    Hv1OutOfV1 = 3,
}

/// The 14 mandatory admissibility guards for executing an `EC` action (`HST06` §18 & §27.1).
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct EcAdmissibilityGuards {
    /// 1. Guard P1: Host initial baseline collection is closed (`BaselineStatus::ClosedVerified`).
    pub baseline_closed: bool,
    /// 2. Baseline close receipt and initial evidence are durably persisted on `Clé A`.
    pub baseline_persisted: bool,
    /// 3. All required pre-action evidence for this specific `REM01..06` is present and valid.
    pub required_evidence_present: bool,
    /// 4. Active unlocked `Auditor` session (Director role alone is rejected).
    pub auditor_session_valid: bool,
    /// 5. Host asset is included in the current authorized scope.
    pub asset_in_scope: bool,
    /// 6. Product and mission bundle integrity verified.
    pub integrity_verified: bool,
    /// 7. OS/build remediation adapter is delivered and qualified for this machine.
    pub adapter_qualified: bool,
    /// 8. Target setting is owned locally (not managed by AD/GPO/MDM).
    pub local_resource_owned: bool,
    /// 9. No conflict with central security policy.
    pub no_central_policy_conflict: bool,
    /// 10. Single-use approval matches exact actor, asset, action, adapter, and parameters.
    pub approval_exact_match: bool,
    /// 11. Single-use approval has not been consumed or invalidated (`AVAILABLE`).
    pub approval_unconsumed: bool,
    /// 12. Re-read pre-state digest under lock still matches `approval.before_state_digest`.
    pub before_state_unchanged: bool,
    /// 13. No conflicting worker or active resource reservation.
    pub workers_quiescent: bool,
    /// 14. Zero pending `UNKNOWN` writes or unresolved modification effects.
    pub no_unknown_write: bool,
}

impl EcAdmissibilityGuards {
    /// Evaluates whether an action of `mode` may be executed by the `EC` engine (§27.1).
    ///
    /// Invariant: `AmManual` and `Hv1OutOfV1` are never executable via the `EC` path even if all
    /// 14 boolean guards are `true`.
    #[must_use]
    pub const fn is_ec_executable(&self, mode: ActionMode) -> bool {
        matches!(mode, ActionMode::EcExecutable)
            && self.baseline_closed
            && self.baseline_persisted
            && self.required_evidence_present
            && self.auditor_session_valid
            && self.asset_in_scope
            && self.integrity_verified
            && self.adapter_qualified
            && self.local_resource_owned
            && self.no_central_policy_conflict
            && self.approval_exact_match
            && self.approval_unconsumed
            && self.before_state_unchanged
            && self.workers_quiescent
            && self.no_unknown_write
    }
}

impl EcAdmissibilityGuards {
    /// Evaluates admissibility under an explicit execution profile.
    ///
    /// `LabUnqualified` requires the thirteen observable guards and ignores
    /// `adapter_qualified`, which is false by construction in the laboratory. The exception is
    /// recorded by the caller in the action trace. `ProductionQualified` requires all fourteen.
    /// `Refused` never executes.
    #[must_use]
    pub const fn is_ec_executable_with_profile(
        &self,
        mode: ActionMode,
        profile: EcExecutionProfile,
    ) -> bool {
        if !matches!(mode, ActionMode::EcExecutable) {
            return false;
        }
        let observable = self.baseline_closed
            && self.baseline_persisted
            && self.required_evidence_present
            && self.auditor_session_valid
            && self.asset_in_scope
            && self.integrity_verified
            && self.local_resource_owned
            && self.no_central_policy_conflict
            && self.approval_exact_match
            && self.approval_unconsumed
            && self.before_state_unchanged
            && self.workers_quiescent
            && self.no_unknown_write;
        match profile {
            EcExecutionProfile::Refused => false,
            EcExecutionProfile::LabUnqualified => observable,
            EcExecutionProfile::ProductionQualified => observable && self.adapter_qualified,
        }
    }
}

/// Distinct technical and business statuses of a remediation or treatment decision (`P3` §19 & §27.1).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RemediationLifecycleStatus {
    /// Command returned exit 0, but independent verification has not confirmed the condition yet.
    CommandSucceededAwaitingVerification,
    /// Independent verification readback confirmed the target condition is now remediated (`SUCCESS_VERIFIED`).
    VerifiedSuccess,
    /// Independent check found the resource was already compliant before modification.
    AlreadyCompliantNoModification,
    /// Manual action declared by the auditor (`AM`), not yet verified by an independent probe.
    ManualDeclaredUnverified,
    /// Manual action subsequently verified by an independent probe (kept distinct from `EC`).
    ManualVerifiedDistinct,
    /// Rollback executed with explicit consent; does NOT count as a successful correction.
    RolledBack,
    /// Deferred by the auditor (finding remains open in the action plan).
    Deferred,
    /// Refused by the auditor (distinct from skipping a module; recorded in final report).
    Refused,
    /// Verification requires a manual reboot first ("à vérifier", never marked fixed).
    VerificationDeferredRebootRequired,
    /// Out-of-V1 (`HV1`) recommendation only (never executed).
    Hv1RecommendationOnly,
    /// Rollback command ran but the independent readback did not restore the pre-state.
    RollbackFailed,
}

impl From<RemediationLifecycleStatus> for u8 {
    /// Returns the persisted 1-based code used in snapshots.
    fn from(value: RemediationLifecycleStatus) -> Self {
        match value {
            RemediationLifecycleStatus::CommandSucceededAwaitingVerification => 1,
            RemediationLifecycleStatus::VerifiedSuccess => 2,
            RemediationLifecycleStatus::AlreadyCompliantNoModification => 3,
            RemediationLifecycleStatus::ManualDeclaredUnverified => 4,
            RemediationLifecycleStatus::ManualVerifiedDistinct => 5,
            RemediationLifecycleStatus::RolledBack => 6,
            RemediationLifecycleStatus::Deferred => 7,
            RemediationLifecycleStatus::Refused => 8,
            RemediationLifecycleStatus::VerificationDeferredRebootRequired => 9,
            RemediationLifecycleStatus::Hv1RecommendationOnly => 10,
            RemediationLifecycleStatus::RollbackFailed => 11,
        }
    }
}

impl TryFrom<u8> for RemediationLifecycleStatus {
    type Error = u8;

    fn try_from(code: u8) -> Result<Self, Self::Error> {
        match code {
            1 => Ok(RemediationLifecycleStatus::CommandSucceededAwaitingVerification),
            2 => Ok(RemediationLifecycleStatus::VerifiedSuccess),
            3 => Ok(RemediationLifecycleStatus::AlreadyCompliantNoModification),
            4 => Ok(RemediationLifecycleStatus::ManualDeclaredUnverified),
            5 => Ok(RemediationLifecycleStatus::ManualVerifiedDistinct),
            6 => Ok(RemediationLifecycleStatus::RolledBack),
            7 => Ok(RemediationLifecycleStatus::Deferred),
            8 => Ok(RemediationLifecycleStatus::Refused),
            9 => Ok(RemediationLifecycleStatus::VerificationDeferredRebootRequired),
            10 => Ok(RemediationLifecycleStatus::Hv1RecommendationOnly),
            11 => Ok(RemediationLifecycleStatus::RollbackFailed),
            other => Err(other),
        }
    }
}

/// Evaluates the post-remediation status from raw execution and independent verification (§18–§19).
#[must_use]
pub const fn classify_ec_verification(
    command_accepted: bool,
    independent_check_ran: bool,
    condition_now_satisfied: bool,
    reboot_required_before_check: bool,
) -> RemediationLifecycleStatus {
    if reboot_required_before_check {
        return RemediationLifecycleStatus::VerificationDeferredRebootRequired;
    }
    if independent_check_ran && condition_now_satisfied {
        return if command_accepted {
            RemediationLifecycleStatus::VerifiedSuccess
        } else {
            RemediationLifecycleStatus::AlreadyCompliantNoModification
        };
    }
    RemediationLifecycleStatus::CommandSucceededAwaitingVerification
}

/// Evaluates the host summary status at `HST08` (`evaluate_host_post_summary` §22 & §27.1).
///
/// Invariants:
/// - Blocked if `has_unknown_effects_or_writes` is `true`.
/// - If `completeness_profile_resolved` is `false`, returns `HostPostStatus::Undetermined`
///   (never fabricates `Complet` from screen navigation alone).
/// - `Complet` is governed by the profile (`baseline_closed && all_applicable_evaluated`),
///   NOT by whether all findings were remediated (`I20`).
///
/// # Errors
/// Returns [`Stage7Error::UnknownWritesOrEffectsPending`] if unknown writes/effects exist.
pub fn evaluate_host_post_summary(
    soa: &HostCoverageSoA,
    slot: u16,
    completeness_profile_resolved: bool,
    has_unknown_effects_or_writes: bool,
) -> Result<HostPostStatus, Stage7Error> {
    let idx = slot as usize;
    if idx >= soa.included_count as usize {
        return Err(Stage7Error::InvalidHostSlot);
    }
    if has_unknown_effects_or_writes {
        return Err(Stage7Error::UnknownWritesOrEffectsPending);
    }
    if !completeness_profile_resolved {
        return Ok(HostPostStatus::Undetermined);
    }
    if soa.baseline_state[idx] == BaselineStatus::ClosedVerified
        && soa.modules_disposition_mask[idx] == 0xFF
        && (soa.covered_mask[idx] & soa.applicable_mask[idx]) == soa.applicable_mask[idx]
    {
        Ok(HostPostStatus::Complet)
    } else {
        Ok(HostPostStatus::ATerminer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, size_of};

    #[test]
    fn stage7_host_coverage_soa_layout_and_49152_ec_admissibility_oracle() {
        assert_eq!(size_of::<HostCoverageSoA>(), 2_560);
        assert_eq!(align_of::<HostCoverageSoA>(), 64);

        let modes = [
            ActionMode::EcExecutable,
            ActionMode::AmManual,
            ActionMode::Hv1OutOfV1,
        ];
        for mask in 0u16..(1u16 << 14) {
            let g = EcAdmissibilityGuards {
                baseline_closed: (mask & (1 << 0)) != 0,
                baseline_persisted: (mask & (1 << 1)) != 0,
                required_evidence_present: (mask & (1 << 2)) != 0,
                auditor_session_valid: (mask & (1 << 3)) != 0,
                asset_in_scope: (mask & (1 << 4)) != 0,
                integrity_verified: (mask & (1 << 5)) != 0,
                adapter_qualified: (mask & (1 << 6)) != 0,
                local_resource_owned: (mask & (1 << 7)) != 0,
                no_central_policy_conflict: (mask & (1 << 8)) != 0,
                approval_exact_match: (mask & (1 << 9)) != 0,
                approval_unconsumed: (mask & (1 << 10)) != 0,
                before_state_unchanged: (mask & (1 << 11)) != 0,
                workers_quiescent: (mask & (1 << 12)) != 0,
                no_unknown_write: (mask & (1 << 13)) != 0,
            };
            for mode in modes {
                let expected = mode == ActionMode::EcExecutable && mask == 0x3FFF;
                assert_eq!(g.is_ec_executable(mode), expected);
            }
        }
    }

    #[test]
    fn declared_h26_is_covered_without_an_unfavorable_flag() {
        let mut soa = HostCoverageSoA::new();
        let slot = soa.register_included_host(AssetId([0x26; 16])).unwrap();
        soa.record_baseline_control(
            slot,
            HostControlId::H26,
            CapabilitySupport::Declared,
            DataQuality::Valid,
            EvidenceOrigin::Real,
            DeterministicFinding {
                finding_code: 126,
                is_covered: true,
                is_unfavorable: false,
                priority: None,
                requires_license_purchase: false,
            },
        )
        .expect("declared H26");
        assert_ne!(
            soa.covered_mask[slot as usize] & HostControlId::H26.bit(),
            0
        );
        assert_eq!(
            soa.unfavorable_mask[slot as usize] & HostControlId::H26.bit(),
            0
        );
    }

    #[test]
    fn stage7_p1_baseline_close_p2_immutability_and_p3_verification_axes() {
        let mut soa = HostCoverageSoA::new();
        let slot = soa.register_included_host(AssetId([0x10; 16])).unwrap();

        // Cannot record EC verification while baseline is Open (P1)
        assert_eq!(
            soa.record_ec_verification_outcome(
                slot,
                EcRemediationId::Rem01EnableFirewall,
                RemediationLifecycleStatus::VerifiedSuccess
            ),
            Err(Stage7Error::EcAdmissibilityRefused)
        );

        // Mark H15 UAC as NotApplicableWithReason (macOS) and record H05 as unfavorable
        assert!(soa
            .record_baseline_control(
                slot,
                HostControlId::H15,
                CapabilitySupport::NotApplicableWithReason { reason_code: 1 },
                DataQuality::Valid,
                EvidenceOrigin::Real,
                DeterministicFinding {
                    finding_code: 15,
                    is_covered: false,
                    is_unfavorable: false,
                    priority: None,
                    requires_license_purchase: false,
                },
            )
            .is_ok());

        for ctrl_idx in 0u8..26 {
            if ctrl_idx == HostControlId::H15 as u8 {
                continue;
            }
            let ctrl = match ctrl_idx {
                4 => HostControlId::H05,
                _ => HostControlId::H01,
            };
            // Mark bit directly via record_baseline_control for H05, and simulate full coverage
            if ctrl_idx == 4 {
                assert!(soa
                    .record_baseline_control(
                        slot,
                        ctrl,
                        CapabilitySupport::AvailableVerified,
                        DataQuality::Valid,
                        EvidenceOrigin::Real,
                        DeterministicFinding {
                            finding_code: 500,
                            is_covered: true,
                            is_unfavorable: true,
                            priority: None,
                            requires_license_purchase: false,
                        },
                    )
                    .is_ok());
            } else {
                let bit = 1u32 << ctrl_idx;
                soa.covered_mask[slot as usize] |= bit;
                soa.unknown_fail_mask[slot as usize] &= !bit;
            }
        }

        // Cannot close baseline until all 8 modules M01..M08 have disposition
        for m in 0..7 {
            assert!(soa.mark_module_disposition(slot, m).is_ok());
        }
        assert_eq!(
            soa.close_host_baseline(slot, 0, false, true),
            Err(Stage7Error::BaselineCloseGuardFailed)
        );
        assert!(soa.mark_module_disposition(slot, 7).is_ok());
        assert!(soa.close_host_baseline(slot, 0, false, true).is_ok());

        // Guard P2: Baseline is now immutable!
        assert_eq!(
            soa.record_baseline_control(
                slot,
                HostControlId::H05,
                CapabilitySupport::AvailableVerified,
                DataQuality::Valid,
                EvidenceOrigin::Real,
                DeterministicFinding {
                    finding_code: 500,
                    is_covered: true,
                    is_unfavorable: false,
                    priority: None,
                    requires_license_purchase: false,
                },
            ),
            Err(Stage7Error::BaselineAlreadyClosedImmutable)
        );

        // Guard P3: Command succeeded without independent verification does NOT set ec_verified_mask
        let status_unverified = classify_ec_verification(true, false, false, false);
        assert_eq!(
            status_unverified,
            RemediationLifecycleStatus::CommandSucceededAwaitingVerification
        );
        assert!(soa
            .record_ec_verification_outcome(
                slot,
                EcRemediationId::Rem01EnableFirewall,
                status_unverified
            )
            .is_ok());
        assert_eq!(soa.ec_verified_mask[slot as usize], 0);

        // Independent check confirms condition -> sets ec_verified_mask while keeping unfavorable_mask intact!
        let status_verified = classify_ec_verification(true, true, true, false);
        assert_eq!(status_verified, RemediationLifecycleStatus::VerifiedSuccess);
        assert!(soa
            .record_ec_verification_outcome(
                slot,
                EcRemediationId::Rem01EnableFirewall,
                status_verified
            )
            .is_ok());
        assert_eq!(
            soa.ec_verified_mask[slot as usize],
            EcRemediationId::Rem01EnableFirewall.bit()
        );
        assert_ne!(
            soa.unfavorable_mask[slot as usize] & HostControlId::H05.bit(),
            0
        );

        // Host summary requires resolved profile and no unknown effects
        assert_eq!(
            evaluate_host_post_summary(&soa, slot, false, false),
            Ok(HostPostStatus::Undetermined)
        );
        assert_eq!(
            evaluate_host_post_summary(&soa, slot, true, true),
            Err(Stage7Error::UnknownWritesOrEffectsPending)
        );
        assert_eq!(
            evaluate_host_post_summary(&soa, slot, true, false),
            Ok(HostPostStatus::Complet)
        );
    }

    #[test]
    fn stage7_capacity_limit_initial_masks_and_simulated_origin_detection() {
        let mut soa = HostCoverageSoA::default();
        assert!(!soa.contains_any_simulated_evidence());
        assert_eq!(
            soa.mark_module_disposition(0, 0),
            Err(Stage7Error::InvalidHostSlot)
        );

        for i in 0..MAX_INCLUDED_HOSTS {
            let slot = soa.register_included_host(AssetId([i as u8; 16]));
            assert_eq!(slot, Some(i as u16));
            assert_eq!(soa.applicable_mask[i], ALL_26_HOST_CONTROLS_MASK);
            assert_eq!(soa.covered_mask[i], 0);
            assert_eq!(soa.unknown_fail_mask[i], ALL_26_HOST_CONTROLS_MASK);
            assert_eq!(soa.unfavorable_mask[i], 0);
        }
        assert_eq!(soa.included_count as usize, MAX_INCLUDED_HOSTS);
        assert_eq!(soa.register_included_host(AssetId([0xFF; 16])), None);

        let finding = DeterministicFinding {
            finding_code: 1,
            is_covered: true,
            is_unfavorable: false,
            priority: None,
            requires_license_purchase: false,
        };
        assert!(soa
            .record_baseline_control(
                0,
                HostControlId::H01,
                CapabilitySupport::AvailableVerified,
                DataQuality::Valid,
                EvidenceOrigin::Real,
                finding,
            )
            .is_ok());
        assert!(!soa.contains_any_simulated_evidence());

        assert!(soa
            .record_baseline_control(
                63,
                HostControlId::H26,
                CapabilitySupport::AvailableVerified,
                DataQuality::Valid,
                EvidenceOrigin::Simulated {
                    hypothesis_id: aak_ports::HypothesisId("SIM-H26"),
                },
                finding,
            )
            .is_ok());
        assert!(soa.contains_any_simulated_evidence());
    }

    #[test]
    fn stage7_reboot_deferred_verification_and_incomplete_host_summary_a_terminer() {
        assert_eq!(
            classify_ec_verification(true, true, true, true),
            RemediationLifecycleStatus::VerificationDeferredRebootRequired
        );
        assert_eq!(
            classify_ec_verification(true, true, false, false),
            RemediationLifecycleStatus::CommandSucceededAwaitingVerification
        );

        let mut soa = HostCoverageSoA::new();
        let slot = soa.register_included_host(AssetId([0x22; 16])).unwrap();
        for m in 0..8 {
            assert!(soa.mark_module_disposition(slot, m).is_ok());
        }
        // Baseline close guard failures on workers, unknown writes, or unpersisted evidence
        assert_eq!(
            soa.close_host_baseline(slot, 1, false, true),
            Err(Stage7Error::BaselineCloseGuardFailed)
        );
        assert_eq!(
            soa.close_host_baseline(slot, 0, true, true),
            Err(Stage7Error::BaselineCloseGuardFailed)
        );
        assert_eq!(
            soa.close_host_baseline(slot, 0, false, false),
            Err(Stage7Error::BaselineCloseGuardFailed)
        );

        // Close baseline while H01..H26 remain uncovered -> summary is ATerminer
        assert!(soa.close_host_baseline(slot, 0, false, true).is_ok());
        assert_eq!(
            soa.mark_module_disposition(slot, 0),
            Err(Stage7Error::BaselineAlreadyClosedImmutable)
        );
        assert_eq!(
            evaluate_host_post_summary(&soa, slot, true, false),
            Ok(HostPostStatus::ATerminer)
        );
        assert_eq!(
            evaluate_host_post_summary(&soa, 99, true, false),
            Err(Stage7Error::InvalidHostSlot)
        );
    }

    #[test]
    fn remediation_status_codes_are_a_total_bijection() {
        for (code, status) in [
            (
                1,
                RemediationLifecycleStatus::CommandSucceededAwaitingVerification,
            ),
            (2, RemediationLifecycleStatus::VerifiedSuccess),
            (
                3,
                RemediationLifecycleStatus::AlreadyCompliantNoModification,
            ),
            (4, RemediationLifecycleStatus::ManualDeclaredUnverified),
            (5, RemediationLifecycleStatus::ManualVerifiedDistinct),
            (6, RemediationLifecycleStatus::RolledBack),
            (7, RemediationLifecycleStatus::Deferred),
            (8, RemediationLifecycleStatus::Refused),
            (
                9,
                RemediationLifecycleStatus::VerificationDeferredRebootRequired,
            ),
            (10, RemediationLifecycleStatus::Hv1RecommendationOnly),
            (11, RemediationLifecycleStatus::RollbackFailed),
        ] {
            assert_eq!(u8::from(status), code);
            assert_eq!(RemediationLifecycleStatus::try_from(code), Ok(status));
        }
        assert_eq!(RemediationLifecycleStatus::try_from(0), Err(0));
        assert_eq!(RemediationLifecycleStatus::try_from(12), Err(12));
    }
}
