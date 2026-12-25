//! Deterministic crash/restart and health reporting tests (M2-02).
//!
//! Time is a logical millisecond value supplied by the test. The test does not
//! sleep for backoff delays.

use std::sync::atomic::Ordering;
use std::thread;
use std::time::{Duration, Instant};

use platform_contract::service::{ServiceHealth, ServiceId, ServiceState};
use service_supervisor::Supervisor;
use service_supervisor::mock::MockRunner;
use service_supervisor::restart::{RestartDecision, RestartPolicy};

fn wait_for_state(
    supervisor: &mut Supervisor<MockRunner>,
    id: &ServiceId,
    expected: ServiceState,
    now_ms: u64,
) {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let state = match supervisor.refresh(id, now_ms) {
            Ok(state) => state,
            Err(error) => panic!("refresh failed for {id}: {error}"),
        };
        if state == expected {
            return;
        }
        if Instant::now() >= deadline {
            panic!("service {id} did not reach {expected:?} in time");
        }
        thread::sleep(Duration::from_millis(5));
    }
}

fn valid_policy(max_attempts: u32, base_delay_ms: u64, max_delay_ms: u64) -> RestartPolicy {
    match RestartPolicy::new(max_attempts, base_delay_ms, max_delay_ms) {
        Ok(policy) => policy,
        Err(error) => panic!("valid policy rejected: {error}"),
    }
}

#[test]
fn crashed_service_restarts_after_backoff_delay() {
    let service = ServiceId::new("app-service");

    let mut runner = MockRunner::new();
    runner.add_task(service.clone(), |_stop| panic!("first run crash"));
    runner.add_task(service.clone(), |stop| {
        while !stop.load(Ordering::SeqCst) {
            thread::sleep(Duration::from_millis(1));
        }
    });
    let supervisor_runner = runner;
    let mut supervisor =
        Supervisor::with_restart_policy(supervisor_runner, valid_policy(3, 100, 250));
    match supervisor.register(service.clone()) {
        Ok(()) => {}
        Err(error) => panic!("register failed: {error}"),
    }

    // First run fails at logical time 1000.
    match supervisor.start(&service) {
        Ok(()) => {}
        Err(error) => panic!("start failed: {error}"),
    }
    wait_for_state(&mut supervisor, &service, ServiceState::Failed, 1000);
    let health = match supervisor.health(&service) {
        Ok(health) => health,
        Err(error) => panic!("health query failed: {error}"),
    };
    assert_eq!(health, &ServiceHealth::failed("service task panicked", 1));
    let decision = match supervisor.restart_decision(&service) {
        Ok(decision) => decision,
        Err(error) => panic!("decision query failed: {error}"),
    };
    let Some(RestartDecision::RestartAfter {
        attempt,
        delay_ms,
        restart_at_ms,
    }) = decision
    else {
        panic!("expected RestartAfter, got {decision:?}");
    };
    assert_eq!(attempt, 1);
    assert_eq!(delay_ms, 100);
    assert_eq!(restart_at_ms, 1100);
    assert_eq!(decision.map(|d| d.is_due(1099)), Some(false));
    assert_eq!(decision.map(|d| d.is_due(1100)), Some(true));

    // The retry starts at the due time and stays running.
    match supervisor.start(&service) {
        Ok(()) => {}
        Err(error) => panic!("restart failed: {error}"),
    }
    assert_eq!(supervisor.restart_decision(&service), Ok(None));
    assert_eq!(
        supervisor.refresh(&service, 1100),
        Ok(ServiceState::Running)
    );
    assert_eq!(supervisor.health(&service), Ok(&ServiceHealth::running()));

    // The restarted service can be stopped normally.
    match supervisor.stop(&service) {
        Ok(()) => {}
        Err(error) => panic!("stop failed: {error}"),
    }
    assert_eq!(
        supervisor.health(&service).map(|h| h.state),
        Ok(ServiceState::Stopped)
    );
    assert_eq!(supervisor.restart_decision(&service), Ok(None));
}

