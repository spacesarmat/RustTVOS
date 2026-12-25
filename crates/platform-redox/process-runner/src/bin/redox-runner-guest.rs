//! Guest self-test for the Redox process runner.
//!
//! Without `--child`, the binary runs the supervisor integration check inside
//! Redox and prints `RUNNER_SELFTEST_PASS` or `RUNNER_SELFTEST_FAIL: <reason>`.
//! With `--child <mode> [log]`, the same binary acts as a child process:
//! `crash` appends its pid to `log` and exits with code 3, `exit0` exits
//! normally, and `sleep` or `stop` stay alive until killed.

use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::process;
use std::thread;
use std::time::{Duration, Instant};

use platform_contract::service::{ServiceId, ServiceState};
use redox_process_runner::{ProcessCommand, RedoxProcessRunner};
use service_supervisor::Supervisor;
use service_supervisor::restart::{RestartDecision, RestartPolicy};

const CRASH_LOG: &str = "/tmp/redox-runner-crash.log";
const ONCE_LOG: &str = "/tmp/redox-runner-once.log";
const PLAIN_LOG: &str = "/tmp/redox-runner-plain.log";
const STEP_TIMEOUT: Duration = Duration::from_secs(5);

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.get(1).map(String::as_str) == Some("--child") {
        run_child(&args[1..]);
    }
    if let Err(error) = run_selftest() {
        println!("RUNNER_SELFTEST_FAIL: {error}");
        process::exit(1);
    }
    println!("RUNNER_SELFTEST_PASS");
}

fn run_child(args: &[String]) {
    let mode = args.get(1).map(String::as_str).unwrap_or("");
    match mode {
        "crash" => {
            let log = args.get(2).map(String::as_str).unwrap_or(CRASH_LOG);
            println!("CHILD_CRASH_START pid={}", process::id());
            append_pid(log);
            process::exit(3);
        }
        "exit0" => {
            println!("CHILD_EXIT0 pid={}", process::id());
            process::exit(0);
        }
        "sleep" => {
            println!("CHILD_SLEEP pid={}", process::id());
            loop {
                thread::sleep(Duration::from_millis(50));
            }
        }
        "stop" => {
            println!("CHILD_STOP pid={}", process::id());
            loop {
                thread::sleep(Duration::from_millis(50));
            }
        }
        _ => {
            println!("CHILD_UNKNOWN_MODE pid={} mode={mode}", process::id());
            process::exit(64);
        }
    }
}

fn append_pid(path: &str) {
    let mut file = match OpenOptions::new().create(true).append(true).open(path) {
        Ok(file) => file,
        Err(error) => {
            println!("CHILD_LOG_FAIL: {error}");
            return;
        }
    };
    let _ = writeln!(file, "{}", process::id());
}

fn command(program: &str, child_mode: &str, log: Option<&str>) -> ProcessCommand {
    let mut command = ProcessCommand::new(program).arg("--child").arg(child_mode);
    if let Some(log) = log {
        command = command.arg(log);
    }
    command
}

fn now_ms(origin: Instant) -> u64 {
    origin.elapsed().as_millis() as u64
}

fn wait_for_state(
    supervisor: &mut Supervisor<RedoxProcessRunner>,
    id: &ServiceId,
    expected: ServiceState,
    origin: Instant,
) -> Result<(), String> {
    let deadline = Instant::now() + STEP_TIMEOUT;
    loop {
        let now = now_ms(origin);
        let state = supervisor
            .refresh(id, now)
            .map_err(|error| format!("refresh {id} failed: {error}"))?;
        if state == expected {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(format!(
                "service {id} did not reach {expected:?}, last {state:?}"
            ));
        }
        thread::sleep(Duration::from_millis(25));
    }
}

fn tick_until_restarted(
    supervisor: &mut Supervisor<RedoxProcessRunner>,
    id: &ServiceId,
    origin: Instant,
) -> Result<(), String> {
    let deadline = Instant::now() + STEP_TIMEOUT;
    loop {
        let report = supervisor.tick(now_ms(origin));
        if report.restarted.contains(id) {
            return Ok(());
        }
        if report.restart_failed.contains(id) {
            return Err(format!("restart of {id} failed"));
        }
        if Instant::now() >= deadline {
            return Err(format!("{id} was not restarted in time"));
        }
        thread::sleep(Duration::from_millis(25));
    }
}

fn read_pids(path: &str) -> Result<Vec<String>, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("read {path}: {error}"))?;
    Ok(text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect())
}

