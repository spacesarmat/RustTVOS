//! Crash isolation test for the service supervisor (M2-01).
//!
//! Uses a host-side mock runner built on `std::thread`. This is a model test
//! of supervisor logic. It does not prove OS-level process isolation on Redox.

use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use platform_contract::service::{ServiceId, ServiceState};
use service_supervisor::{RunnerError, RunnerStatus, ServiceRunner, Supervisor, SupervisorError};

type Task = Box<dyn FnOnce(Arc<AtomicBool>) + Send + 'static>;

struct SharedState {
    status: Mutex<RunnerStatus>,
    stop: Arc<AtomicBool>,
}

struct MockHandle {
    shared: Arc<SharedState>,
    join: Option<JoinHandle<()>>,
}

/// Host-side mock runner. One task runs on one thread.
struct MockRunner {
    tasks: BTreeMap<ServiceId, Task>,
}

impl MockRunner {
    fn new() -> Self {
        Self {
            tasks: BTreeMap::new(),
        }
    }

    fn add_task(&mut self, id: ServiceId, task: impl FnOnce(Arc<AtomicBool>) + Send + 'static) {
        self.tasks.insert(id, Box::new(task));
    }
}

impl ServiceRunner for MockRunner {
    type Handle = MockHandle;

    fn start(&mut self, id: &ServiceId) -> Result<Self::Handle, RunnerError> {
        let Some(task) = self.tasks.remove(id) else {
            return Err(RunnerError::new("no mock task registered"));
        };
        let shared = Arc::new(SharedState {
            status: Mutex::new(RunnerStatus::Running),
            stop: Arc::new(AtomicBool::new(false)),
        });
        let thread_shared = Arc::clone(&shared);
        let thread_stop = Arc::clone(&shared.stop);
        let join = thread::Builder::new()
            .name(format!("mock-{id}"))
            .spawn(move || {
                let outcome = catch_unwind(AssertUnwindSafe(|| task(thread_stop)));
                let mut status = match thread_shared.status.lock() {
                    Ok(guard) => guard,
                    Err(poisoned) => poisoned.into_inner(),
                };
                match outcome {
                    Ok(()) => {
                        if *status == RunnerStatus::Running {
                            *status = RunnerStatus::Exited;
                        }
                    }
                    Err(_) => {
                        *status = RunnerStatus::Crashed("service task panicked".to_string());
                    }
                }
            })
            .map_err(|error| RunnerError::new(error.to_string()))?;
        Ok(MockHandle {
            shared,
            join: Some(join),
        })
    }

    fn status(&mut self, _id: &ServiceId, handle: &Self::Handle) -> RunnerStatus {
        match handle.shared.status.lock() {
            Ok(status) => status.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        }
    }

    fn stop(&mut self, _id: &ServiceId, handle: Self::Handle) -> Result<(), RunnerError> {
        handle.shared.stop.store(true, Ordering::SeqCst);
        let mut handle = handle;
        if let Some(join) = handle.join.take() {
            join.join()
                .map_err(|_| RunnerError::new("mock service thread panicked"))?;
        }
        Ok(())
    }
}

fn health_state(
    supervisor: &Supervisor<MockRunner>,
    id: &ServiceId,
) -> (ServiceState, Option<String>) {
    match supervisor.health(id) {
        Ok(health) => (health.state, health.last_failure.clone()),
        Err(error) => panic!("health query failed for {id}: {error}"),
    }
}

#[test]
fn crash_of_one_service_does_not_affect_other_services() {
    let crashing = ServiceId::new("app-service");
    let healthy = ServiceId::new("media-service");
    let later = ServiceId::new("settings-service");

    let mut runner = MockRunner::new();
    runner.add_task(crashing.clone(), |_stop| panic!("simulated crash"));
    runner.add_task(healthy.clone(), |stop| {
        while !stop.load(Ordering::SeqCst) {
            thread::sleep(Duration::from_millis(1));
        }
    });
    runner.add_task(later.clone(), |_stop| {});

    let mut supervisor = Supervisor::new(runner);
    for id in [&crashing, &healthy] {
        match supervisor.register(id.clone()) {
            Ok(()) => {}
            Err(error) => panic!("register failed for {id}: {error}"),
        }
    }
    for id in [&crashing, &healthy] {
        match supervisor.start(id) {
            Ok(()) => {}
            Err(error) => panic!("start failed for {id}: {error}"),
        }
    }

    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let state = match supervisor.refresh(&crashing) {
            Ok(state) => state,
            Err(error) => panic!("refresh failed: {error}"),
        };
        if state == ServiceState::Failed {
            break;
        }
        if Instant::now() >= deadline {
            panic!("crashing service did not fail in time");
        }
        thread::sleep(Duration::from_millis(5));
    }

    let (crashing_state, crashing_failure) = health_state(&supervisor, &crashing);
    assert_eq!(crashing_state, ServiceState::Failed);
    assert_eq!(crashing_failure.as_deref(), Some("service task panicked"));

    let healthy_state = match supervisor.refresh(&healthy) {
        Ok(state) => state,
        Err(error) => panic!("refresh failed for healthy service: {error}"),
    };
    assert_eq!(healthy_state, ServiceState::Running);
    let (healthy_health, healthy_failure) = health_state(&supervisor, &healthy);
    assert_eq!(healthy_health, ServiceState::Running);
    assert_eq!(healthy_failure, None);

    // The supervisor still works after the crash: it can start a new service.
    match supervisor.register(later.clone()) {
        Ok(()) => {}
        Err(error) => panic!("register failed for later service: {error}"),
    }
    match supervisor.start(&later) {
        Ok(()) => {}
        Err(error) => panic!("start failed for later service: {error}"),
    }
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let state = match supervisor.refresh(&later) {
            Ok(state) => state,
            Err(error) => panic!("refresh failed for later service: {error}"),
        };
        if state == ServiceState::Stopped {
            break;
        }
        if Instant::now() >= deadline {
            panic!("later service did not finish in time");
        }
        thread::sleep(Duration::from_millis(5));
    }

    match supervisor.stop(&healthy) {
        Ok(()) => {}
        Err(error) => panic!("stop failed for healthy service: {error}"),
    }
    let (stopped_state, stopped_failure) = health_state(&supervisor, &healthy);
    assert_eq!(stopped_state, ServiceState::Stopped);
    assert_eq!(stopped_failure, None);
}

#[test]
fn stop_of_unknown_service_returns_error() {
    let mut supervisor = Supervisor::new(MockRunner::new());
    let id = ServiceId::new("missing");
    assert!(matches!(
        supervisor.stop(&id),
        Err(SupervisorError::UnknownService(ref unknown)) if unknown == &id
    ));
}
