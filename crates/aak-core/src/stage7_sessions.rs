//! R2 — Multi-host session registry.
//!
//! A mission may include up to 64 hosts, but only one host may have an open baseline at a
//! time. This module owns the per-host lifecycle and the compact record span into the flat
//! `ControlRecord` vector. Coverage masks remain in [`HostCoverageSoA`].

use aak_ports::AssetId;

use crate::stage7_hosts::{
    evaluate_host_post_summary, HostCoverageSoA, HostPostStatus, Stage7Error, MAX_INCLUDED_HOSTS,
};

/// Lifecycle state of one included host.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum HostSessionState {
    /// Host is in scope, no baseline started.
    #[default]
    Included = 0,
    /// Baseline collection is open; at most one host may be in this state.
    BaselineOpen = 1,
    /// Baseline is closed and immutable.
    BaselineClosed = 2,
    /// The eight modules are being reviewed and decided.
    ModulesOpen = 3,
    /// Host is closed for this mission.
    Closed = 4,
}

/// Cold per-host record, indexed by slot.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct HostSessionRecord {
    /// Included host asset.
    pub asset_id: AssetId,
    /// Slot in `HostCoverageSoA` and in the registry.
    pub slot: u16,
    /// Human-readable name used by the cockpit.
    pub display_name: String,
    /// Observed hostname.
    pub hostname: String,
    /// Observed hardware identifier.
    pub hardware_id: String,
    /// Whether hostname/hardware identity was explicitly verified.
    pub identity_verified: bool,
    /// Inclusion timestamp in UTC seconds.
    pub included_at_utc_s: u64,
    /// Closure timestamp in UTC seconds, when closed.
    pub closed_at_utc_s: Option<u64>,
    /// Last calculated host status. Meaningful only when the session is `Closed`; it is a
    /// derived cache, not a decision input. `Undetermined` maps to "À terminer — O05".
    pub status: HostPostStatus,
}

/// Per-host lifecycle and record spans.
#[derive(Clone, Debug)]
pub struct HostSessionRegistry {
    sessions: Vec<HostSessionRecord>,
    state: [HostSessionState; MAX_INCLUDED_HOSTS],
    record_start: [u16; MAX_INCLUDED_HOSTS],
    record_len: [u8; MAX_INCLUDED_HOSTS],
    review_mask: [u8; MAX_INCLUDED_HOSTS],
    active: Option<u16>,
}

