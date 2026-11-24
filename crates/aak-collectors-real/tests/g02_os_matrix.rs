//! G-02: every host/network/remediation adapter declares an explicit OS status; no untested
//! adapter claims `AVAILABLE_VERIFIED`.

use aak_adapters_sim::SimNetworkHostRemediationAdapter;
use aak_collectors_real::RealHostCollector;
use aak_ports::{
    CancelToken, CapabilitySupport, EcRemediationId, EnvironmentMode, ExecutionBudget,
    HostCollectorPort, HostControlId, PortError, RemediationPort, TargetOs,
};

const BUDGET: ExecutionBudget = ExecutionBudget {
    timeout_ms: 2_000,
    max_output_bytes: 65_536,
};

fn assert_declared(support: CapabilitySupport, context: &str) {
    assert!(
        !matches!(support, CapabilitySupport::AvailableVerified),
        "{context} must not claim AVAILABLE_VERIFIED without a reference-config run"
    );
    if let CapabilitySupport::NotApplicableWithReason { reason_code } = support {
        assert!(reason_code > 0, "{context} N/A reason must be explicit");
    }
    if let CapabilitySupport::Unavailable { reason_code } = support {
        assert!(
            reason_code > 0,
            "{context} unavailable reason must be explicit"
        );
    }
}

#[test]
fn host_adapters_declare_a_status_for_all_26_controls_on_both_os() {
    let mac = RealHostCollector::for_os(TargetOs::MacOs);
    let win = RealHostCollector::for_os(TargetOs::Windows);
    let sim = SimNetworkHostRemediationAdapter::new(EnvironmentMode::Test, TargetOs::MacOs, 0);
    for index in 0..26u8 {
        let control = HostControlId::from_index(index).expect("control");
        let mac_support = mac.capability_support(control, TargetOs::MacOs);
        let win_support = win.capability_support(control, TargetOs::Windows);
        let sim_support = sim.capability_support(control, TargetOs::MacOs);
        assert_declared(mac_support, "real macOS");
        assert_declared(win_support, "real Windows");
        assert_declared(sim_support, "simulated host");
        let sim_windows = sim.capability_support(control, TargetOs::Windows);
        if control == HostControlId::H02 {
            assert_eq!(sim_windows, CapabilitySupport::SpecifiedNotDelivered);
        } else {
            assert_eq!(sim_windows, CapabilitySupport::SimulatedTestOnly);
        }
    }
    assert_eq!(
        mac.capability_support(HostControlId::H02, TargetOs::MacOs),
        CapabilitySupport::ImplementedUntested
    );
    assert_eq!(
        win.capability_support(HostControlId::H02, TargetOs::Windows),
        CapabilitySupport::ImplementedUntested
    );
    assert_eq!(
        mac.capability_support(HostControlId::H03, TargetOs::MacOs),
        CapabilitySupport::Unavailable { reason_code: 30 }
    );
    assert_eq!(
        mac.capability_support(HostControlId::H15, TargetOs::MacOs),
        CapabilitySupport::NotApplicableWithReason { reason_code: 15 }
    );
}

#[test]
fn remediation_adapters_declare_simulated_or_specified_never_verified() {
    let sim = SimNetworkHostRemediationAdapter::new(EnvironmentMode::Test, TargetOs::MacOs, 0);
    for remediation in [
        EcRemediationId::Rem01EnableFirewall,
        EcRemediationId::Rem02EnableRealtimeAv,
        EcRemediationId::Rem04DisableGuestAccount,
        EcRemediationId::Rem06RestrictInboundRule,
    ] {
        assert_eq!(
            sim.remediation_support(remediation, TargetOs::Windows),
            CapabilitySupport::SimulatedTestOnly
        );
    }
    for remediation in [
        EcRemediationId::Rem03SessionLockTimeout,
        EcRemediationId::Rem05DisableExposedService,
    ] {
        assert_eq!(
            sim.remediation_support(remediation, TargetOs::Windows),
            CapabilitySupport::SpecifiedNotDelivered
        );
    }
}

#[test]
fn collectors_stop_on_zero_budget_and_cancellation() {
    let collector = RealHostCollector::for_os(TargetOs::MacOs);
    assert_eq!(
        collector.collect_host_control(
            HostControlId::H05,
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
            HostControlId::H05,
            false,
            BUDGET,
            &CancelToken { cancelled: true }
        ),
        Err(PortError::CancelledBySupervisor)
    );
}
