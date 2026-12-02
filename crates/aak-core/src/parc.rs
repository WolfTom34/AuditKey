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

/// One room in the parc.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Room {
    /// Stable room identifier.
    pub id: u16,
    /// Display name.
    pub name: String,
    /// Display order.
    pub order: u16,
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
    /// The room still contains devices.
    RoomNotEmpty,
    /// Exclusion requires a non-empty reason.
    ExclusionReasonRequired,
    /// A confirmed host requires an asset identifier.
    AssetRequired,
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
            Self::RoomNotEmpty => "PARC_ROOM_NOT_EMPTY",
            Self::ExclusionReasonRequired => "PARC_EXCLUSION_REASON_REQUIRED",
            Self::AssetRequired => "PARC_ASSET_REQUIRED",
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
        self.next_room = self.next_room.saturating_add(1);
        self.rooms.push(Room {
            id,
            name,
            order: id,
        });
        Ok(id)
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
        self.add_device(
            room_id,
            label,
            ipv4,
            mac,
            serial,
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
            ParcSource::Observed,
            ParcDeviceState::Observed,
            Some(observed_at_utc_s),
        )
    }

    /// Confirms a device, optionally binding it to an audited host.
    ///
    /// # Errors
    /// Returns [`ParcError::UnknownDevice`] or [`ParcError::AssetRequired`].
    pub fn confirm_device(
        &mut self,
        device_id: u32,
        asset_id: Option<AssetId>,
    ) -> Result<(), ParcError> {
        let device = self.device_mut(device_id)?;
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

    fn add_device(
        &mut self,
        room_id: u16,
        label: &str,
        ipv4: Option<[u8; 4]>,
        mac: Option<[u8; 6]>,
        serial: Option<&str>,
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
        self.next_device = self.next_device.saturating_add(1);
        self.devices.push(ParcDevice {
            id,
            room_id,
            label,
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
        let device = parc.device(device).expect("device");
        assert_eq!(device.state, ParcDeviceState::Excluded);
        assert_eq!(device.exclusion_reason.as_deref(), Some("hors périmètre"));
        assert_eq!(
            parc.exclude_device(device.id, " "),
            Err(ParcError::ExclusionReasonRequired)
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
