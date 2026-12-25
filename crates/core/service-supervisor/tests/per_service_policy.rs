use std::collections::BTreeMap;

use platform_contract::service::{ServiceId, ServiceState};
use service_supervisor::restart::{RestartDecision, RestartPolicy};
use service_supervisor::{RunnerError, RunnerStatus, ServiceRunner, Supervisor, SupervisorError};

/// Deterministic runner: each service reports a fixed status for every handle.
/// No threads and no sleeping; logical time is supplied by the test.
struct ScriptedRunner {
    statuses: BTreeMap<ServiceId, RunnerStatus>,
    next_handle: u64,
}

impl ScriptedRunner {
    fn new(services: &[(&str, RunnerStatus)]) -> Self {
        let statuses = services
            .iter()
            .map(|(name, status)| (ServiceId::new(*name), status.clone()))
            .collect();
        Self {
            statuses,
            next_handle: 0,
        }
    }
}

impl ServiceRunner for ScriptedRunner {
    type Handle = u64;

    fn start(&mut self, id: &ServiceId) -> Result<Self::Handle, RunnerError> {
        if !self.statuses.contains_key(id) {
            return Err(RunnerError::new(format!("no scripted status for {id}")));
        }
        self.next_handle += 1;
        Ok(self.next_handle)
    }

    fn status(&mut self, id: &ServiceId, _handle: &Self::Handle) -> RunnerStatus {
        self.statuses
            .get(id)
            .cloned()
            .unwrap_or(RunnerStatus::Running)
    }

    fn stop(&mut self, _id: &ServiceId, _handle: Self::Handle) -> Result<(), RunnerError> {
        Ok(())
    }
}

fn policy(max_attempts: u32, base_delay_ms: u64, max_delay_ms: u64) -> RestartPolicy {
    match RestartPolicy::new(max_attempts, base_delay_ms, max_delay_ms) {
        Ok(policy) => policy,
        Err(error) => panic!("valid policy rejected: {error}"),
    }
}

fn crashed() -> RunnerStatus {
    RunnerStatus::Crashed("boom".to_string())
}

fn start_all(supervisor: &mut Supervisor<ScriptedRunner>, ids: &[&ServiceId]) {
    for id in ids {
        match supervisor.start(id) {
            Ok(()) => {}
            Err(error) => panic!("start {id} failed: {error}"),
        }
    }
}

