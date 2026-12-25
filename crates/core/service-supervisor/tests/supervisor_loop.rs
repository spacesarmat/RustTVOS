//! Deterministic test of the controlled supervisor loop on logical time.
//!
//! The test drives `Supervisor::tick` with a logical millisecond value. It
//! uses the host thread mock runner and does not sleep for backoff delays.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use platform_contract::service::{ServiceId, ServiceState};
use service_supervisor::Supervisor;
use service_supervisor::mock::MockRunner;
use service_supervisor::restart::{RestartDecision, RestartPolicy};

fn valid_policy(max_attempts: u32, base_delay_ms: u64, max_delay_ms: u64) -> RestartPolicy {
    match RestartPolicy::new(max_attempts, base_delay_ms, max_delay_ms) {
        Ok(policy) => policy,
        Err(error) => panic!("valid policy rejected: {error}"),
    }
}

fn tick_until_state_with_crash_flag(
    supervisor: &mut Supervisor<MockRunner>,
    id: &ServiceId,
    expected: ServiceState,
    now_ms: u64,
    crash_now: &Arc<AtomicBool>,
) {
    crash_now.store(true, Ordering::SeqCst);
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let _ = supervisor.tick(now_ms);
        let state = match supervisor.health(id) {
            Ok(health) => health.state,
            Err(error) => panic!("health query failed: {error}"),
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

/// Wait until the crashing thread has finished, then tick at `now_ms`.
fn tick_until_state(
    supervisor: &mut Supervisor<MockRunner>,
    id: &ServiceId,
    expected: ServiceState,
    now_ms: u64,
) {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let _ = supervisor.tick(now_ms);
        let state = match supervisor.health(id) {
            Ok(health) => health.state,
            Err(error) => panic!("health query failed: {error}"),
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
fn loop_refreshes_waits_for_due_time_and_restarts_service() {
    let flapping = ServiceId::new("app-service");
    let healthy = ServiceId::new("media-service");

    let mut runner = MockRunner::new();
    runner.add_task(flapping.clone(), |_stop| panic!("first run crash"));
    runner.add_task(flapping.clone(), |stop| {
        while !stop.load(Ordering::SeqCst) {
            thread::sleep(Duration::from_millis(1));
        }
    });
    runner.add_task(healthy.clone(), |stop| {
        while !stop.load(Ordering::SeqCst) {
            thread::sleep(Duration::from_millis(1));
        }
    });
    let mut supervisor = Supervisor::with_restart_policy(runner, valid_policy(2, 100, 250));
    for id in [&flapping, &healthy] {
        match supervisor.register(id.clone()) {
            Ok(()) => {}
            Err(error) => panic!("register failed for {id}: {error}"),
        }
        match supervisor.start(id) {
            Ok(()) => {}
            Err(error) => panic!("start failed for {id}: {error}"),
        }
    }

    // Tick at 1000 ms observes the crash: Failed with reason, 1 attempt,
    // restart scheduled at 1100 ms. Service B is not affected.
    tick_until_state(&mut supervisor, &flapping, ServiceState::Failed, 1000);
    let health = match supervisor.health(&flapping) {
        Ok(health) => health,
        Err(error) => panic!("health query failed: {error}"),
    };
    assert_eq!(
        health.last_failure.as_deref(),
        Some("service task panicked")
    );
    assert_eq!(health.restart_attempts, 1);
    assert_eq!(
        supervisor.restart_decision(&flapping),
        Ok(Some(RestartDecision::RestartAfter {
            attempt: 1,
            delay_ms: 100,
            restart_at_ms: 1100,
        }))
    );

    // Tick at 1099 ms: not due yet, no restart.
    let early = supervisor.tick(1099);
    assert!(early.restarted.is_empty());
    assert!(early.restart_failed.is_empty());
    assert!(early.degraded.is_empty());
    assert_eq!(
        supervisor.health(&flapping).map(|h| h.state),
        Ok(ServiceState::Failed)
    );

    // Tick at 1100 ms: restart is due and starts.
    let due = supervisor.tick(1100);
    assert_eq!(due.restarted, vec![flapping.clone()]);
    assert!(due.restart_failed.is_empty());
    assert!(due.degraded.is_empty());
    assert_eq!(
        supervisor.health(&flapping).map(|h| h.state),
        Ok(ServiceState::Running)
    );
    assert_eq!(supervisor.restart_decision(&flapping), Ok(None));

    // Service B stayed running through all ticks.
    assert_eq!(
        supervisor.health(&healthy).map(|h| h.state),
        Ok(ServiceState::Running)
    );

    for id in [&flapping, &healthy] {
        match supervisor.stop(id) {
            Ok(()) => {}
            Err(error) => panic!("stop failed for {id}: {error}"),
        }
    }
}

#[test]
fn loop_stops_restarting_after_limit_and_reports_degraded() {
    let flapping = ServiceId::new("flapping-service");

    let mut runner = MockRunner::new();
    for _ in 0..3 {
        runner.add_task(flapping.clone(), |_stop| panic!("flapping crash"));
    }
    let mut supervisor = Supervisor::with_restart_policy(runner, valid_policy(2, 100, 250));
    match supervisor.register(flapping.clone()) {
        Ok(()) => {}
        Err(error) => panic!("register failed: {error}"),
    }
    match supervisor.start(&flapping) {
        Ok(()) => {}
        Err(error) => panic!("start failed: {error}"),
    }

    // Failure 1 at 1000 ms -> restart at 1100 ms.
    tick_until_state(&mut supervisor, &flapping, ServiceState::Failed, 1000);
    assert_eq!(
        supervisor.restart_decision(&flapping),
        Ok(Some(RestartDecision::RestartAfter {
            attempt: 1,
            delay_ms: 100,
            restart_at_ms: 1100,
        }))
    );
    let first_restart = supervisor.tick(1100);
    assert_eq!(first_restart.restarted, vec![flapping.clone()]);

    // Failure 2 at 1200 ms -> restart at 1400 ms (delay 200 ms).
    tick_until_state(&mut supervisor, &flapping, ServiceState::Failed, 1200);
    assert_eq!(
        supervisor.restart_decision(&flapping),
        Ok(Some(RestartDecision::RestartAfter {
            attempt: 2,
            delay_ms: 200,
            restart_at_ms: 1400,
        }))
    );
    assert!(supervisor.tick(1399).restarted.is_empty());
    let second_restart = supervisor.tick(1400);
    assert_eq!(second_restart.restarted, vec![flapping.clone()]);

    // Failure 3 at 1500 ms -> limit reached, Degraded, no further restart.
    tick_until_state(&mut supervisor, &flapping, ServiceState::Degraded, 1500);
    let degraded = supervisor.tick(u64::MAX);
    assert!(degraded.restarted.is_empty());
    assert!(degraded.restart_failed.is_empty());
    assert_eq!(degraded.degraded, vec![flapping.clone()]);
    let health = match supervisor.health(&flapping) {
        Ok(health) => health,
        Err(error) => panic!("health query failed: {error}"),
    };
    assert_eq!(health.state, ServiceState::Degraded);
    assert_eq!(
        health.last_failure.as_deref(),
        Some("service task panicked")
    );
    assert_eq!(health.restart_attempts, 2);
    assert_eq!(
        supervisor.restart_decision(&flapping),
        Ok(Some(RestartDecision::Degraded { failures: 3 }))
    );
}

#[test]
fn restart_start_failure_advances_backoff_to_degraded() {
    let service = ServiceId::new("missing-task-service");

    let mut runner = MockRunner::new();
    // Only one task: the retry has no task and fails at start.
    runner.add_task(service.clone(), |_stop| panic!("first run crash"));
    let mut supervisor = Supervisor::with_restart_policy(runner, valid_policy(1, 100, 100));
    match supervisor.register(service.clone()) {
        Ok(()) => {}
        Err(error) => panic!("register failed: {error}"),
    }
    match supervisor.start(&service) {
        Ok(()) => {}
        Err(error) => panic!("start failed: {error}"),
    }

    tick_until_state(&mut supervisor, &service, ServiceState::Failed, 1000);
    let retry = supervisor.tick(1100);
    assert!(retry.restarted.is_empty());
    assert_eq!(retry.restart_failed, vec![service.clone()]);
    assert_eq!(retry.degraded, vec![service.clone()]);
    let health = match supervisor.health(&service) {
        Ok(health) => health,
        Err(error) => panic!("health query failed: {error}"),
    };
    assert_eq!(health.state, ServiceState::Degraded);
    assert_eq!(
        health.last_failure.as_deref(),
        Some("no mock task registered")
    );
    assert_eq!(health.restart_attempts, 1);

    // Later ticks do not try to restart again.
    let later = supervisor.tick(5000);
    assert!(later.restarted.is_empty());
    assert!(later.restart_failed.is_empty());
    assert_eq!(later.degraded, vec![service]);
}

#[test]
fn stable_service_resets_failure_sequence_after_window() {
    let service = ServiceId::new("recovering-service");
    let crash_now = Arc::new(AtomicBool::new(false));
    let crash_flag = Arc::clone(&crash_now);

    let mut runner = MockRunner::new();
    runner.add_task(service.clone(), |_stop| panic!("first crash"));
    runner.add_task(service.clone(), move |_stop| {
        while !crash_flag.load(Ordering::SeqCst) {
            thread::sleep(Duration::from_millis(1));
        }
        panic!("second crash");
    });
    let policy = valid_policy(2, 100, 250).with_stability_window(300);
    let mut supervisor = Supervisor::with_restart_policy(runner, policy);
    match supervisor.register(service.clone()) {
        Ok(()) => {}
        Err(error) => panic!("register failed: {error}"),
    }
    match supervisor.start(&service) {
        Ok(()) => {}
        Err(error) => panic!("start failed: {error}"),
    }

    // Crash 1 at 1000 ms: attempt 1, restart at 1100 ms.
    tick_until_state(&mut supervisor, &service, ServiceState::Failed, 1000);
    assert_eq!(
        supervisor.health(&service).map(|h| h.restart_attempts),
        Ok(1)
    );
    let restart = supervisor.tick(1100);
    assert_eq!(restart.restarted, vec![service.clone()]);

    // Running is first observed at 1200 ms. At 1399 ms only 199 ms passed:
    // the sequence is still active.
    let _ = supervisor.tick(1200);
    let _ = supervisor.tick(1399);
    assert_eq!(
        supervisor.health(&service).map(|h| h.state),
        Ok(ServiceState::Running)
    );

    // At 1500 ms the service has been running for 300 ms: the failure
    // sequence resets, so the next crash is attempt 1 again.
    let _ = supervisor.tick(1500);
    tick_until_state_with_crash_flag(
        &mut supervisor,
        &service,
        ServiceState::Failed,
        1600,
        &crash_now,
    );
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
            restart_at_ms: 1700,
        }))
    );
}

#[test]
fn loop_without_policy_never_restarts() {
    let service = ServiceId::new("plain-service");
    let mut runner = MockRunner::new();
    runner.add_task(service.clone(), |_stop| panic!("crash"));
    let mut supervisor = Supervisor::new(runner);
    match supervisor.register(service.clone()) {
        Ok(()) => {}
        Err(error) => panic!("register failed: {error}"),
    }
    match supervisor.start(&service) {
        Ok(()) => {}
        Err(error) => panic!("start failed: {error}"),
    }
    tick_until_state(&mut supervisor, &service, ServiceState::Failed, 1000);
    let report = supervisor.tick(1_000_000);
    assert!(report.restarted.is_empty());
    assert!(report.degraded.is_empty());
    assert_eq!(
        supervisor.health(&service).map(|h| h.state),
        Ok(ServiceState::Failed)
    );
    assert_eq!(supervisor.restart_decision(&service), Ok(None));
}
