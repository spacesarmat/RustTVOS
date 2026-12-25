//! Platform-neutral contract primitives.
//! This crate intentionally contains no OS-specific calls.

use serde::{Deserialize, Serialize};

pub mod service;

/// Contract major/minor version. Bump on any breaking wire change.
pub const PLATFORM_CONTRACT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CapabilityStatus {
    Supported,
    Unsupported,
    Restricted,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilityEvidence {
    pub source: String,
    pub verified: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capability<T> {
    pub status: CapabilityStatus,
    pub limits: Option<T>,
    pub evidence: CapabilityEvidence,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlatformError {
    Unsupported,
    PermissionDenied,
    NotFound,
    Busy,
    Timeout,
    InvalidInput,
    Unavailable,
    Internal,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_capability_is_not_treated_as_supported() {
        let capability: Capability<()> = Capability {
            status: CapabilityStatus::Unknown,
            limits: None,
            evidence: CapabilityEvidence {
                source: "not yet probed".into(),
                verified: false,
            },
        };
        assert_ne!(capability.status, CapabilityStatus::Supported);
    }
}
