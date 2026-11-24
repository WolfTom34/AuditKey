//! D3: NOM-PC-V1 display names are unique and never mutate asset_id/hostname.

use aak_core::{AssetLinkStatus, NetworkAssetSoA, Stage6Error};
use aak_ports::AssetId;

#[test]
fn display_name_is_case_insensitive_unique_and_asset_id_is_immutable() {
    let mut soa = NetworkAssetSoA::new();
    let first = soa
        .push_asset(AssetId([1; 16]), 0x1111, AssetLinkStatus::ToIdentify)
        .expect("first");
    let second = soa
        .push_asset(AssetId([2; 16]), 0x2222, AssetLinkStatus::ToIdentify)
        .expect("second");
    assert_eq!(soa.assign_nom_pc_v1(first, "Poste-A"), Ok(()));
    assert_eq!(soa.assign_nom_pc_v1(first, "Poste-A"), Ok(()));
    assert_eq!(
        soa.assign_nom_pc_v1(second, "poste-a"),
        Err(Stage6Error::DuplicateDisplayName)
    );
    assert_eq!(soa.asset_ids[first as usize], AssetId([1; 16]));
    assert_eq!(soa.hostname_hashes[first as usize], 0x1111);
}
