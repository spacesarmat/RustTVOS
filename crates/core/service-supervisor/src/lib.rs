//! Platform-independent service supervisor.
//!
//! The supervisor keeps lifecycle state and health for a set of services. It
//! starts and stops them through the `ServiceRunner` boundary, records
//! failures and applies the bounded restart/backoff policy from `restart`.
//! Each service can have its own restart policy or no policy at all; a
//! supervisor-wide policy is only the default for `register`. It contains no
//! OS-specific calls. A platform adapter (host mock or Redox process runner)
//! implements `ServiceRunner`.
//!
//! The supervisor has no timer loop. The caller supplies time in milliseconds
//! to `refresh` and starts the service again when `restart_decision` is due.

pub mod mock;
pub mod restart;

use std::collections::BTreeMap;
use std::fmt;

use platform_contract::service::{ServiceHealth, ServiceId, ServiceState};
use restart::{RestartDecision, RestartPolicy, RestartTracker};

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
    restart_policy: Option<RestartPolicy>,
    restart_tracker: Option<RestartTracker>,
    restart_decision: Option<RestartDecision>,
}

impl<H> ServiceRecord<H> {
    fn attempts_used(&self) -> u32 {
        self.restart_tracker
            .as_ref()
            .map(RestartTracker::attempts_used)
            .unwrap_or(0)
    }

    /// Record one failure at `now_ms` and update health and the next action.
    fn note_failure(&mut self, reason: String, now_ms: u64) {
        if let Some(tracker) = self.restart_tracker.as_mut() {
            let decision = tracker.record_failure(now_ms);
            let attempts = tracker.attempts_used();
            self.restart_decision = Some(decision);
            self.health = match decision {
                RestartDecision::RestartAfter { .. } => ServiceHealth::failed(reason, attempts),
                RestartDecision::Degraded { .. } => ServiceHealth::degraded(reason, attempts),
            };
        } else {
            self.restart_decision = None;
            self.health = ServiceHealth::failed(reason, 0);
        }
    }
}

/// Result of one controlled supervisor loop iteration.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TickReport {
    /// Services restarted in this iteration.
    pub restarted: Vec<ServiceId>,
    /// Services that are in `Degraded` state after this iteration.
    pub degraded: Vec<ServiceId>,
    /// Services whose due restart failed to start.
    pub restart_failed: Vec<ServiceId>,
}

/// Supervisor of service lifecycle state and health.
pub struct Supervisor<R: ServiceRunner> {
    runner: R,
    services: BTreeMap<ServiceId, ServiceRecord<R::Handle>>,
    default_restart_policy: Option<RestartPolicy>,
}

impl<R: ServiceRunner> Supervisor<R> {
    /// Create a supervisor without a default restart policy.
    ///
    /// A service registered with `register` has no restart policy. Use
    /// `register_with_policy` to give a service its own policy.
    pub fn new(runner: R) -> Self {
        Self {
            runner,
            services: BTreeMap::new(),
            default_restart_policy: None,
        }
    }

    /// Create a supervisor with a default restart policy for `register`.
    ///
    /// The default applies to services registered with `register` without an
    /// explicit policy. `register_with_policy` overrides it per service,
    /// including `None` to give that service no restart policy.
    pub fn with_restart_policy(runner: R, policy: RestartPolicy) -> Self {
        Self {
            runner,
            services: BTreeMap::new(),
            default_restart_policy: Some(policy),
        }
    }

    /// Register a service with the supervisor default restart policy.
    ///
    /// With `Supervisor::new` the default is `None`; with
    /// `Supervisor::with_restart_policy` the default is that policy.
    pub fn register(&mut self, id: ServiceId) -> Result<(), SupervisorError> {
        let policy = self.default_restart_policy;
        self.register_service(id, policy)
    }

    /// Register a service with its own restart policy, or with no policy when
    /// `policy` is `None`. This overrides the supervisor default.
    pub fn register_with_policy(
        &mut self,
        id: ServiceId,
        policy: Option<RestartPolicy>,
    ) -> Result<(), SupervisorError> {
        self.register_service(id, policy)
    }

    fn register_service(
        &mut self,
        id: ServiceId,
        policy: Option<RestartPolicy>,
    ) -> Result<(), SupervisorError> {
        if self.services.contains_key(&id) {
            return Err(SupervisorError::AlreadyRegistered(id));
        }
        self.services.insert(
            id,
            ServiceRecord {
                handle: None,
                health: ServiceHealth::stopped(),
                restart_policy: policy,
                restart_tracker: policy.map(RestartTracker::new),
                restart_decision: None,
            },
        );
        Ok(())
    }