#[test]
fn each_service_uses_its_own_policy_or_none() {
    let fast = ServiceId::new("fast");
    let slow = ServiceId::new("slow");
    let plain = ServiceId::new("plain");

    let fast_policy = policy(3, 100, 400);
    let slow_policy = policy(1, 50, 50);
    let mut supervisor = Supervisor::new(ScriptedRunner::new(&[
        ("fast", crashed()),
        ("slow", crashed()),
        ("plain", crashed()),
    ]));
    assert_eq!(
        supervisor.register_with_policy(fast.clone(), Some(fast_policy)),
        Ok(())
    );
    assert_eq!(
        supervisor.register_with_policy(slow.clone(), Some(slow_policy)),
        Ok(())
    );
    assert_eq!(supervisor.register_with_policy(plain.clone(), None), Ok(()));
    assert_eq!(supervisor.restart_policy(&fast), Ok(Some(fast_policy)));
    assert_eq!(supervisor.restart_policy(&slow), Ok(Some(slow_policy)));
    assert_eq!(supervisor.restart_policy(&plain), Ok(None));
    assert!(matches!(
        supervisor.register_with_policy(fast.clone(), None),
        Err(SupervisorError::AlreadyRegistered(_))
    ));

    start_all(&mut supervisor, &[&fast, &slow, &plain]);

    // All three crash when observed at t=0. fast gets attempt 1 with a 100 ms
    // delay, slow gets attempt 1 with a 50 ms delay, plain has no policy.
    let report = supervisor.tick(0);
    assert!(report.restarted.is_empty());
    assert!(report.degraded.is_empty());
    let fast_health = match supervisor.health(&fast) {
        Ok(health) => health.clone(),
        Err(error) => panic!("health fast: {error}"),
    };
    assert_eq!(fast_health.state, ServiceState::Failed);
    assert_eq!(fast_health.restart_attempts, 1);
    assert_eq!(fast_health.last_failure.as_deref(), Some("boom"));
    assert_eq!(
        supervisor.restart_decision(&fast),
        Ok(Some(RestartDecision::RestartAfter {
            attempt: 1,
            delay_ms: 100,
            restart_at_ms: 100,
        }))
    );
    assert_eq!(
        supervisor.restart_decision(&slow),
        Ok(Some(RestartDecision::RestartAfter {
            attempt: 1,
            delay_ms: 50,
            restart_at_ms: 50,
        }))
    );
    let plain_health = match supervisor.health(&plain) {
        Ok(health) => health.clone(),
        Err(error) => panic!("health plain: {error}"),
    };
    assert_eq!(plain_health.state, ServiceState::Failed);
    assert_eq!(plain_health.restart_attempts, 0);
    assert_eq!(plain_health.last_failure.as_deref(), Some("boom"));
    assert_eq!(supervisor.restart_decision(&plain), Ok(None));

    // Before t=50 no service is due.
    let report = supervisor.tick(49);
    assert!(report.restarted.is_empty());

    // At t=50 only slow is due. fast still waits for t=100.
    let report = supervisor.tick(50);
    assert_eq!(report.restarted, vec![slow.clone()]);
    assert!(report.degraded.is_empty());
    assert_eq!(
        supervisor.health(&slow).map(|health| health.state),
        Ok(ServiceState::Running)
    );
    assert_eq!(supervisor.restart_decision(&slow), Ok(None));
    assert_eq!(
        supervisor.health(&fast).map(|health| health.state),
        Ok(ServiceState::Failed)
    );

    // At t=99 slow crashes again. Its own limit is 1 attempt, so it becomes
    // Degraded while fast still has its pending restart at t=100.
    let report = supervisor.tick(99);
    assert!(report.restarted.is_empty());
    assert_eq!(report.degraded, vec![slow.clone()]);
    let slow_health = match supervisor.health(&slow) {
        Ok(health) => health.clone(),
        Err(error) => panic!("health slow: {error}"),
    };
    assert_eq!(slow_health.state, ServiceState::Degraded);
    assert_eq!(slow_health.restart_attempts, 1);
    assert_eq!(
        supervisor.restart_decision(&slow),
        Ok(Some(RestartDecision::Degraded { failures: 2 }))
    );

    // At t=100 fast is due; slow stays Degraded and plain is never restarted.
    let report = supervisor.tick(100);
    assert_eq!(report.restarted, vec![fast.clone()]);
    assert_eq!(report.degraded, vec![slow.clone()]);
    assert_eq!(
        supervisor.health(&fast).map(|health| health.state),
        Ok(ServiceState::Running)
    );
    assert_eq!(
        supervisor.health(&plain).map(|health| health.state),
        Ok(ServiceState::Failed)
    );

    // fast crashes again at t=101: attempt 2 uses the 200 ms backoff.
    let report = supervisor.tick(101);
    assert!(report.restarted.is_empty());
    assert_eq!(report.degraded, vec![slow.clone()]);
    let fast_health = match supervisor.health(&fast) {
        Ok(health) => health.clone(),
        Err(error) => panic!("health fast: {error}"),
    };
    assert_eq!(fast_health.state, ServiceState::Failed);
    assert_eq!(fast_health.restart_attempts, 2);
    assert_eq!(
        supervisor.restart_decision(&fast),
        Ok(Some(RestartDecision::RestartAfter {
            attempt: 2,
            delay_ms: 200,
            restart_at_ms: 301,
        }))
    );

    // Not due at t=300; restarted at t=301.
    let report = supervisor.tick(300);
    assert!(report.restarted.is_empty());
    let report = supervisor.tick(301);
    assert_eq!(report.restarted, vec![fast.clone()]);
    assert_eq!(report.degraded, vec![slow.clone()]);

    // Third failure at t=302: delay is capped at max_delay_ms = 400.
    let report = supervisor.tick(302);
    assert!(report.restarted.is_empty());
    assert_eq!(report.degraded, vec![slow.clone()]);
    let fast_health = match supervisor.health(&fast) {
        Ok(health) => health.clone(),
        Err(error) => panic!("health fast: {error}"),
    };
    assert_eq!(fast_health.restart_attempts, 3);
    assert_eq!(
        supervisor.restart_decision(&fast),
        Ok(Some(RestartDecision::RestartAfter {
            attempt: 3,
            delay_ms: 400,
            restart_at_ms: 702,
        }))
    );

    let report = supervisor.tick(701);
    assert!(report.restarted.is_empty());
    let report = supervisor.tick(702);
    assert_eq!(report.restarted, vec![fast.clone()]);
    assert_eq!(report.degraded, vec![slow.clone()]);

    // Fourth failure at t=703 reaches fast's limit of 3 attempts.
    let report = supervisor.tick(703);
    assert!(report.restarted.is_empty());
    assert_eq!(report.degraded, vec![fast.clone(), slow.clone()]);
    let fast_health = match supervisor.health(&fast) {
        Ok(health) => health.clone(),
        Err(error) => panic!("health fast: {error}"),
    };
    assert_eq!(fast_health.state, ServiceState::Degraded);
    assert_eq!(fast_health.restart_attempts, 3);
    assert_eq!(
        supervisor.restart_decision(&fast),
        Ok(Some(RestartDecision::Degraded { failures: 4 }))
    );

    // Far future: no further restarts for any service; plain never restarted.
    let report = supervisor.tick(10_000);
    assert!(report.restarted.is_empty());
    assert_eq!(report.degraded, vec![fast.clone(), slow.clone()]);
    assert_eq!(
        supervisor.health(&plain).map(|health| health.state),
        Ok(ServiceState::Failed)
    );
    assert_eq!(
        supervisor
            .health(&plain)
            .map(|health| health.restart_attempts),
        Ok(0)
    );
    assert_eq!(supervisor.restart_decision(&plain), Ok(None));
}

