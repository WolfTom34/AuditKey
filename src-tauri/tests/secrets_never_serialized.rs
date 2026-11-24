//! P0: IPC serialization exposes only opaque secret handles, never secret material.

use aak_tauri::ipc_dto::SecretHandleDto;

const IPC_DTO_SOURCE: &str = include_str!("../src/ipc_dto.rs");

#[test]
fn secret_handle_dto_serializes_only_slot_generation_kind_and_role() {
    let dto = SecretHandleDto {
        slot: 3,
        generation: 9,
        kind: 3,
        role_tag: 1,
    };
    let json = serde_json::to_string(&dto).expect("serialize opaque handle");
    assert_eq!(json, r#"{"slot":3,"generation":9,"kind":3,"roleTag":1}"#);
    assert!(!json.contains("pad"));
    assert!(!json.contains("bytes"));
}

#[test]
fn raw_secret_submission_is_not_serializable() {
    let marker = "pub struct SecretSubmissionDto";
    let start = IPC_DTO_SOURCE
        .find(marker)
        .expect("SecretSubmissionDto must exist");
    let header_start = IPC_DTO_SOURCE[..start]
        .rfind("#[derive")
        .expect("derive attribute");
    let header = &IPC_DTO_SOURCE[header_start..start];
    assert!(
        !header.contains("Serialize"),
        "SecretSubmissionDto must stay input-only and never implement Serialize"
    );
    assert!(
        IPC_DTO_SOURCE.contains("pub bytes: Vec<u8>"),
        "raw bytes stay confined to the SECRET_UI submission path"
    );
}
