//! Host-side mock runner for supervisor tests and local harnesses.
//!
//! One service task runs on one thread. Each `start` takes the next queued
//! task for the service. A panic inside a task is caught and reported as
//! `RunnerStatus::Crashed`. This is a model backend: it does not prove
//! OS-level process isolation on Redox.

use std::collections::{BTreeMap, VecDeque};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

use platform_contract::service::ServiceId;

use crate::{RunnerError, RunnerStatus, ServiceRunner};

type Task = Box<dyn FnOnce(Arc<AtomicBool>) + Send + 'static>;

struct SharedState {
    status: Mutex<RunnerStatus>,
    stop: Arc<AtomicBool>,
}

/// Opaque handle of one running mock task.
pub struct MockHandle {
    shared: Arc<SharedState>,
    join: Option<JoinHandle<()>>,
}

/// Host-side mock runner. One task runs on one thread.
///
/// Each `start` pops the next queued task for the service. The task receives
/// a stop flag: `stop` sets it and joins the thread. A task that returns
/// normally reports `Exited`; a task that panics reports `Crashed`.
#[derive(Default)]
pub struct MockRunner {
    tasks: BTreeMap<ServiceId, VecDeque<Task>>,
}

impl MockRunner {
    pub fn new() -> Self {
        Self::default()
    }

    /// Queue one task for the next `start` of `id`.
    pub fn add_task(&mut self, id: ServiceId, task: impl FnOnce(Arc<AtomicBool>) + Send + 'static) {
        self.tasks.entry(id).or_default().push_back(Box::new(task));
    }
}

impl ServiceRunner for MockRunner {
    type Handle = MockHandle;

    fn start(&mut self, id: &ServiceId) -> Result<Self::Handle, RunnerError> {
        let Some(task) = self.tasks.get_mut(id).and_then(VecDeque::pop_front) else {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_without_task_returns_error() {
        let mut runner = MockRunner::new();
        let id = ServiceId::new("missing-task");
        assert!(runner.start(&id).is_err());
    }

    #[test]
    fn default_runner_has_no_tasks() {
        let mut runner = MockRunner::default();
        let id = ServiceId::new("missing-task");
        assert!(runner.start(&id).is_err());
    }
}
