//! R3 — Rooms and devices declared, observed, confirmed or excluded.
//!
//! The parc is a cold, user-driven model. It never includes an observed device
//! automatically and never deletes an exclusion from the history.

use aak_ports::AssetId;

/// Maximum number of rooms in one mission.
pub const MAX_ROOMS: usize = 64;
/// Maximum number of devices in one mission.
pub const MAX_DEVICES: usize = 256;

/// Origin of a device entry.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ParcSource {
    /// Declared by the auditor.
    #[default]
    Declared = 1,
    /// Observed on the network and not yet confirmed.
    Observed = 2,
    /// Confirmed by the auditor.
    Confirmed = 3,
}

/// Lifecycle state of a device in the parc.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ParcDeviceState {
    /// Declared, waiting for observation.
    #[default]
    Declared = 0,
    /// Observed, not confirmed.
    Observed = 1,
    /// Confirmed by the auditor.
    Confirmed = 2,
    /// Observed but not identifiable.
    ToIdentify = 3,
    /// Observed but not declared in the scope.
    ToQualify = 4,
    /// Explicitly excluded with a reason.
    Excluded = 5,
}

/// Declared type of a parc device.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ParcDeviceType {
    /// Unknown / "Je ne sais pas" (never invented automatically).
    #[default]
    Unknown = 0,
    /// Desktop workstation.
    Workstation = 1,
    /// Portable computer.
    Laptop = 2,
    /// Server.
    Server = 3,
    /// NAS / storage appliance.
    Nas = 4,
    /// Printer or multifunction device.
    Printer = 5,
    /// Network equipment (switch, router, access point, firewall).
    NetworkEquipment = 6,
    /// Mobile device.
    Mobile = 7,
    /// IoT / connected object.
    Iot = 8,
    /// Other declared type.
    Other = 9,
}

impl ParcDeviceType {
    /// Stable string code exposed to the UI and snapshots.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Unknown => "UNKNOWN",
            Self::Workstation => "WORKSTATION",
            Self::Laptop => "LAPTOP",
            Self::Server => "SERVER",
            Self::Nas => "NAS",
            Self::Printer => "PRINTER",
            Self::NetworkEquipment => "NETWORK_EQUIPMENT",
            Self::Mobile => "MOBILE",
            Self::Iot => "IOT",
            Self::Other => "OTHER",
        }
    }

    /// Parses a stable code; unknown values are refused.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "UNKNOWN" => Some(Self::Unknown),
            "WORKSTATION" => Some(Self::Workstation),
            "LAPTOP" => Some(Self::Laptop),
            "SERVER" => Some(Self::Server),
            "NAS" => Some(Self::Nas),
            "PRINTER" => Some(Self::Printer),
            "NETWORK_EQUIPMENT" => Some(Self::NetworkEquipment),
            "MOBILE" => Some(Self::Mobile),
            "IOT" => Some(Self::Iot),
            "OTHER" => Some(Self::Other),
            _ => None,
        }
    }

    /// Numeric code persisted in snapshots.
    #[must_use]
    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    /// Parses a persisted numeric code.
    #[must_use]
    pub const fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Unknown),
            1 => Some(Self::Workstation),
            2 => Some(Self::Laptop),
            3 => Some(Self::Server),
            4 => Some(Self::Nas),
            5 => Some(Self::Printer),
            6 => Some(Self::NetworkEquipment),
            7 => Some(Self::Mobile),
            8 => Some(Self::Iot),
            9 => Some(Self::Other),
            _ => None,
        }
    }
}

/// One observed network device, as supplied by the R19 layer.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ParcObservation {
    /// IPv4 address.
    pub ipv4: [u8; 4],
    /// MAC address, when known.
    pub mac: Option<[u8; 6]>,
    /// Network name, when known.
    pub label: String,
    /// Hardware serial, when known.
    pub serial: Option<String>,
}

/// Result of one reconciliation pass.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ParcReconcileSummary {
    /// Declared devices matched by IPv4 or MAC.
    pub matched: u16,
    /// Observed devices added as `TO_QUALIFY`.
    pub added: u16,
}

