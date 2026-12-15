//! R3 — parc editing and reconciliation commands.

use super::*;

impl MissionOrchestrator {
    fn parc_editable(&self) -> Result<(), OrchestratorError> {
        self.auditor()?;
        if !matches!(self.phase, MissionPhase::Network | MissionPhase::Hosts) {
            return Err(OrchestratorError::Workflow("STAGE6_NOT_CURRENT_PHASE"));
        }
        Ok(())
    }

    pub(super) fn stage6_add_room(
        &mut self,
        name: &str,
    ) -> Result<UiProjection, OrchestratorError> {
        self.parc_editable()?;
        let id = self
            .parc
            .add_room(name)
            .map_err(|error| OrchestratorError::Workflow(error.code()))?;
        self.notices
            .push(format!("Pièce ajoutée : {name} (#{id})."));
        Ok(self.projection())
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn stage6_set_room_layout(
        &mut self,
        room_id: u16,
        x: Option<u16>,
        y: Option<u16>,
        floor: Option<i8>,
        tone: Option<u8>,
        alert_count: Option<u16>,
    ) -> Result<UiProjection, OrchestratorError> {
        self.parc_editable()?;
        self.parc
            .set_room_layout(room_id, x, y, floor, tone, alert_count)
            .map_err(|error| OrchestratorError::Workflow(error.code()))?;
        self.notices.push(format!(
            "Représentation de la pièce #{room_id} mise à jour."
        ));
        Ok(self.projection())
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn stage6_add_declared_device(
        &mut self,
        room_id: u16,
        label: &str,
        ipv4: Option<&str>,
        mac: Option<&str>,
        serial: Option<&str>,
        device_type: aak_core::ParcDeviceType,
    ) -> Result<UiProjection, OrchestratorError> {
        self.parc_editable()?;
        let ipv4 = parse_ipv4(ipv4)?;
        let mac = parse_mac(mac)?;
        let id = self
            .parc
            .add_declared_device_with_type(room_id, label, ipv4, mac, serial, device_type)
            .map_err(|error| OrchestratorError::Workflow(error.code()))?;
        self.notices
            .push(format!("Appareil déclaré : {label} (#{id})."));
        Ok(self.projection())
    }

    pub(super) fn stage6_confirm_parc_device(
        &mut self,
        device_id: u32,
        asset_id: Option<&str>,
    ) -> Result<UiProjection, OrchestratorError> {
        self.parc_editable()?;
        let asset_id = parse_asset(asset_id)?;
        self.parc
            .confirm_device(device_id, asset_id)
            .map_err(|error| OrchestratorError::Workflow(error.code()))?;
        self.notices
            .push(format!("Appareil confirmé (#{device_id})."));
        Ok(self.projection())
    }

    pub(super) fn stage6_move_parc_device(
        &mut self,
        device_id: u32,
        room_id: u16,
    ) -> Result<UiProjection, OrchestratorError> {
        self.parc_editable()?;
        self.parc
            .move_device(device_id, room_id)
            .map_err(|error| OrchestratorError::Workflow(error.code()))?;
        self.notices.push(format!(
            "Appareil #{device_id} déplacé vers la pièce #{room_id}."
        ));
        Ok(self.projection())
    }

    pub(super) fn stage6_rename_parc_device(
        &mut self,
        device_id: u32,
        label: &str,
    ) -> Result<UiProjection, OrchestratorError> {
        self.parc_editable()?;
        self.parc
            .rename_device(device_id, label)
            .map_err(|error| OrchestratorError::Workflow(error.code()))?;
        self.notices.push(format!("Appareil #{device_id} renommé."));
        Ok(self.projection())
    }

    pub(super) fn stage6_exclude_parc_device(
        &mut self,
        device_id: u32,
        reason: &str,
    ) -> Result<UiProjection, OrchestratorError> {
        self.parc_editable()?;
        self.parc
            .exclude_device(device_id, reason)
            .map_err(|error| OrchestratorError::Workflow(error.code()))?;
        self.notices
            .push(format!("Appareil #{device_id} exclu avec motif."));
        Ok(self.projection())
    }

    pub(super) fn stage6_sync_parc(&mut self) -> Result<UiProjection, OrchestratorError> {
        self.parc_editable()?;
        let observations = aak_core::classify_targets(
            &self.targets,
            &self.observed_peers,
            &self.excluded_addresses,
        )
        .into_iter()
        .filter(|row| row.status != aak_core::TargetObservationStatus::Excluded)
        .map(|row| {
            let label = self
                .targets
                .entries()
                .iter()
                .find(|entry| entry.ipv4 == row.ipv4)
                .map_or_else(
                    || std::net::Ipv4Addr::from(row.ipv4).to_string(),
                    |entry| entry.label.clone(),
                );
            aak_core::ParcObservation {
                ipv4: row.ipv4,
                mac: row.mac,
                label,
                serial: None,
            }
        })
        .collect::<Vec<_>>();
        let summary = self
            .parc
            .reconcile_observed(&observations, self.now_utc()?)
            .map_err(|error| OrchestratorError::Workflow(error.code()))?;
        self.notices.push(format!(
            "Parc rapproché : {} correspondance(s), {} ajout(s) à qualifier.",
            summary.matched, summary.added
        ));
        Ok(self.projection())
    }
}

fn parse_ipv4(value: Option<&str>) -> Result<Option<[u8; 4]>, OrchestratorError> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    value
        .parse::<std::net::Ipv4Addr>()
        .map(|address| Some(address.octets()))
        .map_err(|_| OrchestratorError::Workflow("PARC_IPV4_INVALID"))
}

fn parse_mac(value: Option<&str>) -> Result<Option<[u8; 6]>, OrchestratorError> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    aak_ports::parse_mac_address(value)
        .map(Some)
        .ok_or(OrchestratorError::Workflow("PARC_MAC_INVALID"))
}

fn parse_asset(value: Option<&str>) -> Result<Option<AssetId>, OrchestratorError> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    let bytes = aak_ports::hex_decode(value)
        .map_err(|_| OrchestratorError::Workflow("PARC_ASSET_INVALID"))?;
    let bytes: [u8; 16] = bytes
        .try_into()
        .map_err(|_| OrchestratorError::Workflow("PARC_ASSET_INVALID"))?;
    Ok(Some(AssetId(bytes)))
}
