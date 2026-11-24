//! G-02: real `M04..M08` collectors declare explicit OS statuses and never invent a verdict.
//!
//! The macOS test executes the collectors on the current host: it asserts only provenance and
//! usable evidence, never a host-specific compliance value.

use aak_collectors_real::{reason_codes, RealHostCollector};
use aak_ports::{
    CancelToken, CapabilitySupport, DataQuality, EvidenceOrigin, ExecutionBudget,
    HostCollectorPort, HostControlId, PortError, TargetOs,
};

const BUDGET: ExecutionBudget = ExecutionBudget {
    timeout_ms: 5_000,
    max_output_bytes: 65_536,
};

fn control(index: u8) -> HostControlId {
    HostControlId::from_index(index).expect("control")
}

#[test]
fn m04_m08_capability_matrix_is_explicit_on_both_os() {
    let mac = RealHostCollector::for_os(TargetOs::MacOs);
    let win = RealHostCollector::for_os(TargetOs::Windows);

    for index in 9..26 {
        let value = control(index);
        for (os, collector) in [(TargetOs::MacOs, mac), (TargetOs::Windows, win)] {
            let support = collector.capability_support(value, os);
            assert!(
                !matches!(support, CapabilitySupport::AvailableVerified),
                "{value:?}/{os:?} must not claim AVAILABLE_VERIFIED"
            );
            if let CapabilitySupport::Unavailable { reason_code }
            | CapabilitySupport::NotApplicableWithReason { reason_code } = support
            {
                assert!(reason_code > 0, "{value:?}/{os:?} reason must be explicit");
            }
        }
    }

    assert_eq!(
        mac.capability_support(HostControlId::H11, TargetOs::MacOs),
        CapabilitySupport::SpecifiedNotDelivered
    );
    assert_eq!(
        win.capability_support(HostControlId::H11, TargetOs::Windows),
        CapabilitySupport::SpecifiedNotDelivered
    );
    assert_eq!(
        mac.capability_support(HostControlId::H23, TargetOs::MacOs),
        CapabilitySupport::Unavailable { reason_code: 1123 }
    );
    assert_eq!(
        win.capability_support(HostControlId::H23, TargetOs::Windows),
        CapabilitySupport::Unavailable { reason_code: 1123 }
    );
    assert_eq!(
        mac.capability_support(HostControlId::H26, TargetOs::MacOs),
        CapabilitySupport::Declared
    );
    assert_eq!(
        win.capability_support(HostControlId::H26, TargetOs::Windows),
        CapabilitySupport::Declared
    );
    assert_eq!(
        mac.capability_support(HostControlId::H15, TargetOs::MacOs),
        CapabilitySupport::NotApplicableWithReason { reason_code: 15 }
    );
    assert_eq!(
        mac.capability_support(HostControlId::H19, TargetOs::MacOs),
        CapabilitySupport::NotApplicableWithReason { reason_code: 19 }
    );
    assert_eq!(
        mac.capability_support(HostControlId::H21, TargetOs::MacOs),
        CapabilitySupport::NotApplicableWithReason { reason_code: 21 }
    );
    assert_eq!(
        mac.capability_support(HostControlId::H20, TargetOs::MacOs),
        CapabilitySupport::Unavailable {
            reason_code: reason_codes::H20_MACOS_POLICY_SOURCE_ABSENT
        }
    );
    for value in [
        HostControlId::H10,
        HostControlId::H12,
        HostControlId::H13,
        HostControlId::H14,
        HostControlId::H16,
        HostControlId::H17,
        HostControlId::H18,
        HostControlId::H22,
        HostControlId::H24,
        HostControlId::H25,
    ] {
        assert_eq!(
            mac.capability_support(value, TargetOs::MacOs),
            CapabilitySupport::ImplementedUntested
        );
        assert_eq!(
            win.capability_support(value, TargetOs::Windows),
            CapabilitySupport::ImplementedUntested
        );
    }
    for value in [
        HostControlId::H15,
        HostControlId::H19,
        HostControlId::H20,
        HostControlId::H21,
    ] {
        assert_eq!(
            win.capability_support(value, TargetOs::Windows),
            CapabilitySupport::ImplementedUntested
        );
    }
    assert_eq!(
        mac.capability_support(HostControlId::H10, TargetOs::Other),
        CapabilitySupport::Unavailable {
            reason_code: reason_codes::UNSUPPORTED_OS
        }
    );
}