/// One room in the parc.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Room {
    /// Stable room identifier.
    pub id: u16,
    /// Display name.
    pub name: String,
    /// Display order.
    pub order: u16,
    /// Optional plan X coordinate.
    pub x: Option<u16>,
    /// Optional plan Y coordinate.
    pub y: Option<u16>,
    /// Optional floor number.
    pub floor: Option<i8>,
    /// Optional display tone (`1 = ok`, `2 = warn`, `3 = risk`).
    pub tone: Option<u8>,
    /// Optional declared alert count.
    pub alert_count: Option<u16>,
}

/// One device in the parc.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ParcDevice {
    /// Stable device identifier.
    pub id: u32,
    /// Room containing the device.
    pub room_id: u16,
    /// Display label.
    pub label: String,
    /// Declared device type (`UNKNOWN` means "Je ne sais pas").
    pub device_type: ParcDeviceType,
    /// Host asset, when confirmed as an audited host.
    pub asset_id: Option<AssetId>,
    /// IPv4 address, when known.
    pub ipv4: Option<[u8; 4]>,
    /// Link-layer address, when known.
    pub mac: Option<[u8; 6]>,
    /// Serial number, when known.
    pub serial: Option<String>,
    /// Entry origin.
    pub source: ParcSource,
    /// Lifecycle state.
    pub state: ParcDeviceState,
    /// Observation timestamp (UTC seconds).
    pub observed_at_utc_s: Option<u64>,
    /// Exclusion reason, when excluded.
    pub exclusion_reason: Option<String>,
}

/// Parc validation and transition errors.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ParcError {
    /// 64 rooms already exist.
    RoomCapacity,
    /// 256 devices already exist.
    DeviceCapacity,
    /// Room name is empty, too long, or contains a control character.
    InvalidRoomName,
    /// Device label is empty, too long, or contains a control character.
    InvalidDeviceLabel,
    /// Room identifier is unknown.
    UnknownRoom,
    /// Device identifier is unknown.
    UnknownDevice,
    /// A room with the same case-insensitive name already exists.
    DuplicateRoom,
    /// Room layout metadata is out of bounds.
    InvalidRoomLayout,
    /// The room still contains devices.
    RoomNotEmpty,
    /// Two devices share the same identifier.
    DuplicateDevice,
    /// A persisted room/device identifier is duplicated or inconsistent.
    InvalidPersistedState,
    /// Exclusion requires a non-empty reason.
    ExclusionReasonRequired,
    /// An excluded device must be explicitly reintegrated before confirmation.
    ExcludedDevice,
    /// Two devices cannot share the same host asset.
    DuplicateAsset,
}

impl ParcError {
    /// Stable error code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::RoomCapacity => "PARC_ROOM_CAPACITY",
            Self::DeviceCapacity => "PARC_DEVICE_CAPACITY",
            Self::InvalidRoomName => "PARC_ROOM_NAME_INVALID",
            Self::InvalidDeviceLabel => "PARC_DEVICE_LABEL_INVALID",
            Self::UnknownRoom => "PARC_ROOM_UNKNOWN",
            Self::UnknownDevice => "PARC_DEVICE_UNKNOWN",
            Self::DuplicateRoom => "PARC_ROOM_DUPLICATE",
            Self::InvalidRoomLayout => "PARC_ROOM_LAYOUT_INVALID",
            Self::RoomNotEmpty => "PARC_ROOM_NOT_EMPTY",
            Self::DuplicateDevice => "PARC_DEVICE_DUPLICATE",
            Self::InvalidPersistedState => "PARC_PERSISTED_STATE_INVALID",
            Self::ExclusionReasonRequired => "PARC_EXCLUSION_REASON_REQUIRED",
            Self::ExcludedDevice => "PARC_DEVICE_EXCLUDED",
            Self::DuplicateAsset => "PARC_DEVICE_ASSET_DUPLICATE",
        }
    }
}

/// Bounded parc registry.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Parc {
    rooms: Vec<Room>,
    devices: Vec<ParcDevice>,
    next_room: u16,
    next_device: u32,
}

