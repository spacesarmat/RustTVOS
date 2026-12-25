//! Redox process runner for the service supervisor.
//!
//! This crate is the Redox adapter behind `service_supervisor::ServiceRunner`.
//! It starts each service as a separate OS process with `std::process::Command`
//! (fork/exec through relibc on Redox), checks its status without blocking and
//! stops it with kill and wait.
//!
//! The crate uses only `std`. It compiles on the host for unit tests and for
//! the `x86_64-unknown-redox` target for the QEMU integration test.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus};
use std::sync::Mutex;

use platform_contract::service::ServiceId;
use service_supervisor::{RunnerError, RunnerStatus, ServiceRunner};

/// Command line of one supervised service process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessCommand {
    program: PathBuf,
    args: Vec<String>,
}

impl ProcessCommand {
    pub fn new(program: impl Into<PathBuf>) -> Self {
        Self {
            program: program.into(),
            args: Vec::new(),
        }
    }

    pub fn arg(mut self, arg: impl Into<String>) -> Self {
        self.args.push(arg.into());
        self
    }

    pub fn program(&self) -> &Path {
        &self.program
    }

    pub fn args(&self) -> &[String] {
        &self.args
    }
}

/// Handle of one running process. The supervisor keeps it opaque.
pub struct ProcessHandle {
    pid: u32,
    child: Mutex<Child>,
}

impl ProcessHandle {
    /// Process identifier of the running child.
    pub fn pid(&self) -> u32 {
        self.pid
    }
}

impl fmt::Debug for ProcessHandle {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ProcessHandle")
            .field("pid", &self.pid)
            .finish_non_exhaustive()
    }
}

/// Redox process runner: maps each `ServiceId` to one command line.
#[derive(Debug, Default)]
pub struct RedoxProcessRunner {
    commands: BTreeMap<ServiceId, ProcessCommand>,
}

impl RedoxProcessRunner {
    pub fn new() -> Self {
        Self::default()
    }

    /// Bind a command line to a service. A duplicate service is an error.
    pub fn register_command(
        &mut self,
        id: ServiceId,
        command: ProcessCommand,
    ) -> Result<(), RunnerError> {
        if self.commands.contains_key(&id) {
            return Err(RunnerError::new(format!(
                "command already registered for service {id}"
            )));
        }
        self.commands.insert(id, command);
        Ok(())
    }
}

fn status_from_exit(status: ExitStatus) -> RunnerStatus {
    status_from_code(status.code())
}

fn status_from_code(code: Option<i32>) -> RunnerStatus {
    match code {
        Some(0) => RunnerStatus::Exited,
        Some(code) => RunnerStatus::Crashed(format!("process exited with code {code}")),
        None => RunnerStatus::Crashed("process ended without an exit code".to_string()),
    }
}

impl ServiceRunner for RedoxProcessRunner {
    type Handle = ProcessHandle;

    fn start(&mut self, id: &ServiceId) -> Result<Self::Handle, RunnerError> {
        let command = self
            .commands
            .get(id)
            .ok_or_else(|| RunnerError::new(format!("no command registered for service {id}")))?;
        let child = Command::new(command.program())
            .args(command.args())
            .spawn()
            .map_err(|error| {
                RunnerError::new(format!(
                    "failed to start {} for service {id}: {error}",
                    command.program().display()
                ))
            })?;
        Ok(ProcessHandle {
            pid: child.id(),
            child: Mutex::new(child),
        })
    }

    fn status(&mut self, _id: &ServiceId, handle: &Self::Handle) -> RunnerStatus {
        let mut child = match handle.child.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        match child.try_wait() {
            Ok(None) => RunnerStatus::Running,
            Ok(Some(status)) => status_from_exit(status),
            Err(error) => RunnerStatus::Crashed(format!("status check failed: {error}")),
        }
    }

    fn stop(&mut self, _id: &ServiceId, handle: Self::Handle) -> Result<(), RunnerError> {
        let pid = handle.pid;
        let mut child = match handle.child.into_inner() {
            Ok(child) => child,
            Err(poisoned) => poisoned.into_inner(),
        };
        if let Err(kill_error) = child.kill() {
            // The process may have exited between the last status check and
            // stop; try_wait tells whether it is already gone.
            match child.try_wait() {
                Ok(Some(_)) => return Ok(()),
                _ => {
                    return Err(RunnerError::new(format!(
                        "failed to kill process {pid}: {kill_error}"
                    )));
                }
            }
        }
        child
            .wait()
            .map(|_| ())
            .map_err(|error| RunnerError::new(format!("failed to wait for process {pid}: {error}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy_command() -> ProcessCommand {
        ProcessCommand::new("/usr/bin/true").arg("--flag")
    }

    #[test]
    fn command_keeps_program_and_args() {
        let command = policy_command();
        assert_eq!(command.program(), Path::new("/usr/bin/true"));
        assert_eq!(command.args(), ["--flag".to_string()]);
    }

    #[test]
    fn duplicate_command_is_rejected() {
        let mut runner = RedoxProcessRunner::new();
        let id = ServiceId::new("worker");
        assert!(
            runner
                .register_command(id.clone(), policy_command())
                .is_ok()
        );
        assert!(runner.register_command(id, policy_command()).is_err());
    }

    #[test]
    fn start_without_command_returns_error() {
        let mut runner = RedoxProcessRunner::new();
        let id = ServiceId::new("missing");
        assert!(runner.start(&id).is_err());
    }

    #[test]
    fn exit_code_maps_to_runner_status() {
        assert_eq!(status_from_code(Some(0)), RunnerStatus::Exited);
        assert_eq!(
            status_from_code(Some(3)),
            RunnerStatus::Crashed("process exited with code 3".to_string())
        );
        assert!(matches!(status_from_code(None), RunnerStatus::Crashed(_)));
    }
}