#[test]
fn blocked_controls_never_execute_a_probe() {
    let mac = RealHostCollector::for_os(TargetOs::MacOs);
    let h11 = mac
        .collect_host_control_raw(HostControlId::H11, false, BUDGET, &CancelToken::default())
        .expect("static support");
    assert_eq!(h11.support, CapabilitySupport::SpecifiedNotDelivered);
    assert_eq!(h11.quality, DataQuality::Unknown);
    assert_eq!(h11.observation_code, 0);
    assert!(h11.raw.is_empty());

    let h23 = mac
        .collect_host_control_raw(HostControlId::H23, false, BUDGET, &CancelToken::default())
        .expect("out of scope");
    assert_eq!(
        h23.support,
        CapabilitySupport::Unavailable { reason_code: 1123 }
    );
    assert_eq!(h23.quality, DataQuality::Unknown);
    assert_eq!(h23.observation_code, 0);
    assert!(h23.raw.is_empty());
    let h26 = mac
        .collect_host_control_raw(HostControlId::H26, false, BUDGET, &CancelToken::default())
        .expect("declared support");
    assert_eq!(h26.support, CapabilitySupport::Declared);
    assert_eq!(h26.quality, DataQuality::Unknown);
    assert_eq!(h26.observation_code, 0);
    assert!(h26.raw.is_empty());
}

#[test]
fn m04_m08_stop_on_zero_budget_and_cancellation() {
    let collector = RealHostCollector::for_os(TargetOs::MacOs);
    assert_eq!(
        collector.collect_host_control(
            HostControlId::H16,
            false,
            ExecutionBudget {
                timeout_ms: 0,
                max_output_bytes: 0
            },
            &CancelToken::default()
        ),
        Err(PortError::BudgetExceeded)
    );
    assert_eq!(
        collector.collect_host_control(
            HostControlId::H16,
            false,
            BUDGET,
            &CancelToken { cancelled: true }
        ),
        Err(PortError::CancelledBySupervisor)
    );
}

#[cfg(target_os = "macos")]
#[test]
fn macos_real_m04_m08_collectors_produce_real_evidence_or_explicit_status() {
    let collector = RealHostCollector::detect();
    assert_eq!(collector.target_os(), TargetOs::MacOs);

    for index in 9..26 {
        let value = control(index);
        let output = collector
            .collect_host_control_raw(value, false, BUDGET, &CancelToken::default())
            .unwrap_or_else(|error| panic!("{value:?} must not fail the baseline: {error:?}"));
        assert_eq!(output.origin, EvidenceOrigin::Real, "{value:?}");
        match value {
            HostControlId::H11 => {
                assert_eq!(output.support, CapabilitySupport::SpecifiedNotDelivered);
                assert_eq!(output.quality, DataQuality::Unknown);
            }
            HostControlId::H23 => {
                assert_eq!(
                    output.support,
                    CapabilitySupport::Unavailable { reason_code: 1123 }
                );
                assert_eq!(output.quality, DataQuality::Unknown);
            }
            HostControlId::H26 => {
                assert_eq!(output.support, CapabilitySupport::Declared);
                assert_eq!(output.quality, DataQuality::Unknown);
            }
            HostControlId::H15 | HostControlId::H19 | HostControlId::H21 => {
                assert!(matches!(
                    output.support,
                    CapabilitySupport::NotApplicableWithReason { .. }
                ));
            }
            HostControlId::H20 => {
                assert!(matches!(
                    output.support,
                    CapabilitySupport::Unavailable { .. }
                ));
            }
            _ => {
                assert_eq!(
                    output.support,
                    CapabilitySupport::ImplementedUntested,
                    "{value:?}"
                );
                assert_ne!(output.quality, DataQuality::Unknown, "{value:?}");
                assert!(!output.raw.is_empty(), "{value:?} must keep raw evidence");
            }
        }
    }
}