impl Parc {
    /// Creates an empty parc.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            rooms: Vec::new(),
            devices: Vec::new(),
            next_room: 1,
            next_device: 1,
        }
    }

    /// Adds a room.
    ///
    /// # Errors
    /// Returns [`ParcError::RoomCapacity`], [`ParcError::InvalidRoomName`], or
    /// [`ParcError::DuplicateRoom`].
    pub fn add_room(&mut self, name: &str) -> Result<u16, ParcError> {
        if self.rooms.len() >= MAX_ROOMS {
            return Err(ParcError::RoomCapacity);
        }
        let name = normalize_name(name).ok_or(ParcError::InvalidRoomName)?;
        if self
            .rooms
            .iter()
            .any(|room| room.name.eq_ignore_ascii_case(&name))
        {
            return Err(ParcError::DuplicateRoom);
        }
        let id = self.next_room;
        self.next_room = self
            .next_room
            .checked_add(1)
            .ok_or(ParcError::RoomCapacity)?;
        self.rooms.push(Room {
            id,
            name,
            order: id,
            x: None,
            y: None,
            floor: None,
            tone: None,
            alert_count: None,
        });
        Ok(id)
    }

    /// Sets optional layout metadata for a room.
    ///
    /// # Errors
    /// Returns [`ParcError::UnknownRoom`] or [`ParcError::InvalidRoomLayout`].
    #[allow(clippy::too_many_arguments)]
    pub fn set_room_layout(
        &mut self,
        room_id: u16,
        x: Option<u16>,
        y: Option<u16>,
        floor: Option<i8>,
        tone: Option<u8>,
        alert_count: Option<u16>,
    ) -> Result<(), ParcError> {
        if x.is_some_and(|value| value > 10_000)
            || y.is_some_and(|value| value > 10_000)
            || floor.is_some_and(|value| !(-10..=100).contains(&value))
            || tone.is_some_and(|value| !(1..=3).contains(&value))
            || alert_count.is_some_and(|value| value > 10_000)
        {
            return Err(ParcError::InvalidRoomLayout);
        }
        let room = self
            .rooms
            .iter_mut()
            .find(|room| room.id == room_id)
            .ok_or(ParcError::UnknownRoom)?;
        room.x = x;
        room.y = y;
        room.floor = floor;
        room.tone = tone;
        room.alert_count = alert_count;
        Ok(())
    }

    /// Renames a room.
    ///
    /// # Errors
    /// Returns [`ParcError::UnknownRoom`], [`ParcError::InvalidRoomName`], or
    /// [`ParcError::DuplicateRoom`].
    pub fn rename_room(&mut self, room_id: u16, name: &str) -> Result<(), ParcError> {
        let name = normalize_name(name).ok_or(ParcError::InvalidRoomName)?;
        if self
            .rooms
            .iter()
            .any(|room| room.id != room_id && room.name.eq_ignore_ascii_case(&name))
        {
            return Err(ParcError::DuplicateRoom);
        }
        let room = self
            .rooms
            .iter_mut()
            .find(|room| room.id == room_id)
            .ok_or(ParcError::UnknownRoom)?;
        room.name = name;
        Ok(())
    }

    /// Removes an empty room.
    ///
    /// # Errors
    /// Returns [`ParcError::UnknownRoom`] or [`ParcError::RoomNotEmpty`].
    pub fn remove_room(&mut self, room_id: u16) -> Result<(), ParcError> {
        if self.devices.iter().any(|device| device.room_id == room_id) {
            return Err(ParcError::RoomNotEmpty);
        }
        let index = self
            .rooms
            .iter()
            .position(|room| room.id == room_id)
            .ok_or(ParcError::UnknownRoom)?;
        self.rooms.remove(index);
        Ok(())
    }

    /// Adds a declared device.
    ///
    /// # Errors
    /// Returns [`ParcError::UnknownRoom`], [`ParcError::DeviceCapacity`], or
    /// [`ParcError::InvalidDeviceLabel`].
    pub fn add_declared_device(
        &mut self,
        room_id: u16,
        label: &str,
        ipv4: Option<[u8; 4]>,
        mac: Option<[u8; 6]>,
        serial: Option<&str>,
    ) -> Result<u32, ParcError> {
        self.add_declared_device_with_type(
            room_id,
            label,
            ipv4,
            mac,
            serial,
            ParcDeviceType::Unknown,
        )
    }

    /// Adds a declared device with an explicit device type.
    ///
    /// # Errors
    /// Returns [`ParcError::UnknownRoom`], [`ParcError::DeviceCapacity`], or
    /// [`ParcError::InvalidDeviceLabel`].
    pub fn add_declared_device_with_type(
        &mut self,
        room_id: u16,
        label: &str,
        ipv4: Option<[u8; 4]>,
        mac: Option<[u8; 6]>,
        serial: Option<&str>,
        device_type: ParcDeviceType,
    ) -> Result<u32, ParcError> {
        self.add_device(
            room_id,
            label,
            ipv4,
            mac,
            serial,
            device_type,
            ParcSource::Declared,
            ParcDeviceState::Declared,
            None,
        )
    }

    /// Adds an observed device.
    ///
    /// # Errors
    /// Same as [`Self::add_declared_device`].
    pub fn add_observed_device(
        &mut self,
        room_id: u16,
        label: &str,
        ipv4: Option<[u8; 4]>,
        mac: Option<[u8; 6]>,
        observed_at_utc_s: u64,
    ) -> Result<u32, ParcError> {
        self.add_device(
            room_id,
            label,
            ipv4,
            mac,
            None,
            ParcDeviceType::Unknown,
            ParcSource::Observed,
            ParcDeviceState::Observed,
            Some(observed_at_utc_s),
        )
    }

    /// Confirms a device, optionally binding it to an audited host.
    ///
    /// # Errors
    /// Returns [`ParcError::UnknownDevice`].
    pub fn confirm_device(
        &mut self,
        device_id: u32,
        asset_id: Option<AssetId>,
    ) -> Result<(), ParcError> {
        if let Some(asset_id) = asset_id {
            if self
                .devices
                .iter()
                .any(|device| device.id != device_id && device.asset_id == Some(asset_id))
            {
                return Err(ParcError::DuplicateAsset);
            }
        }
        let device = self.device_mut(device_id)?;
        if device.state == ParcDeviceState::Excluded {
            return Err(ParcError::ExcludedDevice);
        }
        device.asset_id = asset_id;
        device.source = ParcSource::Confirmed;
        device.state = ParcDeviceState::Confirmed;
        device.exclusion_reason = None;
        Ok(())
    }

    /// Moves a device to another room.
    ///
    /// # Errors
    /// Returns [`ParcError::UnknownDevice`] or [`ParcError::UnknownRoom`].
    pub fn move_device(&mut self, device_id: u32, room_id: u16) -> Result<(), ParcError> {
        if !self.rooms.iter().any(|room| room.id == room_id) {
            return Err(ParcError::UnknownRoom);
        }
        let device = self.device_mut(device_id)?;
        device.room_id = room_id;
        Ok(())
    }

    /// Renames a device.
    ///
    /// # Errors
    /// Returns [`ParcError::UnknownDevice`] or [`ParcError::InvalidDeviceLabel`].
    pub fn rename_device(&mut self, device_id: u32, label: &str) -> Result<(), ParcError> {
        let label = normalize_name(label).ok_or(ParcError::InvalidDeviceLabel)?;
        let device = self.device_mut(device_id)?;
        device.label = label;
        Ok(())
    }

    /// Excludes a device with a mandatory reason.
    ///
    /// # Errors
    /// Returns [`ParcError::UnknownDevice`] or [`ParcError::ExclusionReasonRequired`].
    pub fn exclude_device(&mut self, device_id: u32, reason: &str) -> Result<(), ParcError> {
        let reason = reason.trim();
        if reason.is_empty() || reason.chars().any(char::is_control) {
            return Err(ParcError::ExclusionReasonRequired);
        }
        let device = self.device_mut(device_id)?;
        device.state = ParcDeviceState::Excluded;
        device.exclusion_reason = Some(reason.to_owned());
        Ok(())
    }

    /// Restores a parc from persisted rooms and devices.
    ///
    /// # Errors
    /// Returns [`ParcError::InvalidPersistedState`] for duplicate ids, unknown rooms,
    /// invalid names, or bounds violations.
    pub fn from_parts(rooms: Vec<Room>, devices: Vec<ParcDevice>) -> Result<Self, ParcError> {
        if rooms.len() > MAX_ROOMS || devices.len() > MAX_DEVICES {
            return Err(ParcError::InvalidPersistedState);
        }
        let mut room_ids = std::collections::BTreeSet::new();
        let mut room_names = std::collections::BTreeSet::new();
        for room in &rooms {
            if !room_ids.insert(room.id)
                || !room_names.insert(room.name.to_ascii_lowercase())
                || normalize_name(&room.name).as_deref() != Some(room.name.as_str())
                || room.x.is_some_and(|value| value > 10_000)
                || room.y.is_some_and(|value| value > 10_000)
                || room
                    .floor
                    .is_some_and(|value| !(-10..=100).contains(&value))
                || room.tone.is_some_and(|value| !(1..=3).contains(&value))
                || room.alert_count.is_some_and(|value| value > 10_000)
            {
                return Err(ParcError::InvalidPersistedState);
            }
        }
        let mut device_ids = std::collections::BTreeSet::new();
        for device in &devices {
            if !device_ids.insert(device.id)
                || !room_ids.contains(&device.room_id)
                || normalize_name(&device.label).as_deref() != Some(device.label.as_str())
                || (device.state == ParcDeviceState::Excluded) != device.exclusion_reason.is_some()
            {
                return Err(ParcError::InvalidPersistedState);
            }
        }
        let next_room = rooms
            .iter()
            .map(|room| room.id)
            .max()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or(ParcError::InvalidPersistedState)?;
        let next_device = devices
            .iter()
            .map(|device| device.id)
            .max()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or(ParcError::InvalidPersistedState)?;
        Ok(Self {
            rooms,
            devices,
            next_room,
            next_device,
        })
    }

    /// Reconciles observations without confirming or including anything.
    ///
    /// # Errors
    /// Returns [`ParcError::UnknownRoom`] when an observation must be added and no room exists.
    pub fn reconcile_observed(
        &mut self,
        observations: &[ParcObservation],
        observed_at_utc_s: u64,
    ) -> Result<ParcReconcileSummary, ParcError> {
        let mut summary = ParcReconcileSummary::default();
        for observation in observations {
            let matches: Vec<usize> = self
                .devices
                .iter()
                .enumerate()
                .filter(|(_, device)| {
                    device.ipv4 == Some(observation.ipv4)
                        || (observation.mac.is_some() && device.mac == observation.mac)
                        || (observation.serial.is_some() && device.serial == observation.serial)
                })
                .map(|(index, _)| index)
                .collect();
            if matches.len() > 1 {
                for index in matches {
                    self.devices[index].state = ParcDeviceState::ToQualify;
                }
                summary.added = summary.added.saturating_add(1);
                continue;
            }
            if let Some(index) = matches.into_iter().next() {
                let device = &mut self.devices[index];
                if matches!(
                    device.state,
                    ParcDeviceState::Confirmed | ParcDeviceState::Excluded
                ) {
                    continue;
                }
                device.ipv4 = Some(observation.ipv4);
                device.mac = observation.mac.or(device.mac);
                device.observed_at_utc_s = Some(observed_at_utc_s);
                device.state = if observation.label.trim().is_empty() {
                    ParcDeviceState::ToIdentify
                } else {
                    ParcDeviceState::Observed
                };
                summary.matched = summary.matched.saturating_add(1);
                continue;
            }
            let room_id = self
                .rooms
                .first()
                .map(|room| room.id)
                .ok_or(ParcError::UnknownRoom)?;
            let label = if observation.label.trim().is_empty() {
                "Appareil observé"
            } else {
                observation.label.as_str()
            };
            let id = self.add_observed_device(
                room_id,
                label,
                Some(observation.ipv4),
                observation.mac,
                observed_at_utc_s,
            )?;
            self.device_mut(id)?.state = ParcDeviceState::ToQualify;
            summary.added = summary.added.saturating_add(1);
        }
        Ok(summary)
    }

    /// Returns all rooms in deterministic order.
    #[must_use]
    pub fn rooms(&self) -> &[Room] {
        &self.rooms
    }

    /// Returns all devices in deterministic order.
    #[must_use]
    pub fn devices(&self) -> &[ParcDevice] {
        &self.devices
    }

    /// Returns one room.
    #[must_use]
    pub fn room(&self, room_id: u16) -> Option<&Room> {
        self.rooms.iter().find(|room| room.id == room_id)
    }

    /// Returns one device.
    #[must_use]
    pub fn device(&self, device_id: u32) -> Option<&ParcDevice> {
        self.devices.iter().find(|device| device.id == device_id)
    }

    #[allow(clippy::too_many_arguments)]
    fn add_device(
        &mut self,
        room_id: u16,
        label: &str,
        ipv4: Option<[u8; 4]>,
        mac: Option<[u8; 6]>,
        serial: Option<&str>,
        device_type: ParcDeviceType,
        source: ParcSource,
        state: ParcDeviceState,
        observed_at_utc_s: Option<u64>,
    ) -> Result<u32, ParcError> {
        if !self.rooms.iter().any(|room| room.id == room_id) {
            return Err(ParcError::UnknownRoom);
        }
        if self.devices.len() >= MAX_DEVICES {
            return Err(ParcError::DeviceCapacity);
        }
        let label = normalize_name(label).ok_or(ParcError::InvalidDeviceLabel)?;
        let serial = serial.map(normalize_name).transpose()?;
        let id = self.next_device;
        self.next_device = self
            .next_device
            .checked_add(1)
            .ok_or(ParcError::DeviceCapacity)?;
        self.devices.push(ParcDevice {
            id,
            room_id,
            label,
            device_type,
            asset_id: None,
            ipv4,
            mac,
            serial,
            source,
            state,
            observed_at_utc_s,
            exclusion_reason: None,
        });
        Ok(id)
    }

    fn device_mut(&mut self, device_id: u32) -> Result<&mut ParcDevice, ParcError> {
        self.devices
            .iter_mut()
            .find(|device| device.id == device_id)
            .ok_or(ParcError::UnknownDevice)
    }
}