impl Default for HostSessionRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl HostSessionRegistry {
    /// Creates an empty registry.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            sessions: Vec::new(),
            state: [HostSessionState::Included; MAX_INCLUDED_HOSTS],
            record_start: [0; MAX_INCLUDED_HOSTS],
            record_len: [0; MAX_INCLUDED_HOSTS],
            review_mask: [0; MAX_INCLUDED_HOSTS],
            active: None,
        }
    }

    /// Includes a host after identity confirmation.
    ///
    /// # Errors
    /// Returns [`Stage7Error::HostAlreadyIncluded`] for a duplicate asset,
    /// [`Stage7Error::HostCapacity`] after 64 hosts, or [`Stage7Error::HostNameInvalid`].
    pub fn include_host(
        &mut self,
        coverage: &mut HostCoverageSoA,
        asset_id: AssetId,
        display_name: &str,
        included_at_utc_s: u64,
    ) -> Result<u16, Stage7Error> {
        self.include_host_with_identity(
            coverage,
            asset_id,
            display_name,
            display_name,
            &aak_ports::hex_encode(&asset_id.0),
            included_at_utc_s,
            false,
        )
    }

    /// Includes a host with an explicit hostname/hardware identity.
    ///
    /// # Errors
    /// Same as [`Self::include_host`], plus duplicate identity pairs.
    #[allow(clippy::too_many_arguments)]
    pub fn include_host_with_identity(
        &mut self,
        coverage: &mut HostCoverageSoA,
        asset_id: AssetId,
        display_name: &str,
        hostname: &str,
        hardware_id: &str,
        included_at_utc_s: u64,
        identity_verified: bool,
    ) -> Result<u16, Stage7Error> {
        let name = display_name.trim();
        let hostname = hostname.trim();
        let hardware_id = hardware_id.trim();
        if hostname.is_empty()
            || hardware_id.is_empty()
            || hostname.chars().count() > 120
            || hardware_id.chars().count() > 128
            || hostname.chars().any(is_forbidden_name_char)
            || hardware_id.chars().any(is_forbidden_name_char)
        {
            return Err(Stage7Error::HostNameInvalid);
        }
        if name.is_empty() || name.chars().count() > 120 || name.chars().any(is_forbidden_name_char)
        {
            return Err(Stage7Error::HostNameInvalid);
        }
        if self.sessions.iter().any(|session| {
            session.asset_id == asset_id
                || (session.hostname.eq_ignore_ascii_case(hostname)
                    && session.hardware_id == hardware_id)
        }) {
            return Err(Stage7Error::HostAlreadyIncluded);
        }
        if self.sessions.len() >= MAX_INCLUDED_HOSTS {
            return Err(Stage7Error::HostCapacity);
        }
        self.validate_lockstep(coverage)?;
        let slot = coverage
            .register_included_host(asset_id)
            .ok_or(Stage7Error::HostCapacity)?;
        let index = slot as usize;
        debug_assert_eq!(index, self.sessions.len());
        self.sessions.push(HostSessionRecord {
            asset_id,
            slot,
            display_name: name.to_owned(),
            hostname: hostname.to_owned(),
            hardware_id: hardware_id.to_owned(),
            identity_verified,
            included_at_utc_s,
            closed_at_utc_s: None,
            status: HostPostStatus::Undetermined,
        });
        self.state[index] = HostSessionState::Included;
        self.record_start[index] = 0;
        self.record_len[index] = 0;
        self.review_mask[index] = 0;
        Ok(slot)
    }

    /// Opens the baseline for one host. No other host may be active.
    ///
    /// # Errors
    /// Returns [`Stage7Error::BaselineAlreadyOpen`] if another host is active, or
    /// [`Stage7Error::InvalidHostState`] if this host is not `Included`.
    pub fn open_baseline(&mut self, slot: u16) -> Result<(), Stage7Error> {
        let index = self.index(slot)?;
        if self.active.is_some() {
            return Err(Stage7Error::BaselineAlreadyOpen);
        }
        if self.state[index] != HostSessionState::Included {
            return Err(Stage7Error::InvalidHostState);
        }
        self.state[index] = HostSessionState::BaselineOpen;
        self.active = Some(slot);
        Ok(())
    }

    /// Closes and freezes the active baseline.
    ///
    /// # Errors
    /// Returns [`Stage7Error::HostNotActive`] if `slot` is not the active host,
    /// [`Stage7Error::BaselineNotOpen`] for a wrong state, or the coverage guard error.
    pub fn close_baseline(
        &mut self,
        coverage: &mut HostCoverageSoA,
        slot: u16,
        running_workers: u16,
        has_unknown_write: bool,
        all_evidence_persisted: bool,
    ) -> Result<(), Stage7Error> {
        let index = self.index(slot)?;
        if self.active != Some(slot) {
            return Err(Stage7Error::HostNotActive);
        }
        if self.state[index] != HostSessionState::BaselineOpen {
            return Err(Stage7Error::BaselineNotOpen);
        }
        self.validate_lockstep(coverage)?;
        if self.record_len[index] == 0 {
            return Err(Stage7Error::BaselineCloseGuardFailed);
        }
        coverage.close_host_baseline(
            slot,
            running_workers,
            has_unknown_write,
            all_evidence_persisted,
        )?;
        self.state[index] = HostSessionState::BaselineClosed;
        self.active = None;
        Ok(())
    }

    /// Moves a closed host to module review.
    ///
    /// # Errors
    /// Returns [`Stage7Error::BaselineNotClosed`] when the baseline is still open.
    pub fn begin_modules(&mut self, slot: u16) -> Result<(), Stage7Error> {
        let index = self.index(slot)?;
        if self.state[index] != HostSessionState::BaselineClosed {
            return Err(Stage7Error::BaselineNotClosed);
        }
        self.state[index] = HostSessionState::ModulesOpen;
        Ok(())
    }

    /// Calculates and stores the host status, then closes the host.
    ///
    /// # Errors
    /// Returns [`Stage7Error::InvalidHostState`] if modules are not open, or the summary error.
    pub fn finish_host(
        &mut self,
        coverage: &HostCoverageSoA,
        slot: u16,
        completeness_profile_resolved: bool,
        has_unknown_effects_or_writes: bool,
        closed_at_utc_s: u64,
    ) -> Result<HostPostStatus, Stage7Error> {
        let index = self.index(slot)?;
        if self.state[index] != HostSessionState::ModulesOpen {
            return Err(Stage7Error::InvalidHostState);
        }
        self.validate_lockstep(coverage)?;
        let status = evaluate_host_post_summary(
            coverage,
            slot,
            completeness_profile_resolved,
            has_unknown_effects_or_writes,
        )?;
        self.sessions[index].status = status;
        self.sessions[index].closed_at_utc_s = Some(closed_at_utc_s);
        self.state[index] = HostSessionState::Closed;
        Ok(status)
    }

    /// Records the flat-vector span of one control record for `slot`.
    ///
    /// The caller appends the record to the flat vector before calling this method. The host
    /// must be the active baseline and the start index must be contiguous with the previous
    /// record.
    ///
    /// # Errors
    /// Returns [`Stage7Error::RecordSpanOverflow`] after 26 controls,
    /// [`Stage7Error::HostNotActive`] for a non-active host,
    /// [`Stage7Error::BaselineNotOpen`] outside an open baseline,
    /// [`Stage7Error::HostRegistryInconsistent`] for a non-contiguous span, or
    /// [`Stage7Error::InvalidHostSlot`] for an unknown slot.
    pub fn note_control_record(
        &mut self,
        slot: u16,
        start_index: usize,
    ) -> Result<(), Stage7Error> {
        let index = self.index(slot)?;
        if self.active != Some(slot) {
            return Err(Stage7Error::HostNotActive);
        }
        if self.state[index] != HostSessionState::BaselineOpen {
            return Err(Stage7Error::BaselineNotOpen);
        }
        let start = u16::try_from(start_index).map_err(|_| Stage7Error::RecordSpanOverflow)?;
        if self.record_len[index] >= 26 {
            return Err(Stage7Error::RecordSpanOverflow);
        }
        if self.record_len[index] == 0 {
            self.record_start[index] = start;
        } else if usize::from(self.record_start[index]) + usize::from(self.record_len[index])
            != start_index
        {
            return Err(Stage7Error::HostRegistryInconsistent);
        }
        self.record_len[index] += 1;
        Ok(())
    }

    /// Restores one session from a validated snapshot.
    ///
    /// The caller restores sessions in slot order and calls [`Self::validate_lockstep`] after
    /// the coverage SoA and all sessions are loaded.
    ///
    /// # Errors
    /// Returns [`Stage7Error::HostRegistryInconsistent`] for a slot/span/timestamp mismatch,
    /// [`Stage7Error::RecordSpanOverflow`] above 26 records, or
    /// [`Stage7Error::BaselineAlreadyOpen`] for a second open baseline.
    pub fn restore_session(
        &mut self,
        record: HostSessionRecord,
        state: HostSessionState,
        start: u16,
        len: u8,
        records_len: usize,
    ) -> Result<(), Stage7Error> {
        let index = self.sessions.len();
        if record.slot as usize != index || index >= MAX_INCLUDED_HOSTS {
            return Err(Stage7Error::HostRegistryInconsistent);
        }
        if len > 26 {
            return Err(Stage7Error::RecordSpanOverflow);
        }
        if usize::from(start) + usize::from(len) > records_len {
            return Err(Stage7Error::HostRegistryInconsistent);
        }
        match (state, record.closed_at_utc_s) {
            (HostSessionState::Closed, Some(_)) => {}
            (HostSessionState::Closed, None) => return Err(Stage7Error::HostRegistryInconsistent),
            (_, Some(_)) => return Err(Stage7Error::HostRegistryInconsistent),
            (_, None) => {}
        }
        self.sessions.push(record);
        self.state[index] = state;
        self.record_start[index] = start;
        self.record_len[index] = len;
        Ok(())
    }

    /// Restores the active baseline slot after the sessions are loaded.
    ///
    /// # Errors
    /// Returns [`Stage7Error::InvalidHostSlot`] or [`Stage7Error::InvalidHostState`] when the
    /// slot is not an open baseline, and [`Stage7Error::BaselineAlreadyOpen`] if one is set.
    pub fn restore_active(&mut self, slot: u16) -> Result<(), Stage7Error> {
        let index = self.index(slot)?;
        if self.state[index] != HostSessionState::BaselineOpen {
            return Err(Stage7Error::InvalidHostState);
        }
        if self.active.is_some() {
            return Err(Stage7Error::BaselineAlreadyOpen);
        }
        self.active = Some(slot);
        Ok(())
    }

    /// Marks one module as reviewed for a host.
    ///
    /// # Errors
    /// Returns [`Stage7Error::InvalidHostSlot`] for an unknown slot,
    /// [`Stage7Error::InvalidHostState`] before the baseline is closed, or
    /// [`Stage7Error::InvalidHostState`] for a module outside `0..=7`.
    pub fn mark_module_reviewed(&mut self, slot: u16, module: u8) -> Result<(), Stage7Error> {
        let index = self.index(slot)?;
        if module > 7 {
            return Err(Stage7Error::InvalidHostState);
        }
        if !matches!(
            self.state[index],
            HostSessionState::BaselineClosed
                | HostSessionState::ModulesOpen
                | HostSessionState::Closed
        ) {
            return Err(Stage7Error::InvalidHostState);
        }
        self.review_mask[index] |= 1u8 << module;
        Ok(())
    }

    /// Marks the host identity as verified after local HST01 comparison.
    ///
    /// # Errors
    /// Returns [`Stage7Error::InvalidHostSlot`] for an unknown slot.
    pub fn mark_identity_verified(&mut self, slot: u16) -> Result<(), Stage7Error> {
        let index = self.index(slot)?;
        self.sessions[index].identity_verified = true;
        Ok(())
    }

    /// Returns the reviewed-module mask for a host.
    #[must_use]
    pub fn reviewed_modules(&self, slot: u16) -> Option<u8> {
        if (slot as usize) < self.sessions.len() {
            Some(self.review_mask[slot as usize])
        } else {
            None
        }
    }

    /// Restores a reviewed-module mask from a snapshot.
    ///
    /// # Errors
    /// Returns [`Stage7Error::InvalidHostSlot`] for an unknown slot.
    pub fn restore_review_mask(&mut self, slot: u16, mask: u8) -> Result<(), Stage7Error> {
        let index = self.index(slot)?;
        self.review_mask[index] = mask;
        Ok(())
    }

    /// Returns the active baseline host, if any.
    #[must_use]
    pub const fn active(&self) -> Option<u16> {
        self.active
    }

    /// Returns one host record.
    #[must_use]
    pub fn session(&self, slot: u16) -> Option<&HostSessionRecord> {
        self.sessions.get(slot as usize)
    }

    /// Returns all included hosts in slot order.
    #[must_use]
    pub fn sessions(&self) -> &[HostSessionRecord] {
        &self.sessions
    }

    /// Verifies that the coverage SoA and the registry describe the same hosts in the same slots.
    ///
    /// # Errors
    /// Returns [`Stage7Error::HostRegistryInconsistent`] on count, slot, or asset drift.
    pub fn validate_lockstep(&self, coverage: &HostCoverageSoA) -> Result<(), Stage7Error> {
        if coverage.included_count as usize != self.sessions.len() {
            return Err(Stage7Error::HostRegistryInconsistent);
        }
        for (index, session) in self.sessions.iter().enumerate() {
            if usize::from(session.slot) != index || coverage.asset_ids[index] != session.asset_id {
                return Err(Stage7Error::HostRegistryInconsistent);
            }
        }
        Ok(())
    }

    /// Returns the lifecycle state of one slot.
    #[must_use]
    pub fn state(&self, slot: u16) -> Option<HostSessionState> {
        if slot as usize >= self.sessions.len() {
            return None;
        }
        Some(self.state[slot as usize])
    }

    /// Returns the flat-record span `(start, len)` for one slot.
    #[must_use]
    pub fn record_span(&self, slot: u16) -> Option<(u16, u8)> {
        let index = slot as usize;
        if index >= self.sessions.len() {
            return None;
        }
        Some((self.record_start[index], self.record_len[index]))
    }

    fn index(&self, slot: u16) -> Result<usize, Stage7Error> {
        let index = slot as usize;
        if index >= self.sessions.len() {
            return Err(Stage7Error::InvalidHostSlot);
        }
        Ok(index)
    }
}