#[test]
fn default_policy_applies_only_to_plain_register() {
    let defaulted = ServiceId::new("defaulted");
    let overridden = ServiceId::new("overridden");
    let none = ServiceId::new("none");

    let default_policy = policy(2, 100, 400);
    let override_policy = policy(1, 10, 10);
    let mut supervisor = Supervisor::with_restart_policy(
        ScriptedRunner::new(&[
            ("defaulted", crashed()),
            ("overridden", crashed()),
            ("none", crashed()),
        ]),
        default_policy,
    );
    assert_eq!(supervisor.register(defaulted.clone()), Ok(()));
    assert_eq!(
        supervisor.register_with_policy(overridden.clone(), Some(override_policy)),
        Ok(())
    );
    assert_eq!(supervisor.register_with_policy(none.clone(), None), Ok(()));
    assert_eq!(
        supervisor.restart_policy(&defaulted),
        Ok(Some(default_policy))
    );
    assert_eq!(
        supervisor.restart_policy(&overridden),
        Ok(Some(override_policy))
    );
    assert_eq!(supervisor.restart_policy(&none), Ok(None));

    start_all(&mut supervisor, &[&defaulted, &overridden, &none]);
    let report = supervisor.tick(0);
    assert!(report.restarted.is_empty());
    assert!(report.degraded.is_empty());
    assert_eq!(
        supervisor.restart_decision(&defaulted),
        Ok(Some(RestartDecision::RestartAfter {
            attempt: 1,
            delay_ms: 100,
            restart_at_ms: 100,
        }))
    );
    assert_eq!(
        supervisor.restart_decision(&overridden),
        Ok(Some(RestartDecision::RestartAfter {
            attempt: 1,
            delay_ms: 10,
            restart_at_ms: 10,
        }))
    );
    assert_eq!(supervisor.restart_decision(&none), Ok(None));

    // overridden uses its own 10 ms delay, not the 100 ms default.
    let report = supervisor.tick(10);
    assert_eq!(report.restarted, vec![overridden.clone()]);

    // Its second crash exceeds its own limit of 1 attempt.
    let report = supervisor.tick(11);
    assert!(report.restarted.is_empty());
    assert_eq!(report.degraded, vec![overridden.clone()]);

    // defaulted restarts with the default policy at t=100.
    let report = supervisor.tick(100);
    assert_eq!(report.restarted, vec![defaulted.clone()]);
    assert_eq!(report.degraded, vec![overridden.clone()]);

    // Explicit None overrides the supervisor default: no restart ever.
    assert_eq!(supervisor.restart_decision(&none), Ok(None));
    let report = supervisor.tick(10_000);
    assert!(report.restarted.is_empty());
    assert_eq!(
        supervisor.health(&none).map(|health| health.state),
        Ok(ServiceState::Failed)
    );
    assert_eq!(
        supervisor
            .health(&none)
            .map(|health| health.restart_attempts),
        Ok(0)
    );
}
