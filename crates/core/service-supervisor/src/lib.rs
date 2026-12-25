//! Platform-independent service supervisor.
//!
//! The supervisor keeps lifecycle state for a set of services. It starts and
//! stops them through the `ServiceRunner` boundary and records failures. It
//! contains no OS-specific calls. A platform adapter (host mock or Redox
//! process runner) implements `ServiceRunner`.
//!
//! Restart policy and backoff are pure logic in the `restart` module; the
//! supervisor does not run a timer loop yet.

pub mod restart;

use std::collections::BTreeMap;
use std::fmt;

use platform_contract::service::{ServiceHealth, ServiceId, ServiceState};

/// Outcome of one status check of a running service.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunnerStatus {
    Running,
    Exited,
    Crashed(String),
}

/// Error returned by a `ServiceRunner` implementation at the backend boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunnerError {
    message: String,
}

impl RunnerError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for RunnerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for RunnerError {}

/// Boundary between the supervisor and a concrete service runner.
///
/// The handle is opaque to the supervisor. `status` must not block.
pub trait ServiceRunner {
    type Handle;

    fn start(&mut self, id: &ServiceId) -> Result<Self::Handle, RunnerError>;

    fn status(&mut self, id: &ServiceId, handle: &Self::Handle) -> RunnerStatus;

    fn stop(&mut self, id: &ServiceId, handle: Self::Handle) -> Result<(), RunnerError>;
}

/// Error at the supervisor module boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SupervisorError {
    UnknownService(ServiceId),
    AlreadyRegistered(ServiceId),
    StartFailed { id: ServiceId, reason: String },
    StopFailed { id: ServiceId, reason: String },
}

impl fmt::Display for SupervisorError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownService(id) => write!(formatter, "unknown service: {id}"),
            Self::AlreadyRegistered(id) => write!(formatter, "service already registered: {id}"),
            Self::StartFailed { id, reason } => {
                write!(formatter, "failed to start service {id}: {reason}")
            }
            Self::StopFailed { id, reason } => {
                write!(formatter, "failed to stop service {id}: {reason}")
            }
        }
    }
}

impl std::error::Error for SupervisorError {}

struct ServiceRecord<H> {
    handle: Option<H>,
    health: ServiceHealth,
}

/// Supervisor of service lifecycle state.
pub struct Supervisor<R: ServiceRunner> {
    runner: R,
    services: BTreeMap<ServiceId, ServiceRecord<R::Handle>>,
}

impl<R: ServiceRunner> Supervisor<R> {
    pub fn new(runner: R) -> Self {
        Self {
            runner,
            services: BTreeMap::new(),
        }
    }

    pub fn register(&mut self, id: ServiceId) -> Result<(), SupervisorError> {
        if self.services.contains_key(&id) {
            return Err(SupervisorError::AlreadyRegistered(id));
        }
        self.services.insert(
            id,
            ServiceRecord {
                handle: None,
                health: ServiceHealth::stopped(),
            },
        );
        Ok(())
    }

    pub fn start(&mut self, id: &ServiceId) -> Result<(), SupervisorError> {
        let record = self
            .services
            .get_mut(id)
            .ok_or_else(|| SupervisorError::UnknownService(id.clone()))?;
        record.health = ServiceHealth::starting();
        match self.runner.start(id) {
            Ok(handle) => {
                record.handle = Some(handle);
                record.health = ServiceHealth::running();
                Ok(())
            }
            Err(error) => {
                let reason = error.to_string();
                record.handle = None;
                record.health = ServiceHealth::failed(reason.clone());
                Err(SupervisorError::StartFailed {
                    id: id.clone(),
                    reason,
                })
            }
        }
    }

    /// Check one service and update its health record.
    pub fn refresh(&mut self, id: &ServiceId) -> Result<ServiceState, SupervisorError> {
        let record = self
            .services
            .get_mut(id)
            .ok_or_else(|| SupervisorError::UnknownService(id.clone()))?;
        let Some(handle) = record.handle.as_ref() else {
            return Ok(record.health.state);
        };
        match self.runner.status(id, handle) {
            RunnerStatus::Running => {
                record.health = ServiceHealth::running();
            }
            RunnerStatus::Exited => {
                record.handle = None;
                record.health = ServiceHealth::stopped();
            }
            RunnerStatus::Crashed(reason) => {
                record.handle = None;
                record.health = ServiceHealth::failed(reason);
            }
        }
        Ok(record.health.state)
    }

    pub fn health(&self, id: &ServiceId) -> Result<&ServiceHealth, SupervisorError> {
        self.services
            .get(id)
            .map(|record| &record.health)
            .ok_or_else(|| SupervisorError::UnknownService(id.clone()))
    }

    pub fn stop(&mut self, id: &ServiceId) -> Result<(), SupervisorError> {
        let record = self
            .services
            .get_mut(id)
            .ok_or_else(|| SupervisorError::UnknownService(id.clone()))?;
        let Some(handle) = record.handle.take() else {
            record.health = ServiceHealth::stopped();
            return Ok(());
        };
        match self.runner.stop(id, handle) {
            Ok(()) => {
                record.health = ServiceHealth::stopped();
                Ok(())
            }
            Err(error) => {
                let reason = error.to_string();
                record.health = ServiceHealth::failed(reason.clone());
                Err(SupervisorError::StopFailed {
                    id: id.clone(),
                    reason,
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FailingRunner;

    impl ServiceRunner for FailingRunner {
        type Handle = ();

        fn start(&mut self, _id: &ServiceId) -> Result<Self::Handle, RunnerError> {
            Err(RunnerError::new("spawn failed"))
        }

        fn status(&mut self, _id: &ServiceId, _handle: &Self::Handle) -> RunnerStatus {
            RunnerStatus::Running
        }

        fn stop(&mut self, _id: &ServiceId, _handle: Self::Handle) -> Result<(), RunnerError> {
            Ok(())
        }
    }

    #[test]
    fn unknown_service_is_rejected() {
        let mut supervisor = Supervisor::new(FailingRunner);
        let id = ServiceId::new("missing");
        assert!(matches!(
            supervisor.start(&id),
            Err(SupervisorError::UnknownService(ref unknown)) if unknown == &id
        ));
        assert!(matches!(
            supervisor.health(&id),
            Err(SupervisorError::UnknownService(_))
        ));
    }

    #[test]
    fn start_failure_marks_service_failed() {
        let mut supervisor = Supervisor::new(FailingRunner);
        let id = ServiceId::new("broken");
        assert!(supervisor.register(id.clone()).is_ok());
        assert!(matches!(
            supervisor.start(&id),
            Err(SupervisorError::StartFailed { .. })
        ));
        let health = match supervisor.health(&id) {
            Ok(health) => health,
            Err(error) => panic!("health query failed: {error}"),
        };
        assert_eq!(health.state, ServiceState::Failed);
        assert_eq!(health.last_failure.as_deref(), Some("spawn failed"));
    }
}