fn normalize_name(value: &str) -> Option<String> {
    if value.chars().any(char::is_control) {
        return None;
    }
    let value = value.trim();
    if value.is_empty() || value.chars().count() > 120 {
        return None;
    }
    Some(value.to_owned())
}

trait TransposeOption {
    fn transpose(self) -> Result<Option<String>, ParcError>;
}

impl TransposeOption for Option<Option<String>> {
    fn transpose(self) -> Result<Option<String>, ParcError> {
        match self {
            Some(Some(value)) => Ok(Some(value)),
            Some(None) => Err(ParcError::InvalidDeviceLabel),
            None => Ok(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parc_room_layout_is_bounded_and_round_trips() {
        let mut parc = Parc::new();
        let room = parc.add_room("Salon").expect("room");
        parc.set_room_layout(room, Some(120), Some(80), Some(1), Some(2), Some(3))
            .expect("layout");
        let stored = parc
            .rooms()
            .iter()
            .find(|candidate| candidate.id == room)
            .expect("room");
        assert_eq!(
            (
                stored.x,
                stored.y,
                stored.floor,
                stored.tone,
                stored.alert_count
            ),
            (Some(120), Some(80), Some(1), Some(2), Some(3))
        );
        assert_eq!(
            parc.set_room_layout(room, Some(20_000), None, None, None, None),
            Err(ParcError::InvalidRoomLayout)
        );
        assert_eq!(
            parc.set_room_layout(room, None, None, None, Some(9), None),
            Err(ParcError::InvalidRoomLayout)
        );
        assert_eq!(
            parc.set_room_layout(999, None, None, None, None, None),
            Err(ParcError::UnknownRoom)
        );
    }

    #[test]
    fn parc_adds_rooms_and_devices() {
        let mut parc = Parc::new();
        let salon = parc.add_room("Salon").expect("room");
        let bureau = parc.add_room("Bureau").expect("room");
        let device = parc
            .add_declared_device(salon, "TV", Some([192, 168, 1, 10]), None, None)
            .expect("device");
        assert_eq!(parc.rooms().len(), 2);
        assert_eq!(parc.device(device).expect("device").room_id, salon);
        parc.move_device(device, bureau).expect("move");
        assert_eq!(parc.device(device).expect("device").room_id, bureau);
    }

    #[test]
    fn parc_rejects_duplicate_and_invalid_names() {
        let mut parc = Parc::new();
        parc.add_room("Salon").expect("room");
        assert_eq!(parc.add_room(" salon "), Err(ParcError::DuplicateRoom));
        assert_eq!(parc.add_room("   "), Err(ParcError::InvalidRoomName));
        assert_eq!(parc.add_room("Salon\n"), Err(ParcError::InvalidRoomName));
    }

    #[test]
    fn parc_confirm_and_exclude_are_explicit() {
        let mut parc = Parc::new();
        let room = parc.add_room("Salon").expect("room");
        let device = parc
            .add_observed_device(room, "AP", Some([192, 168, 1, 2]), None, 10)
            .expect("device");
        parc.confirm_device(device, Some(AssetId([0xAA; 16])))
            .expect("confirm");
        assert_eq!(
            parc.device(device).expect("device").state,
            ParcDeviceState::Confirmed
        );
        parc.exclude_device(device, "hors périmètre")
            .expect("exclude");
        let saved_id = device;
        let device = parc.device(saved_id).expect("device");
        assert_eq!(device.state, ParcDeviceState::Excluded);
        assert_eq!(device.exclusion_reason.as_deref(), Some("hors périmètre"));
        assert_eq!(
            parc.exclude_device(saved_id, " "),
            Err(ParcError::ExclusionReasonRequired)
        );
        assert_eq!(
            parc.confirm_device(saved_id, Some(AssetId([0xBB; 16]))),
            Err(ParcError::ExcludedDevice)
        );
    }

    #[test]
    fn parc_refuses_to_remove_a_non_empty_room() {
        let mut parc = Parc::new();
        let room = parc.add_room("Salon").expect("room");
        parc.add_declared_device(room, "TV", None, None, None)
            .expect("device");
        assert_eq!(parc.remove_room(room), Err(ParcError::RoomNotEmpty));
    }

    #[test]
    fn parc_reconciles_observations_without_including_them() {
        let mut parc = Parc::new();
        let salon = parc.add_room("Salon").expect("salon");
        parc.add_room("Bureau").expect("bureau");
        let declared = parc
            .add_declared_device(salon, "TV", Some([192, 168, 1, 10]), None, None)
            .expect("device");

        let summary = parc
            .reconcile_observed(
                &[
                    ParcObservation {
                        ipv4: [192, 168, 1, 10],
                        mac: None,
                        label: "TV".to_owned(),
                        serial: None,
                    },
                    ParcObservation {
                        ipv4: [192, 168, 1, 20],
                        mac: Some([0xAA, 0, 0, 0, 0, 1]),
                        label: "AP".to_owned(),
                        serial: None,
                    },
                ],
                42,
            )
            .expect("reconcile");
        assert_eq!(summary.matched, 1);
        assert_eq!(summary.added, 1);
        assert_eq!(
            parc.device(declared).expect("declared").state,
            ParcDeviceState::Observed
        );
        assert!(parc
            .devices()
            .iter()
            .any(|device| device.label == "AP" && device.state == ParcDeviceState::ToQualify));
        assert!(parc
            .devices()
            .iter()
            .all(|device| device.state != ParcDeviceState::Confirmed));
    }

    #[test]
    fn parc_bounds_rooms_and_devices() {
        let mut parc = Parc::new();
        for index in 0..MAX_ROOMS {
            parc.add_room(&format!("Pièce {index}")).expect("room");
        }
        assert_eq!(parc.add_room("Trop"), Err(ParcError::RoomCapacity));
        for index in 0..MAX_DEVICES {
            parc.add_declared_device(1, &format!("Appareil {index}"), None, None, None)
                .expect("device");
        }
        assert_eq!(
            parc.add_declared_device(1, "Trop", None, None, None),
            Err(ParcError::DeviceCapacity)
        );
    }
}
