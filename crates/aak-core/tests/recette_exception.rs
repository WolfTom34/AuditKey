//! G-06/OD-10: the acceptance-evidence exception is limited to unvalidated product dossiers
//! without experimentation data.

use aak_core::{
    evaluate_retention, simulate_purge, DossierKind, DossierRetentionInput, PurgeReason,
    RetentionAction,
};

const NOW: u64 = 1_794_268_800; // 2026-11-10 00:00 UTC

fn input(kind: DossierKind, validated: bool) -> DossierRetentionInput {
    DossierRetentionInput {
        kind,
        validated,
        validated_at_utc_s: validated.then_some(1_700_000_000),
        last_activity_utc_s: 1_700_000_000,
        contains_acceptance_evidence: true,
        contains_experimentation_data: false,
        campaign_ended: false,
    }
}

#[test]
fn unvalidated_product_with_acceptance_evidence_is_retained_for_review() {
    assert_eq!(
        evaluate_retention(input(DossierKind::Product, false), NOW),
        RetentionAction::RetainAcceptanceException
    );
}

#[test]
fn exception_does_not_apply_to_non_product_or_validated_dossiers() {
    assert_ne!(
        evaluate_retention(input(DossierKind::Experimentation, false), NOW),
        RetentionAction::RetainAcceptanceException
    );
    assert_ne!(
        evaluate_retention(input(DossierKind::Other, false), NOW),
        RetentionAction::RetainAcceptanceException
    );
    assert_ne!(
        evaluate_retention(input(DossierKind::Product, true), NOW),
        RetentionAction::RetainAcceptanceException
    );
}

#[test]
fn experimentation_data_after_campaign_end_is_never_retained() {
    let mut dossier = input(DossierKind::Product, false);
    dossier.contains_experimentation_data = true;
    dossier.campaign_ended = true;
    let action = evaluate_retention(dossier, NOW);
    assert_eq!(action, RetentionAction::PurgeExperimentationData);
    let plan = simulate_purge(action).expect("experimentation purge plan");
    assert_eq!(plan.reason, PurgeReason::ExperimentationCampaignEnded);
    assert!(plan.simulated);
}
