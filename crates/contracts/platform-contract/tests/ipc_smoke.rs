//! IPC smoke test for the `platform-contract` wire boundary.
//!
//! Contracts cross a process boundary as serialized data. These tests check
//! that the public contract types survive a JSON round trip and that the wire
//! shape stays stable. They run on the host; they do not use Redox Schemes or
//! any real IPC channel.

use platform_contract::{
    Capability, CapabilityEvidence, CapabilityStatus, PLATFORM_CONTRACT_VERSION, PlatformError,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct TestDisplayLimits {
    max_width: u32,
    max_height: u32,
    max_refresh_millihz: u32,
}

fn confirmed_display() -> Capability<TestDisplayLimits> {
    Capability {
        status: CapabilityStatus::Supported,
        limits: Some(TestDisplayLimits {
            max_width: 3840,
            max_height: 2160,
            max_refresh_millihz: 60_000,
        }),
        evidence: CapabilityEvidence {
            source: "host test fixture".into(),
            verified: true,
        },
    }
}

#[test]
fn capability_with_limits_round_trips_over_json() {
    let original = confirmed_display();
    let wire = serde_json::to_string(&original).expect("encode capability");
    let decoded: Capability<TestDisplayLimits> =
        serde_json::from_str(&wire).expect("decode capability");

    assert_eq!(decoded, original);
    assert_eq!(
        wire,
        concat!(
            r#"{"status":"Supported","limits":{"max_width":3840,"max_height":2160,"#,
            r#""max_refresh_millihz":60000},"#,
            r#""evidence":{"source":"host test fixture","verified":true}}"#
        )
    );
}

#[test]
fn capability_without_limits_round_trips_over_json() {
    let original: Capability<TestDisplayLimits> = Capability {
        status: CapabilityStatus::Unknown,
        limits: None,
        evidence: CapabilityEvidence {
            source: "not yet probed".into(),
            verified: false,
        },
    };
    let wire = serde_json::to_string(&original).expect("encode capability");
    let decoded: Capability<TestDisplayLimits> =
        serde_json::from_str(&wire).expect("decode capability");

    assert_eq!(decoded, original);
    assert!(wire.contains(r#""limits":null"#));
}

#[test]
fn every_capability_status_round_trips() {
    for status in [
        CapabilityStatus::Supported,
        CapabilityStatus::Unsupported,
        CapabilityStatus::Restricted,
        CapabilityStatus::Unknown,
    ] {
        let wire = serde_json::to_string(&status).expect("encode status");
        let decoded: CapabilityStatus = serde_json::from_str(&wire).expect("decode status");
        assert_eq!(decoded, status);
    }
}

#[test]
fn every_platform_error_round_trips() {
    for error in [
        PlatformError::Unsupported,
        PlatformError::PermissionDenied,
        PlatformError::NotFound,
        PlatformError::Busy,
        PlatformError::Timeout,
        PlatformError::InvalidInput,
        PlatformError::Unavailable,
        PlatformError::Internal,
    ] {
        let wire = serde_json::to_string(&error).expect("encode error");
        let decoded: PlatformError = serde_json::from_str(&wire).expect("decode error");
        assert_eq!(decoded, error);
    }
}

#[test]
fn unknown_extra_field_is_ignored_for_forward_compatibility() {
    let wire = r#"{
        "status": "Restricted",
        "limits": null,
        "evidence": {"source": "policy", "verified": true},
        "added_in_minor_version": 123
    }"#;
    let decoded: Capability<TestDisplayLimits> =
        serde_json::from_str(wire).expect("unknown field must be ignored");

    assert_eq!(decoded.status, CapabilityStatus::Restricted);
    assert!(decoded.evidence.verified);
}

#[test]
fn missing_optional_limits_field_decodes_to_none() {
    let wire = r#"{
        "status": "Unsupported",
        "evidence": {"source": "probe", "verified": true}
    }"#;
    let decoded: Capability<TestDisplayLimits> =
        serde_json::from_str(wire).expect("missing optional field must decode");

    assert_eq!(decoded.limits, None);
    assert_eq!(decoded.status, CapabilityStatus::Unsupported);
}

#[test]
fn contract_version_is_declared_and_non_empty() {
    assert_eq!(PLATFORM_CONTRACT_VERSION, "0.1.0");
}
