//! Target import, exclusion, observation, confirmation, and MAC conflicts.

use super::*;

impl MissionOrchestrator {
    /// Imports and validates the declared TOML target list (OD-25).
    ///
    /// The file is bounded, must be UTF-8, and every address must fall inside a declared `D03`
    /// CIDR. A network phase that already started refuses the import.
    ///
    /// # Errors
    /// Returns an error for an unauthorized actor, a wrong phase, an oversized file, or an
    /// invalid entry.
    pub(super) fn import_targets(
        &mut self,
        content: &[u8],
    ) -> Result<UiProjection, OrchestratorError> {
        self.auditor()?;
        if self.phase != MissionPhase::Network {
            return Err(OrchestratorError::Workflow("STAGE6_NOT_CURRENT_PHASE"));
        }
        if self.network_plan_approved {
            return Err(OrchestratorError::Workflow("NETWORK_PLAN_LOCKED"));
        }
        if self.network_soa.count > 0 {
            return Err(OrchestratorError::Workflow(
                "TARGET_LIST_NETWORK_ALREADY_STARTED",
            ));
        }
        let cidrs = self.stage5.declared_cidrs();
        if cidrs.is_empty() {
            return Err(OrchestratorError::Workflow("TARGET_LIST_NO_DECLARED_SCOPE"));
        }
        if content.is_empty() {
            return Err(OrchestratorError::Workflow("TARGET_LIST_EMPTY"));
        }
        if content.len() > aak_core::MAX_TARGET_FILE_BYTES {
            return Err(OrchestratorError::Workflow("TARGET_LIST_TOO_LARGE"));
        }
        std::str::from_utf8(content)
            .map_err(|_| OrchestratorError::Workflow("TARGET_LIST_NOT_UTF8"))?;
        let digest = aak_ports::sha256_digest(content);
        let copied = self.persist_import_copy(&digest, content)?;
        std::str::from_utf8(&copied)
            .map_err(|_| OrchestratorError::Workflow("TARGET_LIST_NOT_UTF8"))?;
        let list = aak_core::parse_target_list(
            std::str::from_utf8(&copied)
                .map_err(|_| OrchestratorError::Workflow("TARGET_LIST_NOT_UTF8"))?,
            &cidrs,
        )
        .map_err(|error| OrchestratorError::Workflow(error.code()))?;
        let declared_ports: usize = list.entries().iter().map(|entry| entry.ports.len()).sum();
        self.notices.push(format!(
            "Liste de cibles importée : {} actif(s), {} port(s) déclaré(s).",
            list.len(),
            declared_ports
        ));
        self.target_file_digest = Some(digest);
        self.targets = list;
        Ok(self.projection())
    }