fn is_forbidden_name_char(value: char) -> bool {
    value.is_control()
        || matches!(value, '\u{2028}' | '\u{2029}')
        || ('\u{202A}'..='\u{202E}').contains(&value)
        || ('\u{2066}'..='\u{2069}').contains(&value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stage7_hosts::BaselineStatus;

    const ASSET_A: AssetId = AssetId([0x11; 16]);
    const ASSET_B: AssetId = AssetId([0x22; 16]);
    const ASSET_C: AssetId = AssetId([0x33; 16]);
    const ASSET_D: AssetId = AssetId([0x44; 16]);

    #[test]
    fn stage7_sessions_include_hosts_assigns_unique_slots() {
        let mut coverage = HostCoverageSoA::new();
        let mut registry = HostSessionRegistry::new();

        assert_eq!(
            registry.include_host(&mut coverage, ASSET_A, "Poste A", 10),
            Ok(0)
        );
        assert_eq!(
            registry.include_host(&mut coverage, ASSET_B, "Poste B", 20),
            Ok(1)
        );
        assert_eq!(
            registry.include_host(&mut coverage, ASSET_C, "Poste C", 30),
            Ok(2)
        );
        assert_eq!(registry.sessions().len(), 3);
        assert_eq!(registry.sessions()[1].display_name, "Poste B");
        assert_eq!(coverage.included_count, 3);
    }

    #[test]
    fn stage7_sessions_reject_duplicate_and_invalid_names() {
        let mut coverage = HostCoverageSoA::new();
        let mut registry = HostSessionRegistry::new();
        registry
            .include_host(&mut coverage, ASSET_A, "Poste A", 10)
            .expect("include");

        assert_eq!(
            registry.include_host(&mut coverage, ASSET_A, "Doublon", 20),
            Err(Stage7Error::HostAlreadyIncluded)
        );
        assert_eq!(
            registry.include_host(&mut coverage, ASSET_B, "   ", 20),
            Err(Stage7Error::HostNameInvalid)
        );
        assert_eq!(
            registry.include_host(&mut coverage, ASSET_B, &"x".repeat(121), 20),
            Err(Stage7Error::HostNameInvalid)
        );
        assert_eq!(
            registry.include_host(&mut coverage, ASSET_B, "Poste\nB", 20),
            Err(Stage7Error::HostNameInvalid)
        );
        assert_eq!(
            registry.include_host(&mut coverage, ASSET_B, "Poste\u{202E}B", 20),
            Err(Stage7Error::HostNameInvalid)
        );
    }

    #[test]
    fn stage7_sessions_only_one_baseline_is_active() {
        let mut coverage = HostCoverageSoA::new();
        let mut registry = HostSessionRegistry::new();
        registry
            .include_host(&mut coverage, ASSET_A, "Poste A", 10)
            .expect("include A");
        registry
            .include_host(&mut coverage, ASSET_B, "Poste B", 20)
            .expect("include B");

        registry.open_baseline(0).expect("open A");
        assert_eq!(registry.active(), Some(0));
        assert_eq!(
            registry.open_baseline(1),
            Err(Stage7Error::BaselineAlreadyOpen)
        );
        assert_eq!(registry.state(0), Some(HostSessionState::BaselineOpen));
    }

    #[test]
    fn stage7_sessions_close_baseline_freezes_state() {
        let mut coverage = HostCoverageSoA::new();
        let mut registry = HostSessionRegistry::new();
        registry
            .include_host(&mut coverage, ASSET_A, "Poste A", 10)
            .expect("include");
        registry.open_baseline(0).expect("open");
        registry.note_control_record(0, 0).expect("record");
        for module in 0..8u8 {
            coverage
                .mark_module_disposition(0, module)
                .expect("module disposition");
        }

        registry
            .close_baseline(&mut coverage, 0, 0, false, true)
            .expect("close");
        assert_eq!(registry.active(), None);
        assert_eq!(registry.state(0), Some(HostSessionState::BaselineClosed));
        assert_eq!(coverage.baseline_state[0], BaselineStatus::ClosedVerified);
        assert_eq!(
            registry.close_baseline(&mut coverage, 0, 0, false, true),
            Err(Stage7Error::HostNotActive)
        );
    }

    #[test]
    fn stage7_sessions_unresolved_profile_returns_undetermined() {
        let mut coverage = HostCoverageSoA::new();
        let mut registry = HostSessionRegistry::new();
        registry
            .include_host(&mut coverage, ASSET_A, "Poste A", 10)
            .expect("include");
        registry.open_baseline(0).expect("open");
        registry.note_control_record(0, 0).expect("record");
        for module in 0..8u8 {
            coverage
                .mark_module_disposition(0, module)
                .expect("module disposition");
        }
        registry
            .close_baseline(&mut coverage, 0, 0, false, true)
            .expect("close");
        registry.begin_modules(0).expect("modules");

        let status = registry
            .finish_host(&coverage, 0, false, false, 99)
            .expect("finish");
        assert_eq!(status, HostPostStatus::Undetermined);
        assert_eq!(registry.state(0), Some(HostSessionState::Closed));
        assert_eq!(registry.sessions()[0].closed_at_utc_s, Some(99));
    }

    #[test]
    fn stage7_sessions_record_span_is_bounded() {
        let mut coverage = HostCoverageSoA::new();
        let mut registry = HostSessionRegistry::new();
        registry
            .include_host(&mut coverage, ASSET_A, "Poste A", 10)
            .expect("include");
        registry.open_baseline(0).expect("open baseline");

        for index in 0..26 {
            registry.note_control_record(0, index).expect("record span");
        }
        assert_eq!(registry.record_span(0), Some((0, 26)));
        assert_eq!(
            registry.note_control_record(0, 26),
            Err(Stage7Error::RecordSpanOverflow)
        );
    }

    #[test]
    fn stage7_sessions_include_trims_name_and_accepts_120_characters() {
        let mut coverage = HostCoverageSoA::new();
        let mut registry = HostSessionRegistry::new();

        assert_eq!(
            registry.include_host(&mut coverage, ASSET_A, "  Poste A \t", 10),
            Ok(0)
        );
        assert_eq!(registry.sessions()[0].display_name, "Poste A");
        assert_eq!(registry.sessions()[0].included_at_utc_s, 10);

        let ascii_boundary = "x".repeat(120);
        assert_eq!(
            registry.include_host(&mut coverage, ASSET_B, ascii_boundary.as_str(), 20),
            Ok(1)
        );
        assert_eq!(registry.sessions()[1].display_name, ascii_boundary);

        // The bound counts characters, not bytes: 120 two-byte characters are accepted.
        let multibyte_boundary = "é".repeat(120);
        assert_eq!(
            registry.include_host(&mut coverage, ASSET_C, multibyte_boundary.as_str(), 30),
            Ok(2)
        );
        assert_eq!(registry.sessions()[2].display_name, multibyte_boundary);

        let over_boundary = "x".repeat(121);
        assert_eq!(
            registry.include_host(&mut coverage, ASSET_D, over_boundary.as_str(), 40),
            Err(Stage7Error::HostNameInvalid)
        );
        assert_eq!(registry.sessions().len(), 3);
        assert_eq!(coverage.included_count, 3);
        assert!(registry.session(3).is_none());
    }

    #[test]
    fn stage7_sessions_reject_duplicate_asset_after_several_hosts() {
        let mut coverage = HostCoverageSoA::new();
        let mut registry = HostSessionRegistry::new();
        for (asset, name, included_at) in [
            (ASSET_A, "Poste A", 10),
            (ASSET_B, "Poste B", 20),
            (ASSET_C, "Poste C", 30),
        ] {
            registry
                .include_host(&mut coverage, asset, name, included_at)
                .expect("include host");
        }

        assert_eq!(
            registry.include_host(&mut coverage, ASSET_B, "Poste B bis", 40),
            Err(Stage7Error::HostAlreadyIncluded)
        );
        assert_eq!(registry.sessions().len(), 3);
        assert_eq!(coverage.included_count, 3);

        // A rejected duplicate consumes neither a registry slot nor a coverage slot.
        assert_eq!(
            registry.include_host(&mut coverage, ASSET_D, "Poste D", 50),
            Ok(3)
        );
        assert_eq!(registry.sessions().len(), 4);
        assert_eq!(coverage.included_count, 4);

        for (slot, (session, asset)) in registry
            .sessions()
            .iter()
            .zip([ASSET_A, ASSET_B, ASSET_C, ASSET_D])
            .enumerate()
        {
            assert_eq!(session.asset_id, asset);
            assert_eq!(session.slot, slot as u16);
            assert_eq!(session.status, HostPostStatus::Undetermined);
            assert_eq!(session.closed_at_utc_s, None);
        }
        assert_eq!(registry.sessions()[1].display_name, "Poste B");
        assert_eq!(registry.sessions()[1].included_at_utc_s, 20);
    }

    #[test]
    fn stage7_sessions_include_rejects_inconsistent_registry_without_mutation() {
        let mut coverage = HostCoverageSoA::new();
        let pre_registered = coverage
            .register_included_host(ASSET_D)
            .expect("pre-register coverage");
        assert_eq!(pre_registered, 0);
        let mut registry = HostSessionRegistry::new();

        assert_eq!(
            registry.include_host(&mut coverage, ASSET_A, "Poste A", 10),
            Err(Stage7Error::HostRegistryInconsistent)
        );
        assert_eq!(coverage.included_count, 1);
        assert!(registry.sessions().is_empty());
    }

    #[test]
    fn stage7_sessions_identity_pair_is_unique() {
        let mut coverage = HostCoverageSoA::new();
        let mut registry = HostSessionRegistry::new();
        registry
            .include_host_with_identity(
                &mut coverage,
                ASSET_A,
                "Poste A",
                "poste-a",
                "hw-a",
                10,
                true,
            )
            .expect("first");
        assert_eq!(
            registry.include_host_with_identity(
                &mut coverage,
                ASSET_B,
                "Poste B",
                "POSTE-A",
                "hw-a",
                20,
                true,
            ),
            Err(Stage7Error::HostAlreadyIncluded)
        );
    }

    #[test]
    fn stage7_sessions_capacity_rejects_the_65th_host() {
        let mut coverage = HostCoverageSoA::new();
        let mut registry = HostSessionRegistry::new();

        for index in 0..MAX_INCLUDED_HOSTS {
            let name = format!("Poste {index}");
            let slot = registry
                .include_host(
                    &mut coverage,
                    AssetId([index as u8; 16]),
                    &name,
                    index as u64,
                )
                .expect("include within capacity");
            assert_eq!(slot, index as u16);
        }
        assert_eq!(registry.sessions().len(), MAX_INCLUDED_HOSTS);
        assert_eq!(coverage.included_count as usize, MAX_INCLUDED_HOSTS);
        assert_eq!(registry.session(63).expect("slot 63").slot, 63);

        assert_eq!(
            registry.include_host(&mut coverage, AssetId([0xFF; 16]), "Poste 65", 64),
            Err(Stage7Error::HostCapacity)
        );
        assert_eq!(registry.sessions().len(), MAX_INCLUDED_HOSTS);
        assert_eq!(coverage.included_count as usize, MAX_INCLUDED_HOSTS);

        // Duplicate detection precedes the capacity guard: an existing asset remains a duplicate
        // even when the registry is full.
        assert_eq!(
            registry.include_host(&mut coverage, AssetId([0x00; 16]), "Poste 0 bis", 65),
            Err(Stage7Error::HostAlreadyIncluded)
        );
    }

    #[test]
    fn stage7_sessions_state_tracks_the_host_lifecycle() {
        let mut coverage = HostCoverageSoA::new();
        let mut registry = HostSessionRegistry::new();
        registry
            .include_host(&mut coverage, ASSET_A, "Poste A", 10)
            .expect("include");
        assert_eq!(registry.state(0), Some(HostSessionState::Included));
        assert_eq!(registry.active(), None);

        registry.open_baseline(0).expect("open");
        assert_eq!(registry.state(0), Some(HostSessionState::BaselineOpen));
        assert_eq!(registry.active(), Some(0));
        registry.note_control_record(0, 0).expect("record");

        for module in 0..8u8 {
            coverage
                .mark_module_disposition(0, module)
                .expect("module disposition");
        }
        registry
            .close_baseline(&mut coverage, 0, 0, false, true)
            .expect("close");
        assert_eq!(registry.state(0), Some(HostSessionState::BaselineClosed));
        assert_eq!(registry.active(), None);

        registry.begin_modules(0).expect("modules");
        assert_eq!(registry.state(0), Some(HostSessionState::ModulesOpen));

        registry
            .finish_host(&coverage, 0, false, false, 99)
            .expect("finish");
        assert_eq!(registry.state(0), Some(HostSessionState::Closed));
        assert_eq!(registry.active(), None);
        assert_eq!(registry.sessions()[0].status, HostPostStatus::Undetermined);
        assert_eq!(registry.sessions()[0].closed_at_utc_s, Some(99));
    }

    #[test]
    fn stage7_sessions_reject_out_of_order_transitions() {
        let mut coverage = HostCoverageSoA::new();
        let mut registry = HostSessionRegistry::new();
        registry
            .include_host(&mut coverage, ASSET_A, "Poste A", 10)
            .expect("include");

        assert_eq!(
            registry.begin_modules(0),
            Err(Stage7Error::BaselineNotClosed)
        );
        assert_eq!(
            registry.finish_host(&coverage, 0, true, false, 50),
            Err(Stage7Error::InvalidHostState)
        );
        assert_eq!(registry.state(0), Some(HostSessionState::Included));
        assert_eq!(registry.sessions()[0].closed_at_utc_s, None);

        registry.open_baseline(0).expect("open");
        assert_eq!(
            registry.begin_modules(0),
            Err(Stage7Error::BaselineNotClosed)
        );
        assert_eq!(
            registry.finish_host(&coverage, 0, true, false, 51),
            Err(Stage7Error::InvalidHostState)
        );
        assert_eq!(registry.state(0), Some(HostSessionState::BaselineOpen));

        registry.note_control_record(0, 0).expect("record");
        for module in 0..8u8 {
            coverage
                .mark_module_disposition(0, module)
                .expect("module disposition");
        }
        registry
            .close_baseline(&mut coverage, 0, 0, false, true)
            .expect("close");
        assert_eq!(
            registry.finish_host(&coverage, 0, true, false, 52),
            Err(Stage7Error::InvalidHostState)
        );
        assert_eq!(registry.sessions()[0].closed_at_utc_s, None);
        assert_eq!(registry.state(0), Some(HostSessionState::BaselineClosed));

        assert_eq!(registry.begin_modules(0), Ok(()));
        assert_eq!(
            registry.begin_modules(0),
            Err(Stage7Error::BaselineNotClosed)
        );
        assert_eq!(
            registry.open_baseline(0),
            Err(Stage7Error::InvalidHostState)
        );
        assert_eq!(registry.active(), None);
    }

    #[test]
    fn stage7_sessions_close_baseline_guard_failure_keeps_host_active() {
        let mut coverage = HostCoverageSoA::new();
        let mut registry = HostSessionRegistry::new();
        registry
            .include_host(&mut coverage, ASSET_A, "Poste A", 10)
            .expect("include");
        registry.open_baseline(0).expect("open");
        for module in 0..7u8 {
            coverage
                .mark_module_disposition(0, module)
                .expect("module disposition");
        }

        assert_eq!(
            registry.close_baseline(&mut coverage, 0, 0, false, true),
            Err(Stage7Error::BaselineCloseGuardFailed)
        );
        assert_eq!(registry.active(), Some(0));
        assert_eq!(registry.state(0), Some(HostSessionState::BaselineOpen));
        assert_eq!(coverage.baseline_state[0], BaselineStatus::Open);

        coverage
            .mark_module_disposition(0, 7)
            .expect("last module disposition");
        assert_eq!(
            registry.close_baseline(&mut coverage, 0, 1, false, true),
            Err(Stage7Error::BaselineCloseGuardFailed)
        );
        assert_eq!(registry.active(), Some(0));
        assert_eq!(registry.state(0), Some(HostSessionState::BaselineOpen));

        registry.note_control_record(0, 0).expect("record");
        registry
            .close_baseline(&mut coverage, 0, 0, false, true)
            .expect("close once guards pass");
        assert_eq!(registry.active(), None);
        assert_eq!(registry.state(0), Some(HostSessionState::BaselineClosed));
        assert_eq!(coverage.baseline_state[0], BaselineStatus::ClosedVerified);
    }

    #[test]
    fn stage7_sessions_record_span_tracks_each_host_start() {
        let mut coverage = HostCoverageSoA::new();
        let mut registry = HostSessionRegistry::new();
        registry
            .include_host(&mut coverage, ASSET_A, "Poste A", 10)
            .expect("include A");
        registry
            .include_host(&mut coverage, ASSET_B, "Poste B", 20)
            .expect("include B");

        registry.open_baseline(0).expect("open A");
        registry.note_control_record(0, 5).expect("first record A");
        registry.note_control_record(0, 6).expect("second record A");
        for module in 0..8u8 {
            coverage
                .mark_module_disposition(0, module)
                .expect("module disposition");
        }
        registry
            .close_baseline(&mut coverage, 0, 0, false, true)
            .expect("close A");
        registry.open_baseline(1).expect("open B");
        registry.note_control_record(1, 7).expect("first record B");
        assert_eq!(registry.record_span(0), Some((5, 2)));
        assert_eq!(registry.record_span(1), Some((7, 1)));

        // Later records never move a host's start, and hosts never share a span.
        registry.note_control_record(1, 8).expect("second record B");
        assert_eq!(registry.record_span(0), Some((5, 2)));
        assert_eq!(registry.record_span(1), Some((7, 2)));
    }

    #[test]
    fn stage7_sessions_record_span_rejects_start_above_u16() {
        let mut coverage = HostCoverageSoA::new();
        let mut registry = HostSessionRegistry::new();
        registry
            .include_host(&mut coverage, ASSET_A, "Poste A", 10)
            .expect("include");
        registry.open_baseline(0).expect("open baseline");

        assert_eq!(
            registry.note_control_record(0, usize::from(u16::MAX) + 1),
            Err(Stage7Error::RecordSpanOverflow)
        );
        assert_eq!(registry.record_span(0), Some((0, 0)));
    }

    #[test]
    fn stage7_sessions_validate_lockstep_detects_asset_drift() {
        let mut coverage = HostCoverageSoA::new();
        let mut registry = HostSessionRegistry::new();
        registry
            .include_host(&mut coverage, ASSET_A, "Poste A", 10)
            .expect("include");
        registry.open_baseline(0).expect("open baseline");

        coverage.asset_ids[0] = ASSET_B;
        assert_eq!(
            registry.validate_lockstep(&coverage),
            Err(Stage7Error::HostRegistryInconsistent)
        );
        assert_eq!(
            registry.close_baseline(&mut coverage, 0, 0, false, true),
            Err(Stage7Error::HostRegistryInconsistent)
        );
        assert_eq!(registry.active(), Some(0));
        assert_eq!(registry.state(0), Some(HostSessionState::BaselineOpen));
    }

    #[test]
    fn stage7_sessions_note_requires_active_open_and_contiguous_span() {
        let mut coverage = HostCoverageSoA::new();
        let mut registry = HostSessionRegistry::new();
        registry
            .include_host(&mut coverage, ASSET_A, "Poste A", 10)
            .expect("include");

        assert_eq!(
            registry.note_control_record(0, 0),
            Err(Stage7Error::HostNotActive)
        );
        registry.open_baseline(0).expect("open baseline");
        registry.note_control_record(0, 0).expect("first record");
        assert_eq!(
            registry.note_control_record(0, 2),
            Err(Stage7Error::HostRegistryInconsistent)
        );
        assert_eq!(registry.record_span(0), Some((0, 1)));
    }

    #[test]
    fn stage7_sessions_restore_closed_session_and_span() {
        let mut coverage = HostCoverageSoA::new();
        coverage
            .register_included_host(ASSET_A)
            .expect("coverage slot");
        let mut registry = HostSessionRegistry::new();
        let record = HostSessionRecord {
            asset_id: ASSET_A,
            slot: 0,
            display_name: "Poste A".to_owned(),
            hostname: "poste-a".to_owned(),
            hardware_id: "hw-a".to_owned(),
            identity_verified: true,
            included_at_utc_s: 10,
            closed_at_utc_s: Some(20),
            status: HostPostStatus::Undetermined,
        };

        registry
            .restore_session(record, HostSessionState::Closed, 0, 3, 10)
            .expect("restore");
        assert_eq!(registry.state(0), Some(HostSessionState::Closed));
        assert_eq!(registry.record_span(0), Some((0, 3)));
        assert_eq!(registry.sessions()[0].closed_at_utc_s, Some(20));
        registry.validate_lockstep(&coverage).expect("lockstep");
    }

    #[test]
    fn stage7_sessions_restore_open_baseline_requires_active() {
        let mut coverage = HostCoverageSoA::new();
        coverage.register_included_host(ASSET_A).expect("A");
        coverage.register_included_host(ASSET_B).expect("B");
        let mut registry = HostSessionRegistry::new();
        for (slot, asset) in [(0u16, ASSET_A), (1u16, ASSET_B)] {
            let record = HostSessionRecord {
                asset_id: asset,
                slot,
                display_name: format!("Poste {slot}"),
                hostname: format!("poste-{slot}"),
                hardware_id: format!("hw-{slot}"),
                identity_verified: true,
                included_at_utc_s: 10,
                closed_at_utc_s: None,
                status: HostPostStatus::Undetermined,
            };
            let state = if slot == 1 {
                HostSessionState::BaselineOpen
            } else {
                HostSessionState::Included
            };
            registry
                .restore_session(record, state, 0, 0, 0)
                .expect("restore");
        }
        assert_eq!(registry.active(), None);
        registry.restore_active(1).expect("active");
        assert_eq!(registry.active(), Some(1));
        registry.validate_lockstep(&coverage).expect("lockstep");
    }

    #[test]
    fn stage7_sessions_restore_rejects_incoherent_snapshot() {
        let mut coverage = HostCoverageSoA::new();
        coverage.register_included_host(ASSET_A).expect("A");
        let mut registry = HostSessionRegistry::new();
        let base = HostSessionRecord {
            asset_id: ASSET_A,
            slot: 0,
            display_name: "Poste A".to_owned(),
            hostname: "poste-a".to_owned(),
            hardware_id: "hw-a".to_owned(),
            identity_verified: true,
            included_at_utc_s: 10,
            closed_at_utc_s: None,
            status: HostPostStatus::Undetermined,
        };
        assert_eq!(
            registry.restore_session(base.clone(), HostSessionState::Closed, 0, 0, 0),
            Err(Stage7Error::HostRegistryInconsistent)
        );
        assert_eq!(
            registry.restore_session(base.clone(), HostSessionState::Included, 0, 27, 27),
            Err(Stage7Error::RecordSpanOverflow)
        );
        assert_eq!(
            registry.restore_session(base, HostSessionState::Included, 20, 10, 25),
            Err(Stage7Error::HostRegistryInconsistent)
        );
    }

    #[test]
    fn stage7_sessions_queries_return_none_for_unknown_slots() {
        let mut coverage = HostCoverageSoA::new();
        let mut registry = HostSessionRegistry::new();
        assert_eq!(registry.state(0), None);
        assert_eq!(registry.record_span(0), None);
        assert!(registry.session(0).is_none());
        assert!(registry.sessions().is_empty());

        registry
            .include_host(&mut coverage, ASSET_A, "Poste A", 10)
            .expect("include");
        assert_eq!(registry.state(1), None);
        assert_eq!(registry.record_span(1), None);
        assert!(registry.session(1).is_none());
        assert_eq!(registry.state(u16::MAX), None);
        assert_eq!(registry.record_span(u16::MAX), None);
    }

    #[test]
    fn stage7_sessions_mutations_reject_unknown_slots() {
        let mut coverage = HostCoverageSoA::new();
        let mut registry = HostSessionRegistry::new();

        assert_eq!(registry.open_baseline(0), Err(Stage7Error::InvalidHostSlot));
        assert_eq!(
            registry.close_baseline(&mut coverage, 0, 0, false, true),
            Err(Stage7Error::InvalidHostSlot)
        );
        assert_eq!(registry.begin_modules(0), Err(Stage7Error::InvalidHostSlot));
        assert_eq!(
            registry.finish_host(&coverage, 0, true, false, 10),
            Err(Stage7Error::InvalidHostSlot)
        );
        assert_eq!(
            registry.note_control_record(0, 0),
            Err(Stage7Error::InvalidHostSlot)
        );
        assert_eq!(coverage.included_count, 0);

        registry
            .include_host(&mut coverage, ASSET_A, "Poste A", 10)
            .expect("include");
        assert_eq!(registry.open_baseline(1), Err(Stage7Error::InvalidHostSlot));
        assert_eq!(registry.begin_modules(1), Err(Stage7Error::InvalidHostSlot));
        assert_eq!(
            registry.finish_host(&coverage, 1, true, false, 10),
            Err(Stage7Error::InvalidHostSlot)
        );
        assert_eq!(
            registry.note_control_record(1, 0),
            Err(Stage7Error::InvalidHostSlot)
        );
        assert_eq!(registry.active(), None);
    }

    #[test]
    fn stage7_sessions_finish_host_unknown_effects_keep_host_open() {
        let mut coverage = HostCoverageSoA::new();
        let mut registry = HostSessionRegistry::new();
        registry
            .include_host(&mut coverage, ASSET_A, "Poste A", 10)
            .expect("include");
        registry.open_baseline(0).expect("open");
        registry.note_control_record(0, 0).expect("record");
        for module in 0..8u8 {
            coverage
                .mark_module_disposition(0, module)
                .expect("module disposition");
        }
        registry
            .close_baseline(&mut coverage, 0, 0, false, true)
            .expect("close");
        registry.begin_modules(0).expect("modules");

        assert_eq!(
            registry.finish_host(&coverage, 0, true, true, 50),
            Err(Stage7Error::UnknownWritesOrEffectsPending)
        );
        assert_eq!(registry.state(0), Some(HostSessionState::ModulesOpen));
        assert_eq!(registry.sessions()[0].status, HostPostStatus::Undetermined);
        assert_eq!(registry.sessions()[0].closed_at_utc_s, None);

        // Once the unknown effects are resolved the host can be finished normally.
        let status = registry
            .finish_host(&coverage, 0, true, false, 77)
            .expect("finish after effects resolved");
        assert_eq!(status, HostPostStatus::ATerminer);
        assert_eq!(registry.sessions()[0].status, HostPostStatus::ATerminer);
        assert_eq!(registry.sessions()[0].closed_at_utc_s, Some(77));
        assert_eq!(registry.state(0), Some(HostSessionState::Closed));
    }

    #[test]
    fn stage7_sessions_finish_host_persists_complet_status() {
        let mut coverage = HostCoverageSoA::new();
        let mut registry = HostSessionRegistry::new();
        registry
            .include_host(&mut coverage, ASSET_A, "Poste A", 10)
            .expect("include");
        registry.open_baseline(0).expect("open");
        for module in 0..8u8 {
            coverage
                .mark_module_disposition(0, module)
                .expect("module disposition");
        }
        coverage.covered_mask[0] = coverage.applicable_mask[0];
        registry.note_control_record(0, 0).expect("record");
        registry
            .close_baseline(&mut coverage, 0, 0, false, true)
            .expect("close");
        registry.begin_modules(0).expect("modules");

        let status = registry
            .finish_host(&coverage, 0, true, false, 99)
            .expect("finish complet");
        assert_eq!(status, HostPostStatus::Complet);
        assert_eq!(registry.sessions()[0].status, HostPostStatus::Complet);
        assert_eq!(registry.sessions()[0].closed_at_utc_s, Some(99));
        assert_eq!(registry.state(0), Some(HostSessionState::Closed));

        // A host is closed once: retrying cannot overwrite the persisted status or timestamp.
        assert_eq!(
            registry.finish_host(&coverage, 0, true, false, 111),
            Err(Stage7Error::InvalidHostState)
        );
        assert_eq!(registry.sessions()[0].status, HostPostStatus::Complet);
        assert_eq!(registry.sessions()[0].closed_at_utc_s, Some(99));
    }
}