#[test]
fn repeated_crashes_reach_degraded_mode_and_keep_reason() {
    let service = ServiceId::new("flapping-service");

    let mut runner = MockRunner::new();
    for _ in 0..3 {
        runner.add_task(service.clone(), |_stop| panic!("flapping crash"));
    }
    let mut supervisor = Supervisor::with_restart_policy(runner, valid_policy(2, 100, 250));
    match supervisor.register(service.clone()) {
        Ok(()) => {}
        Err(error) => panic!("register failed: {error}"),
    }

    // Failure 1 at 1000 ms: restart after 100 ms (at 1100 ms).
    match supervisor.start(&service) {
        Ok(()) => {}
        Err(error) => panic!("start failed: {error}"),
    }
    wait_for_state(&mut supervisor, &service, ServiceState::Failed, 1000);
    let health = match supervisor.health(&service) {
        Ok(health) => health,
        Err(error) => panic!("health query failed: {error}"),
    };
    assert_eq!(health.state, ServiceState::Failed);
    assert_eq!(
        health.last_failure.as_deref(),
        Some("service task panicked")
    );
    assert_eq!(health.restart_attempts, 1);
    assert_eq!(
        supervisor.restart_decision(&service),
        Ok(Some(RestartDecision::RestartAfter {
            attempt: 1,
            delay_ms: 100,
            restart_at_ms: 1100,
        }))
    );

    // Failure 2 at 1100 ms: restart after 200 ms (at 1300 ms).
    match supervisor.start(&service) {
        Ok(()) => {}
        Err(error) => panic!("restart 1 failed: {error}"),
    }
    wait_for_state(&mut supervisor, &service, ServiceState::Failed, 1100);
    let health = match supervisor.health(&service) {
        Ok(health) => health,
        Err(error) => panic!("health query failed: {error}"),
    };
    assert_eq!(health.state, ServiceState::Failed);
    assert_eq!(health.restart_attempts, 2);
    assert_eq!(
        supervisor.restart_decision(&service),
        Ok(Some(RestartDecision::RestartAfter {
            attempt: 2,
            delay_ms: 200,
            restart_at_ms: 1300,
        }))
    );

    // Failure 3 at 1300 ms: limit of 2 restarts is exhausted.
    match supervisor.start(&service) {
        Ok(()) => {}
        Err(error) => panic!("restart 2 failed: {error}"),
    }
    wait_for_state(&mut supervisor, &service, ServiceState::Degraded, 1300);
    let health = match supervisor.health(&service) {
        Ok(health) => health,
        Err(error) => panic!("health query failed: {error}"),
    };
    assert_eq!(health.state, ServiceState::Degraded);
    assert_eq!(
        health.last_failure.as_deref(),
        Some("service task panicked")
    );
    assert_eq!(health.restart_attempts, 2);
    let decision = match supervisor.restart_decision(&service) {
        Ok(decision) => decision,
        Err(error) => panic!("decision query failed: {error}"),
    };
    assert_eq!(decision, Some(RestartDecision::Degraded { failures: 3 }));
    let never_due = match decision {
        Some(decision) => !decision.is_due(u64::MAX),
        None => false,
    };
    assert!(never_due);
    assert_eq!(
        supervisor.refresh(&service, u64::MAX),
        Ok(ServiceState::Degraded)
    );
}

#[test]
fn reset_failures_clears_degraded_sequence_for_next_crash() {
    let service = ServiceId::new("recovering-service");

    let mut runner = MockRunner::new();
    runner.add_task(service.clone(), |_stop| panic!("crash before reset"));
    runner.add_task(service.clone(), |stop| {
        while !stop.load(Ordering::SeqCst) {
            thread::sleep(Duration::from_millis(1));
        }
    });
    runner.add_task(service.clone(), |_stop| panic!("crash after reset"));
    let mut supervisor = Supervisor::with_restart_policy(runner, valid_policy(1, 100, 100));
    match supervisor.register(service.clone()) {
        Ok(()) => {}
        Err(error) => panic!("register failed: {error}"),
    }

    // First crash uses the single restart attempt.
    match supervisor.start(&service) {
        Ok(()) => {}
        Err(error) => panic!("start failed: {error}"),
    }
    wait_for_state(&mut supervisor, &service, ServiceState::Failed, 1000);
    assert_eq!(
        supervisor.health(&service).map(|h| h.restart_attempts),
        Ok(1)
    );
    match supervisor.start(&service) {
        Ok(()) => {}
        Err(error) => panic!("restart failed: {error}"),
    }
    assert_eq!(
        supervisor.refresh(&service, 1100),
        Ok(ServiceState::Running)
    );

    // Caller observed the service healthy and resets the failure sequence.
    match supervisor.reset_failures(&service) {
        Ok(()) => {}
        Err(error) => panic!("reset failed: {error}"),
    }

    // The next crash starts again from attempt 1.
    match supervisor.stop(&service) {
        Ok(()) => {}
        Err(error) => panic!("stop failed: {error}"),
    }
    match supervisor.start(&service) {
        Ok(()) => {}
        Err(error) => panic!("start after stop failed: {error}"),
    }
    wait_for_state(&mut supervisor, &service, ServiceState::Failed, 2000);
    let health = match supervisor.health(&service) {
        Ok(health) => health,
        Err(error) => panic!("health query failed: {error}"),
    };
    assert_eq!(health.state, ServiceState::Failed);
    assert_eq!(health.restart_attempts, 1);
    assert_eq!(
        supervisor.restart_decision(&service),
        Ok(Some(RestartDecision::RestartAfter {
            attempt: 1,
            delay_ms: 100,
            restart_at_ms: 2100,
        }))
    );
}
