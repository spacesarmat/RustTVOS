//! Service lifecycle primitives shared by supervisors and service contracts.
//!
//! These types are plain data. Serialize them only where a service boundary
//! crosses a process boundary.

use std::fmt;

use serde::{Deserialize, Serialize};

/// Stable identifier of a supervised service.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ServiceId(String);

impl ServiceId {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ServiceId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// Lifecycle state of a supervised service.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ServiceState {
    Stopped,
    Starting,
    Running,
    Failed,
    /// Automatic restarts are exhausted. The supervisor stops retrying.
    Degraded,
}

/// Health record of one supervised service.
///
/// `last_failure` holds the reason of the most recent failure and stays set
/// until the service is started or stopped again. `restart_attempts` is the
/// number of restart attempts used in the current failure sequence, capped at
/// the restart limit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceHealth {
    pub state: ServiceState,
    pub last_failure: Option<String>,
    pub restart_attempts: u32,
}

impl ServiceHealth {
    pub fn stopped() -> Self {
        Self {
            state: ServiceState::Stopped,
            last_failure: None,
            restart_attempts: 0,
        }
    }

    pub fn starting() -> Self {
        Self {
            state: ServiceState::Starting,
            last_failure: None,
            restart_attempts: 0,
        }
    }

    pub fn running() -> Self {
        Self {
            state: ServiceState::Running,
            last_failure: None,
            restart_attempts: 0,
        }
    }

    pub fn failed(reason: impl Into<String>, restart_attempts: u32) -> Self {
        Self {
            state: ServiceState::Failed,
            last_failure: Some(reason.into()),
            restart_attempts,
        }
    }

    pub fn degraded(reason: impl Into<String>, restart_attempts: u32) -> Self {
        Self {
            state: ServiceState::Degraded,
            last_failure: Some(reason.into()),
            restart_attempts,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_health_keeps_failure_reason_and_attempts() {
        let health = ServiceHealth::failed("exit code 1", 2);
        assert_eq!(health.state, ServiceState::Failed);
        assert_eq!(health.last_failure.as_deref(), Some("exit code 1"));
        assert_eq!(health.restart_attempts, 2);
    }

    #[test]
    fn degraded_health_keeps_reason_and_attempts() {
        let health = ServiceHealth::degraded("panic", 5);
        assert_eq!(health.state, ServiceState::Degraded);
        assert_eq!(health.last_failure.as_deref(), Some("panic"));
        assert_eq!(health.restart_attempts, 5);
    }

    #[test]
    fn service_id_exposes_value() {
        let id = ServiceId::new("media-service");
        assert_eq!(id.as_str(), "media-service");
        assert_eq!(id.to_string(), "media-service");
    }
}