    fn persist_import_copy(
        &self,
        digest: &[u8; 32],
        content: &[u8],
    ) -> Result<Vec<u8>, OrchestratorError> {
        let imports = self.config.key_a_dir.join("imports");
        match fs::symlink_metadata(&imports) {
            Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
                return Err(OrchestratorError::Workflow("TARGET_LIST_UNREADABLE"));
            }
            Ok(_) => {}
            Err(_) => {
                fs::create_dir_all(&imports)
                    .map_err(|_| OrchestratorError::Workflow("TARGET_LIST_UNREADABLE"))?;
            }
        }
        let imports = fs::canonicalize(&imports)
            .map_err(|_| OrchestratorError::Workflow("TARGET_LIST_UNREADABLE"))?;
        let path = imports.join(format!("{}.toml", aak_ports::hex_encode(digest)));
        if let Ok(metadata) = fs::symlink_metadata(&path) {
            if metadata.file_type().is_symlink() || !metadata.is_file() {
                return Err(OrchestratorError::Workflow("TARGET_LIST_UNREADABLE"));
            }
            let existing = fs::read(&path)
                .map_err(|_| OrchestratorError::Workflow("TARGET_LIST_UNREADABLE"))?;
            if existing != content {
                return Err(OrchestratorError::Workflow("TARGET_LIST_UNREADABLE"));
            }
            return Ok(existing);
        }
        let mut options = fs::OpenOptions::new();
        options.create_new(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options
            .open(&path)
            .map_err(|_| OrchestratorError::Workflow("TARGET_LIST_UNREADABLE"))?;
        use std::io::Write;
        file.write_all(content)
            .and_then(|()| file.sync_all())
            .map_err(|_| OrchestratorError::Workflow("TARGET_LIST_UNREADABLE"))?;
        drop(file);
        fs::read(&path).map_err(|_| OrchestratorError::Workflow("TARGET_LIST_UNREADABLE"))
    }
    /// Excludes addresses from the operational perimeter (`R19` `exclu`).
    ///
    /// An excluded asset keeps its evidence and its identifier; no control is executed against it.
    ///
    /// # Errors
    /// Returns an error outside the Network phase or for an address that was neither declared nor
    /// observed.
    pub(super) fn exclude_targets(
        &mut self,
        addresses: &[String],
    ) -> Result<UiProjection, OrchestratorError> {
        self.auditor()?;
        if self.phase != MissionPhase::Network {
            return Err(OrchestratorError::Workflow("STAGE6_NOT_CURRENT_PHASE"));
        }
        if self.network_plan_approved {
            return Err(OrchestratorError::Workflow("NETWORK_PLAN_LOCKED"));
        }
        if addresses.is_empty() {
            return Err(OrchestratorError::Workflow("TARGET_EXCLUDE_EMPTY"));
        }
        for raw in addresses {
            let ipv4 = raw
                .parse::<std::net::Ipv4Addr>()
                .map_err(|_| OrchestratorError::Workflow("TARGET_INVALID_ADDRESS"))?;
            let octets = ipv4.octets();
            let known = self.targets.contains(octets)
                || self.observed_peers.iter().any(|peer| peer.ipv4 == octets);
            if !known {
                return Err(OrchestratorError::Workflow("TARGET_NOT_OBSERVED"));
            }
            if !self.excluded_addresses.contains(&octets) {
                self.excluded_addresses.push(octets);
            }
        }
        self.notices.push(format!(
            "{} actif(s) exclu(s) du périmètre opérationnel ; aucune preuve supprimée.",
            addresses.len()
        ));
        Ok(self.projection())
    }
    /// Resolves a declared/observed MAC conflict.
    ///
    /// `adopt_observed = true` replaces the declared MAC with the observed one; `false` excludes
    /// the asset. There is no silent third option.
    ///
    /// # Errors
    /// Returns an error outside the Network phase, when the address is not a conflicting target,
    /// or when the conflict cannot be resolved.
    pub(super) fn resolve_mac_conflict(
        &mut self,
        address: &str,
        adopt_observed: bool,
    ) -> Result<UiProjection, OrchestratorError> {
        self.auditor()?;
        if self.phase != MissionPhase::Network {
            return Err(OrchestratorError::Workflow("STAGE6_NOT_CURRENT_PHASE"));
        }
        if self.network_plan_approved {
            return Err(OrchestratorError::Workflow("NETWORK_PLAN_LOCKED"));
        }
        let ipv4 = address
            .parse::<std::net::Ipv4Addr>()
            .map_err(|_| OrchestratorError::Workflow("TARGET_INVALID_ADDRESS"))?;
        let octets = ipv4.octets();
        let conflicting = aak_core::classify_targets(
            &self.targets,
            &self.observed_peers,
            &self.excluded_addresses,
        )
        .iter()
        .any(|row| row.ipv4 == octets && row.status == aak_core::TargetObservationStatus::Conflict);
        if !conflicting {
            return Err(OrchestratorError::Workflow("TARGET_NO_MAC_CONFLICT"));
        }
        if adopt_observed {
            let mac = self
                .observed_peers
                .iter()
                .find(|peer| peer.ipv4 == octets)
                .map(|peer| peer.mac)
                .ok_or(OrchestratorError::Workflow("TARGET_NOT_OBSERVED"))?;
            self.targets
                .set_mac(octets, mac)
                .map_err(|error| OrchestratorError::Workflow(error.code()))?;
            self.notices
                .push("Conflit MAC résolu : MAC observée adoptée.".into());
        } else {
            if !self.excluded_addresses.contains(&octets) {
                self.excluded_addresses.push(octets);
            }
            self.notices
                .push("Conflit MAC résolu : actif exclu du périmètre.".into());
        }
        Ok(self.projection())
    }
    /// Observes the local neighbour cache and records in-scope peers (`R19` input).
    ///
    /// Observation alone never adds a target: a peer stays `ToIdentify` until the auditor
    /// confirms it explicitly.
    ///
    /// # Errors
    /// Returns an error outside the Network phase, in simulated mode, or if the cache read fails.
    pub(super) fn observe_targets(&mut self) -> Result<UiProjection, OrchestratorError> {
        self.auditor()?;
        if self.phase != MissionPhase::Network {
            return Err(OrchestratorError::Workflow("STAGE6_NOT_CURRENT_PHASE"));
        }
        if self.config.network_mode != NetworkMode::Real {
            return Err(OrchestratorError::Workflow(
                "TARGET_OBSERVATION_REQUIRES_REAL",
            ));
        }
        if self.stage5.declared_cidrs().is_empty() {
            return Err(OrchestratorError::Workflow("TARGET_LIST_NO_DECLARED_SCOPE"));
        }
        let budget = ExecutionBudget {
            timeout_ms: 5_000,
            max_output_bytes: 65_536,
        };
        let peers = self.real_network.read_neighbors(budget)?;
        let cidrs = self.stage5.declared_cidrs();
        let previously_confirmed: Vec<[u8; 4]> = self
            .observed_peers
            .iter()
            .filter(|peer| peer.confirmed)
            .map(|peer| peer.ipv4)
            .collect();
        let mut observed: Vec<aak_core::ObservedPeer> = peers
            .into_iter()
            .filter(|peer| cidrs.iter().any(|cidr| cidr.contains(peer.ipv4)))
            .map(|peer| aak_core::ObservedPeer {
                ipv4: peer.ipv4,
                mac: peer.mac,
                confirmed: previously_confirmed.contains(&peer.ipv4),
            })
            .collect();
        observed.sort_by_key(|peer| peer.ipv4);
        observed.dedup_by_key(|peer| peer.ipv4);
        let count = observed.len();
        self.observed_peers = observed;
        self.notices.push(format!(
            "{count} voisin(s) observé(s) dans le périmètre ; aucun n'est inclus sans confirmation."
        ));
        Ok(self.projection())
    }
    /// Confirms observed neighbours as perimeter targets.
    ///
    /// # Errors
    /// Returns an error for an address that was not observed, was already declared, or exceeds
    /// the target bound.
    pub(super) fn confirm_targets(
        &mut self,
        addresses: &[String],
    ) -> Result<UiProjection, OrchestratorError> {
        self.auditor()?;
        if self.phase != MissionPhase::Network {
            return Err(OrchestratorError::Workflow("STAGE6_NOT_CURRENT_PHASE"));
        }
        if self.network_plan_approved {
            return Err(OrchestratorError::Workflow("NETWORK_PLAN_LOCKED"));
        }
        if addresses.is_empty() {
            return Err(OrchestratorError::Workflow("TARGET_CONFIRM_EMPTY"));
        }
        let mut added = 0_usize;
        for raw in addresses {
            let ipv4 = raw
                .parse::<std::net::Ipv4Addr>()
                .map_err(|_| OrchestratorError::Workflow("TARGET_INVALID_ADDRESS"))?;
            let octets = ipv4.octets();
            let index = self
                .observed_peers
                .iter()
                .position(|peer| peer.ipv4 == octets)
                .ok_or(OrchestratorError::Workflow("TARGET_NOT_OBSERVED"))?;
            let mac = self.observed_peers[index].mac;
            if !self.targets.contains(octets) {
                self.targets
                    .push(aak_core::TargetEntry {
                        label: ipv4.to_string(),
                        ipv4: octets,
                        mac: Some(mac),
                        ports: Vec::new(),
                        services: Vec::new(),
                        database_protocol: None,
                        expected_os: aak_core::ExpectedOs::Unknown,
                        source: aak_core::TargetSource::ObservedConfirmed,
                    })
                    .map_err(|error| OrchestratorError::Workflow(error.code()))?;
                added += 1;
            }
            self.observed_peers[index].confirmed = true;
        }
        self.notices.push(format!(
            "{added} cible(s) ajoutée(s) par confirmation explicite."
        ));
        Ok(self.projection())
    }
}