    /// Restart policy of one registered service, if any.
    pub fn restart_policy(&self, id: &ServiceId) -> Result<Option<RestartPolicy>, SupervisorError> {
        self.services
            .get(id)
            .map(|record| record.restart_policy)
            .ok_or_else(|| SupervisorError::UnknownService(id.clone()))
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
                // A start clears the pending restart action but keeps the
                // failure sequence. The sequence resets on a normal exit, on
                // stop, or through `reset_failures`.
                record.restart_decision = None;
                record.health = ServiceHealth::running();
                Ok(())
            }
            Err(error) => {
                let reason = error.to_string();
                let attempts = record.attempts_used();
                record.handle = None;
                record.health = ServiceHealth::failed(reason.clone(), attempts);
                Err(SupervisorError::StartFailed {
                    id: id.clone(),
                    reason,
                })
            }
        }
    }

    /// Check one service and update its health record.
    ///
    /// `now_ms` is the caller-supplied logical time. A crash advances the
    /// restart tracker and sets `restart_decision`; when the policy limit is
    /// reached the service health becomes `Degraded`. When the service is
    /// observed `Running` for the configured stability window, its failure
    /// sequence resets.
    pub fn refresh(
        &mut self,
        id: &ServiceId,
        now_ms: u64,
    ) -> Result<ServiceState, SupervisorError> {
        let record = self
            .services
            .get_mut(id)
            .ok_or_else(|| SupervisorError::UnknownService(id.clone()))?;
        let Some(handle) = record.handle.as_ref() else {
            return Ok(record.health.state);
        };
        match self.runner.status(id, handle) {
            RunnerStatus::Running => {
                if let Some(tracker) = record.restart_tracker.as_mut() {
                    let _ = tracker.observe_running(now_ms);
                }
                record.health = ServiceHealth::running();
            }
            RunnerStatus::Exited => {
                record.handle = None;
                record.restart_decision = None;
                record.health = ServiceHealth::stopped();
            }
            RunnerStatus::Crashed(reason) => {
                record.handle = None;
                record.note_failure(reason, now_ms);
            }
        }
        Ok(record.health.state)
    }

    /// Run one controlled loop iteration at logical time `now_ms`.
    ///
    /// The caller owns the loop and the clock: it calls `tick` repeatedly with
    /// the current time. One iteration refreshes every service, then starts
    /// every service whose restart decision is due. Start failures advance the
    /// restart tracker and can move a service to `Degraded`. One failing
    /// service does not stop the iteration for other services.
    pub fn tick(&mut self, now_ms: u64) -> TickReport {
        let mut report = TickReport::default();
        let ids: Vec<ServiceId> = self.services.keys().cloned().collect();
        for id in ids {
            let state = match self.refresh(&id, now_ms) {
                Ok(state) => state,
                Err(_) => continue,
            };
            if state == ServiceState::Degraded {
                report.degraded.push(id);
                continue;
            }
            let due = matches!(
                self.restart_decision(&id),
                Ok(Some(decision)) if decision.is_due(now_ms)
            );
            if !due || state != ServiceState::Failed {
                continue;
            }
            match self.start(&id) {
                Ok(()) => report.restarted.push(id),
                Err(SupervisorError::StartFailed { reason, .. }) => {
                    let degraded = match self.services.get_mut(&id) {
                        Some(record) => {
                            record.note_failure(reason, now_ms);
                            record.health.state == ServiceState::Degraded
                        }
                        None => false,
                    };
                    report.restart_failed.push(id.clone());
                    if degraded && !report.degraded.contains(&id) {
                        report.degraded.push(id);
                    }
                }
                Err(_) => report.restart_failed.push(id),
            }
        }
        report
    }

    pub fn health(&self, id: &ServiceId) -> Result<&ServiceHealth, SupervisorError> {
        self.services
            .get(id)
            .map(|record| &record.health)
            .ok_or_else(|| SupervisorError::UnknownService(id.clone()))
    }

    /// Reset the failure sequence of a service.
    ///
    /// Call this after the service has been observed healthy for long enough.
    /// Health state is not changed; it updates on the next `refresh`.
    pub fn reset_failures(&mut self, id: &ServiceId) -> Result<(), SupervisorError> {
        let record = self
            .services
            .get_mut(id)
            .ok_or_else(|| SupervisorError::UnknownService(id.clone()))?;
        if let Some(tracker) = record.restart_tracker.as_mut() {
            tracker.record_success();
        }
        record.restart_decision = None;
        Ok(())
    }

    /// Planned restart action for a service, if any.
    ///
    /// Set after a crash when a restart policy is configured. Cleared on a
    /// successful start, on stop and on normal exit.
    pub fn restart_decision(
        &self,
        id: &ServiceId,
    ) -> Result<Option<RestartDecision>, SupervisorError> {
        self.services
            .get(id)
            .map(|record| record.restart_decision)
            .ok_or_else(|| SupervisorError::UnknownService(id.clone()))
    }

    pub fn stop(&mut self, id: &ServiceId) -> Result<(), SupervisorError> {
        let record = self
            .services
            .get_mut(id)
            .ok_or_else(|| SupervisorError::UnknownService(id.clone()))?;
        let Some(handle) = record.handle.take() else {
            record.restart_decision = None;
            record.health = ServiceHealth::stopped();
            return Ok(());
        };
        match self.runner.stop(id, handle) {
            Ok(()) => {
                if let Some(tracker) = record.restart_tracker.as_mut() {
                    tracker.record_success();
                }
                record.restart_decision = None;
                record.health = ServiceHealth::stopped();
                Ok(())
            }
            Err(error) => {
                let reason = error.to_string();
                let attempts = record.attempts_used();
                record.health = ServiceHealth::failed(reason.clone(), attempts);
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
        assert!(matches!(
            supervisor.restart_decision(&id),
            Err(SupervisorError::UnknownService(_))
        ));
        assert!(matches!(
            supervisor.restart_policy(&id),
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
        assert_eq!(health.restart_attempts, 0);
        assert_eq!(supervisor.restart_decision(&id), Ok(None));
    }

    #[test]
    fn start_failure_keeps_attempts_used() {
        let policy = match RestartPolicy::new(3, 100, 500) {
            Ok(policy) => policy,
            Err(error) => panic!("valid policy rejected: {error}"),
        };
        let mut supervisor = Supervisor::with_restart_policy(FailingRunner, policy);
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
        assert_eq!(health.restart_attempts, 0);
    }
}