fn run_selftest() -> Result<(), String> {
    println!("RUNNER_SELFTEST_BEGIN");
    let _ = fs::remove_file(CRASH_LOG);
    let _ = fs::remove_file(ONCE_LOG);
    let _ = fs::remove_file(PLAIN_LOG);
    let program = env::current_exe()
        .map_err(|error| format!("current_exe failed: {error}"))?
        .to_string_lossy()
        .into_owned();
    println!("RUNNER_PROGRAM {program}");

    let crasher = ServiceId::new("crasher");
    let sleeper = ServiceId::new("sleeper");
    let exiter = ServiceId::new("exiter");
    let stopper = ServiceId::new("stopper");
    let once = ServiceId::new("once");
    let plain = ServiceId::new("plain");

    let mut runner = RedoxProcessRunner::new();
    runner
        .register_command(crasher.clone(), command(&program, "crash", Some(CRASH_LOG)))
        .map_err(|error| format!("register crasher: {error}"))?;
    runner
        .register_command(sleeper.clone(), command(&program, "sleep", None))
        .map_err(|error| format!("register sleeper: {error}"))?;
    runner
        .register_command(exiter.clone(), command(&program, "exit0", None))
        .map_err(|error| format!("register exiter: {error}"))?;
    runner
        .register_command(stopper.clone(), command(&program, "stop", None))
        .map_err(|error| format!("register stopper: {error}"))?;
    runner
        .register_command(once.clone(), command(&program, "crash", Some(ONCE_LOG)))
        .map_err(|error| format!("register once: {error}"))?;
    runner
        .register_command(plain.clone(), command(&program, "crash", Some(PLAIN_LOG)))
        .map_err(|error| format!("register plain: {error}"))?;

    let crash_policy =
        RestartPolicy::new(2, 100, 400).map_err(|error| format!("invalid policy: {error}"))?;
    let once_policy =
        RestartPolicy::new(1, 50, 50).map_err(|error| format!("invalid once policy: {error}"))?;
    let mut supervisor = Supervisor::new(runner);
    let origin = Instant::now();
    let policy_for = |id: &ServiceId| -> Option<RestartPolicy> {
        match id {
            _ if id == &crasher => Some(crash_policy),
            _ if id == &exiter => Some(crash_policy),
            _ if id == &once => Some(once_policy),
            _ => None,
        }
    };
    for id in [&crasher, &sleeper, &exiter, &stopper, &once, &plain] {
        supervisor
            .register_with_policy(id.clone(), policy_for(id))
            .map_err(|error| format!("register {id}: {error}"))?;
    }
    if supervisor.restart_policy(&crasher) != Ok(Some(crash_policy))
        || supervisor.restart_policy(&once) != Ok(Some(once_policy))
        || supervisor.restart_policy(&plain) != Ok(None)
        || supervisor.restart_policy(&sleeper) != Ok(None)
    {
        return Err("per-service restart policy was not stored".to_string());
    }
    for id in [&crasher, &sleeper, &exiter, &stopper] {
        supervisor
            .start(id)
            .map_err(|error| format!("start {id}: {error}"))?;
    }
    println!("RUNNER_STARTED");

    // A process that exits with code 0 is a normal exit, not a crash, even
    // when its policy allows restarts.
    wait_for_state(&mut supervisor, &exiter, ServiceState::Stopped, origin)?;
    if supervisor
        .restart_decision(&exiter)
        .map_err(|error| format!("decision exiter: {error}"))?
        .is_some()
    {
        return Err("normal exit produced a restart decision".to_string());
    }
    println!("NORMAL_EXIT_PASS");

    // Crash 1: one child process dies with code 3. The supervisor marks it
    // Failed while the sleeper process is still Running in its own process.
    wait_for_state(&mut supervisor, &crasher, ServiceState::Failed, origin)?;
    let crasher_health = supervisor
        .health(&crasher)
        .map_err(|error| format!("health crasher: {error}"))?
        .clone();
    let reason = crasher_health.last_failure.unwrap_or_default();
    if !reason.contains("code 3") {
        return Err(format!("crash reason does not name exit code 3: {reason}"));
    }
    if crasher_health.restart_attempts != 1 {
        return Err(format!(
            "expected 1 restart attempt, got {}",
            crasher_health.restart_attempts
        ));
    }
    let sleeper_state = supervisor
        .refresh(&sleeper, now_ms(origin))
        .map_err(|error| format!("refresh sleeper: {error}"))?;
    if sleeper_state != ServiceState::Running {
        return Err(format!("sleeper is {sleeper_state:?}, expected Running"));
    }
    let first_pids = read_pids(CRASH_LOG)?;
    if first_pids.len() != 1 {
        return Err(format!(
            "crash log should have 1 pid after first crash, got {}",
            first_pids.len()
        ));
    }
    println!(
        "CRASH_ISOLATION_PASS crasher_pid={} sleeper_running=true",
        first_pids[0]
    );

    // Real restart: the supervisor tick starts a new process when the
    // backoff delay is due. The new process crashes again with a new pid.
    tick_until_restarted(&mut supervisor, &crasher, origin)?;
    wait_for_state(&mut supervisor, &crasher, ServiceState::Failed, origin)?;
    let second_pids = read_pids(CRASH_LOG)?;
    if second_pids.len() != 2 {
        return Err(format!(
            "crash log should have 2 pids after restart, got {}",
            second_pids.len()
        ));
    }
    if second_pids[0] == second_pids[1] {
        return Err(format!("restart reused pid {}", second_pids[0]));
    }
    let decision = supervisor
        .restart_decision(&crasher)
        .map_err(|error| format!("decision crasher: {error}"))?;
    if !matches!(
        decision,
        Some(RestartDecision::RestartAfter { attempt: 2, .. })
    ) {
        return Err(format!("unexpected restart decision: {decision:?}"));
    }
    println!(
        "RESTART_PASS first_pid={} second_pid={}",
        second_pids[0], second_pids[1]
    );

    // Planned stop ends live processes; a service without a policy is stop
    // capable too.
    let stopper_state = supervisor
        .refresh(&stopper, now_ms(origin))
        .map_err(|error| format!("refresh stopper: {error}"))?;
    if stopper_state != ServiceState::Running {
        return Err(format!("stopper is {stopper_state:?}, expected Running"));
    }
    supervisor
        .stop(&stopper)
        .map_err(|error| format!("stop stopper: {error}"))?;
    let stopped = supervisor
        .health(&stopper)
        .map_err(|error| format!("health stopper: {error}"))?
        .clone();
    if stopped.state != ServiceState::Stopped {
        return Err(format!(
            "stopper state is {:?}, expected Stopped",
            stopped.state
        ));
    }
    supervisor
        .stop(&sleeper)
        .map_err(|error| format!("stop sleeper: {error}"))?;
    println!("STOP_PASS");

    // Per-service policies: start `once` (own policy, limit 1, 50 ms delay)
    // and `plain` (no policy) in the same supervisor.
    for id in [&once, &plain] {
        supervisor
            .start(id)
            .map_err(|error| format!("start {id}: {error}"))?;
    }
    wait_for_state(&mut supervisor, &once, ServiceState::Failed, origin)?;
    let once_decision = supervisor
        .restart_decision(&once)
        .map_err(|error| format!("decision once: {error}"))?;
    match once_decision {
        Some(RestartDecision::RestartAfter {
            attempt: 1,
            delay_ms: 50,
            ..
        }) => {}
        other => return Err(format!("unexpected once decision: {other:?}")),
    }
    wait_for_state(&mut supervisor, &plain, ServiceState::Failed, origin)?;
    let plain_health = supervisor
        .health(&plain)
        .map_err(|error| format!("health plain: {error}"))?
        .clone();
    if plain_health.state != ServiceState::Failed || plain_health.restart_attempts != 0 {
        return Err(format!(
            "plain health is {:?} with {} attempts, expected Failed with 0",
            plain_health.state, plain_health.restart_attempts
        ));
    }
    if supervisor
        .restart_decision(&plain)
        .map_err(|error| format!("decision plain: {error}"))?
        .is_some()
    {
        return Err("service without policy got a restart decision".to_string());
    }

    tick_until_restarted(&mut supervisor, &once, origin)?;
    wait_for_state(&mut supervisor, &once, ServiceState::Degraded, origin)?;
    let once_health = supervisor
        .health(&once)
        .map_err(|error| format!("health once: {error}"))?
        .clone();
    if once_health.state != ServiceState::Degraded || once_health.restart_attempts != 1 {
        return Err(format!(
            "once health is {:?} with {} attempts, expected Degraded with 1",
            once_health.state, once_health.restart_attempts
        ));
    }
    let once_decision = supervisor
        .restart_decision(&once)
        .map_err(|error| format!("decision once: {error}"))?;
    if !matches!(
        once_decision,
        Some(RestartDecision::Degraded { failures: 2 })
    ) {
        return Err(format!(
            "unexpected once degraded decision: {once_decision:?}"
        ));
    }
    let once_pids = read_pids(ONCE_LOG)?;
    if once_pids.len() != 2 || once_pids[0] == once_pids[1] {
        return Err(format!("once crash pids are unexpected: {once_pids:?}"));
    }
    println!(
        "PER_SERVICE_POLICY_PASS once_pids={}->{} once_attempts=1 once_degraded=true",
        once_pids[0], once_pids[1]
    );

    // Advance logical time far ahead while refreshing `plain`: it must stay
    // Failed with zero attempts and one process in its log (never restarted).
    let _ = supervisor.tick(now_ms(origin) + 1000);
    let plain_health = supervisor
        .health(&plain)
        .map_err(|error| format!("health plain: {error}"))?
        .clone();
    let plain_pids = read_pids(PLAIN_LOG)?;
    if plain_health.state != ServiceState::Failed
        || plain_health.restart_attempts != 0
        || plain_pids.len() != 1
    {
        return Err(format!(
            "plain changed without policy: state {:?}, attempts {}, pids {}",
            plain_health.state,
            plain_health.restart_attempts,
            plain_pids.len()
        ));
    }
    if supervisor
        .restart_decision(&plain)
        .map_err(|error| format!("decision plain: {error}"))?
        .is_some()
    {
        return Err("service without policy got a restart decision after tick".to_string());
    }
    println!(
        "NO_POLICY_PASS plain_pid={} plain_attempts=0 plain_restarts=0",
        plain_pids[0]
    );
    Ok(())
}
