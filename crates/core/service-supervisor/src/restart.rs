//! Bounded restart policy with exponential backoff.
//!
//! The tracker is pure logic. The caller supplies the current time in
//! milliseconds, so tests are deterministic and need no sleeping or real clock.

use std::fmt;

/// Restart policy for one supervised service.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RestartPolicy {
    max_restart_attempts: u32,
    base_delay_ms: u64,
    max_delay_ms: u64,
}

/// Error for an invalid restart policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestartPolicyError {
    ZeroMaxAttempts,
    MaxDelayBelowBase,
}

impl fmt::Display for RestartPolicyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroMaxAttempts => formatter.write_str("max restart attempts must be at least 1"),
            Self::MaxDelayBelowBase => {
                formatter.write_str("max delay must not be below base delay")
            }
        }
    }
}

impl std::error::Error for RestartPolicyError {}

impl RestartPolicy {
    /// Create a policy with a hard limit on automatic restarts.
    pub fn new(
        max_restart_attempts: u32,
        base_delay_ms: u64,
        max_delay_ms: u64,
    ) -> Result<Self, RestartPolicyError> {
        if max_restart_attempts == 0 {
            return Err(RestartPolicyError::ZeroMaxAttempts);
        }
        if max_delay_ms < base_delay_ms {
            return Err(RestartPolicyError::MaxDelayBelowBase);
        }
        Ok(Self {
            max_restart_attempts,
            base_delay_ms,
            max_delay_ms,
        })
    }

    pub fn max_restart_attempts(&self) -> u32 {
        self.max_restart_attempts
    }

    /// Delay before one restart attempt. `attempt` starts at 1.
    ///
    /// The delay doubles each attempt and never exceeds `max_delay_ms`.
    pub fn delay_ms(&self, attempt: u32) -> u64 {
        let shift = attempt.saturating_sub(1);
        let factor = 1u64.checked_shl(shift).unwrap_or(u64::MAX);
        self.base_delay_ms
            .saturating_mul(factor)
            .min(self.max_delay_ms)
    }
}

/// Decision for the next restart after a failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestartDecision {
    /// Restart the service after the delay, at `restart_at_ms`.
    RestartAfter {
        attempt: u32,
        delay_ms: u64,
        restart_at_ms: u64,
    },
    /// The restart limit is reached. No more automatic restarts.
    Degraded { failures: u32 },
}

impl RestartDecision {
    /// True when `now_ms` has reached the planned restart time.
    ///
    /// Returns false for `Degraded`.
    pub fn is_due(&self, now_ms: u64) -> bool {
        match self {
            Self::RestartAfter { restart_at_ms, .. } => now_ms >= *restart_at_ms,
            Self::Degraded { .. } => false,
        }
    }
}

/// Tracks failures of one service and produces restart decisions.
#[derive(Debug, Clone)]
pub struct RestartTracker {
    policy: RestartPolicy,
    consecutive_failures: u32,
}

impl RestartTracker {
    pub fn new(policy: RestartPolicy) -> Self {
        Self {
            policy,
            consecutive_failures: 0,
        }
    }

    /// Record one failure at `now_ms` and decide the next action.
    pub fn record_failure(&mut self, now_ms: u64) -> RestartDecision {
        self.consecutive_failures = self.consecutive_failures.saturating_add(1);
        if self.consecutive_failures > self.policy.max_restart_attempts {
            return RestartDecision::Degraded {
                failures: self.consecutive_failures,
            };
        }
        let delay_ms = self.policy.delay_ms(self.consecutive_failures);
        RestartDecision::RestartAfter {
            attempt: self.consecutive_failures,
            delay_ms,
            restart_at_ms: now_ms.saturating_add(delay_ms),
        }
    }

    /// Record a successful start. This resets the failure counter.
    pub fn record_success(&mut self) {
        self.consecutive_failures = 0;
    }

    pub fn consecutive_failures(&self) -> u32 {
        self.consecutive_failures
    }

    /// Restart attempts used in the current failure sequence, capped at the
    /// policy limit. Zero means no active failure sequence.
    pub fn attempts_used(&self) -> u32 {
        self.consecutive_failures
            .min(self.policy.max_restart_attempts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy() -> RestartPolicy {
        match RestartPolicy::new(5, 100, 1000) {
            Ok(policy) => policy,
            Err(error) => panic!("valid policy rejected: {error}"),
        }
    }

    #[test]
    fn invalid_policies_are_rejected() {
        assert_eq!(
            RestartPolicy::new(0, 100, 1000),
            Err(RestartPolicyError::ZeroMaxAttempts)
        );
        assert_eq!(
            RestartPolicy::new(1, 1000, 100),
            Err(RestartPolicyError::MaxDelayBelowBase)
        );
    }

    #[test]
    fn delay_doubles_and_is_capped() {
        let policy = policy();
        assert_eq!(policy.delay_ms(1), 100);
        assert_eq!(policy.delay_ms(2), 200);
        assert_eq!(policy.delay_ms(3), 400);
        assert_eq!(policy.delay_ms(4), 800);
        assert_eq!(policy.delay_ms(5), 1000);
        assert_eq!(policy.delay_ms(6), 1000);
    }

    #[test]
    fn large_attempt_number_does_not_overflow() {
        let policy = policy();
        assert_eq!(policy.delay_ms(u32::MAX), 1000);
    }

    #[test]
    fn failures_are_bounded_and_then_degraded() {
        let mut tracker = RestartTracker::new(policy());
        let expected = [100, 200, 400, 800, 1000];
        for (index, delay) in expected.iter().enumerate() {
            let attempt = u32::try_from(index + 1).unwrap_or(u32::MAX);
            let decision = tracker.record_failure(1000);
            assert_eq!(
                decision,
                RestartDecision::RestartAfter {
                    attempt,
                    delay_ms: *delay,
                    restart_at_ms: 1000 + delay,
                }
            );
        }
        assert_eq!(tracker.attempts_used(), 5);
        let decision = tracker.record_failure(1000);
        assert_eq!(decision, RestartDecision::Degraded { failures: 6 });
        assert_eq!(tracker.consecutive_failures(), 6);
        assert_eq!(tracker.attempts_used(), 5);
    }

    #[test]
    fn success_resets_failure_counter() {
        let mut tracker = RestartTracker::new(policy());
        let _ = tracker.record_failure(1000);
        let _ = tracker.record_failure(2000);
        assert_eq!(tracker.consecutive_failures(), 2);
        tracker.record_success();
        assert_eq!(tracker.consecutive_failures(), 0);
        let decision = tracker.record_failure(3000);
        assert_eq!(
            decision,
            RestartDecision::RestartAfter {
                attempt: 1,
                delay_ms: 100,
                restart_at_ms: 3100,
            }
        );
    }

    #[test]
    fn decision_due_time_is_inclusive() {
        let decision = RestartDecision::RestartAfter {
            attempt: 1,
            delay_ms: 100,
            restart_at_ms: 1100,
        };
        assert!(!decision.is_due(1099));
        assert!(decision.is_due(1100));
        assert!(decision.is_due(2000));
        assert!(!RestartDecision::Degraded { failures: 6 }.is_due(u64::MAX));
    }
}
