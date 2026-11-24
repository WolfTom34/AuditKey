//! G-06: unvalidated dossiers expire 12 calendar months after last activity.

use aak_core::{
    evaluate_retention, simulate_purge, DossierKind, DossierRetentionInput, PurgeReason,
    RetentionAction, RetentionBasis,
};

const LAST_ACTIVITY_LEAP: u64 = 1_709_208_000; // 2024-02-29 12:00 UTC
const DEADLINE_LEAP: u64 = 1_740_744_000; // 2025-02-28 12:00 UTC
const VALIDATED_JAN: u64 = 1_706_702_400; // 2024-01-31 12:00 UTC
const DEADLINE_JAN: u64 = 1_738_324_800; // 2025-01-31 12:00 UTC

fn unvalidated(last_activity: u64) -> DossierRetentionInput {
    DossierRetentionInput {
        kind: DossierKind::Other,
        validated: false,
        validated_at_utc_s: None,
        last_activity_utc_s: last_activity,
        contains_acceptance_evidence: false,
        contains_experimentation_data: false,
        campaign_ended: false,
    }
}

#[test]
fn unvalidated_last_activity_uses_calendar_months_and_clamps_leap_day() {
    assert_eq!(
        evaluate_retention(unvalidated(LAST_ACTIVITY_LEAP), DEADLINE_LEAP - 1),
        RetentionAction::Retain {
            deadline_utc_s: DEADLINE_LEAP,
            basis: RetentionBasis::LastActivity,
        }
    );
    assert_eq!(
        evaluate_retention(unvalidated(LAST_ACTIVITY_LEAP), DEADLINE_LEAP),
        RetentionAction::PurgeDue {
            deadline_utc_s: DEADLINE_LEAP,
            basis: RetentionBasis::LastActivity,
        }
    );
}

#[test]
fn validated_dossier_uses_validation_date_not_last_activity() {
    let input = DossierRetentionInput {
        kind: DossierKind::Product,
        validated: true,
        validated_at_utc_s: Some(VALIDATED_JAN),
        last_activity_utc_s: 0,
        contains_acceptance_evidence: false,
        contains_experimentation_data: false,
        campaign_ended: false,
    };
    assert_eq!(
        evaluate_retention(input, DEADLINE_JAN - 1),
        RetentionAction::Retain {
            deadline_utc_s: DEADLINE_JAN,
            basis: RetentionBasis::ValidatedAt,
        }
    );
    assert_eq!(
        evaluate_retention(input, DEADLINE_JAN),
        RetentionAction::PurgeDue {
            deadline_utc_s: DEADLINE_JAN,
            basis: RetentionBasis::ValidatedAt,
        }
    );
}

#[test]
fn purge_is_only_simulated() {
    let plan = simulate_purge(RetentionAction::PurgeDue {
        deadline_utc_s: DEADLINE_JAN,
        basis: RetentionBasis::LastActivity,
    })
    .expect("purge plan");
    assert_eq!(plan.reason, PurgeReason::RetentionExpired);
    assert_eq!(plan.deadline_utc_s, Some(DEADLINE_JAN));
    assert!(plan.simulated);
}
