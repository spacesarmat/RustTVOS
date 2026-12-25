//! Deterministic crash/restart test with bounded exponential backoff (M2-02).
//!
//! Time is a logical millisecond value supplied by the test. The test does not
//! sleep for backoff delays.

mod common;

use std::sync::atomic::Ordering;
use std::thread;
use std::time::{Duration, Instant};

use common::MockRunner;
use platform_contract::service::{ServiceId, ServiceState};
use service_supervisor::Supervisor;
use service_supervisor::restart::{RestartDecision, RestartPolicy, RestartTracker};

fn wait_for_state(supervisor: &mut Supervisor<MockRunner>, id: &ServiceId, expected: ServiceState) {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let state = match supervisor.refresh(id) {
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
    let mut supervisor = Supervisor::new(runner);
    match supervisor.register(service.clone()) {
        Ok(()) => {}
        Err(error) => panic!("register failed: {error}"),
    }

    let policy = match RestartPolicy::new(3, 100, 250) {
        Ok(policy) => policy,
        Err(error) => panic!("valid policy rejected: {error}"),
    };
    let mut tracker = RestartTracker::new(policy);

    // First run fails at logical time 1000.
    match supervisor.start(&service) {
        Ok(()) => {}
        Err(error) => panic!("start failed: {error}"),
    }
    wait_for_state(&mut supervisor, &service, ServiceState::Failed);
    let decision = tracker.record_failure(1000);
    let RestartDecision::RestartAfter {
        attempt,
        delay_ms,
        restart_at_ms,
    } = decision
    else {
        panic!("expected RestartAfter, got {decision:?}");
    };
    assert_eq!(attempt, 1);
    assert_eq!(delay_ms, 100);
    assert_eq!(restart_at_ms, 1100);
    assert!(!decision.is_due(1099));
    assert!(decision.is_due(1100));

    // The retry starts at the due time and stays running.
    match supervisor.start(&service) {
        Ok(()) => {}
        Err(error) => panic!("restart failed: {error}"),
    }
    tracker.record_success();
    assert_eq!(supervisor.refresh(&service), Ok(ServiceState::Running));
    assert_eq!(tracker.consecutive_failures(), 0);

    // The restarted service can be stopped normally.
    match supervisor.stop(&service) {
        Ok(()) => {}
        Err(error) => panic!("stop failed: {error}"),
    }
    assert_eq!(
        supervisor.health(&service).map(|h| h.state),
        Ok(ServiceState::Stopped)
    );
}

#[test]
fn repeated_crashes_reach_degraded_mode_and_stop_retries() {
    let policy = match RestartPolicy::new(2, 100, 250) {
        Ok(policy) => policy,
        Err(error) => panic!("valid policy rejected: {error}"),
    };
    let mut tracker = RestartTracker::new(policy);

    let first = tracker.record_failure(1000);
    assert!(matches!(
        first,
        RestartDecision::RestartAfter {
            attempt: 1,
            delay_ms: 100,
            ..
        }
    ));
    let second = tracker.record_failure(1100);
    assert_eq!(
        second,
        RestartDecision::RestartAfter {
            attempt: 2,
            delay_ms: 200,
            restart_at_ms: 1300,
        }
    );
    let third = tracker.record_failure(1300);
    assert_eq!(third, RestartDecision::Degraded { failures: 3 });
    assert!(!third.is_due(u64::MAX));
}
