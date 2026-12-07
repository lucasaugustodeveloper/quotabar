use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tokio::sync::{watch, Notify};

use crate::codex::CodexAdapter;
use crate::{ProviderUsage, UsageStatus};

pub trait UsageCollector: Send + Sync {
    fn collect(&self) -> Pin<Box<dyn Future<Output = ProviderUsage> + Send + '_>>;
}

impl UsageCollector for CodexAdapter {
    fn collect(&self) -> Pin<Box<dyn Future<Output = ProviderUsage> + Send + '_>> {
        Box::pin(CodexAdapter::collect(self))
    }
}

pub trait Clock: Send + Sync {
    fn now(&self) -> Instant;
}

#[derive(Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Instant {
        Instant::now()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SchedulerConfig {
    pub refresh_interval: Duration,
    pub stale_after: Duration,
    pub backoff_initial: Duration,
    pub backoff_max: Duration,
    /// Fraction of the retry delay subtracted as random jitter (0.0 to 1.0).
    pub jitter: f64,
}

impl Default for SchedulerConfig {
    fn default() -> Self {
        Self {
            refresh_interval: Duration::from_secs(300),
            stale_after: Duration::from_secs(300),
            backoff_initial: Duration::from_secs(5),
            backoff_max: Duration::from_secs(300),
            jitter: 0.2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefreshOutcome {
    Refreshed,
    NotDue,
    InFlight,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageSnapshot {
    pub usage: Option<ProviderUsage>,
    pub last_failure: Option<ProviderUsage>,
    pub stale: bool,
}

struct State {
    last_success: Option<ProviderUsage>,
    last_success_at: Option<Instant>,
    last_failure: Option<ProviderUsage>,
    consecutive_failures: u32,
    next_due: Instant,
    refresh_interval: Duration,
    stale_after: Duration,
    enabled: bool,
}

pub struct Scheduler {
    collector: Arc<dyn UsageCollector>,
    clock: Arc<dyn Clock>,
    config: SchedulerConfig,
    in_flight: AtomicBool,
    state: Mutex<State>,
    changed: Notify,
}

struct FlightGuard<'a>(&'a AtomicBool);

impl Drop for FlightGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

impl Scheduler {
    pub fn new(
        collector: impl UsageCollector + 'static,
        clock: impl Clock + 'static,
        config: SchedulerConfig,
    ) -> Self {
        assert!(!config.refresh_interval.is_zero());
        assert!(!config.stale_after.is_zero());
        assert!(!config.backoff_initial.is_zero());
        assert!(config.backoff_max >= config.backoff_initial);
        assert!((0.0..=1.0).contains(&config.jitter));
        let now = clock.now();
        Self {
            collector: Arc::new(collector),
            clock: Arc::new(clock),
            config,
            in_flight: AtomicBool::new(false),
            state: Mutex::new(State {
                last_success: None,
                last_success_at: None,
                last_failure: None,
                consecutive_failures: 0,
                next_due: now,
                refresh_interval: config.refresh_interval,
                stale_after: config.stale_after,
                enabled: true,
            }),
            changed: Notify::new(),
        }
    }

    pub fn set_refresh_interval(&self, interval: Duration) {
        assert!(!interval.is_zero());
        let mut state = self.state.lock().unwrap();
        state.refresh_interval = interval;
        state.stale_after = interval;
        if let Some(at) = state
            .last_success_at
            .filter(|_| state.consecutive_failures == 0)
        {
            state.next_due = at + interval;
        }
        drop(state);
        self.changed.notify_one();
    }

    pub fn set_enabled(&self, enabled: bool) {
        let mut state = self.state.lock().unwrap();
        if enabled && !state.enabled {
            state.next_due = self.clock.now();
        }
        state.enabled = enabled;
        drop(state);
        self.changed.notify_one();
    }

    pub fn snapshot(&self) -> UsageSnapshot {
        let now = self.clock.now();
        let state = self.state.lock().unwrap();
        let stale = state
            .last_success_at
            .is_some_and(|at| now.saturating_duration_since(at) >= state.stale_after);
        let mut usage = state
            .last_success
            .clone()
            .or_else(|| state.last_failure.clone());
        if stale {
            if let Some(usage) = &mut usage {
                usage.status = UsageStatus::Stale;
            }
        }
        UsageSnapshot {
            usage,
            last_failure: state.last_failure.clone(),
            stale,
        }
    }

    pub fn next_due(&self) -> Instant {
        self.state.lock().unwrap().next_due
    }

    pub async fn refresh_due(&self) -> RefreshOutcome {
        self.refresh(false).await
    }

    pub async fn refresh_now(&self) -> RefreshOutcome {
        self.refresh(true).await
    }

    async fn refresh(&self, force: bool) -> RefreshOutcome {
        if self
            .in_flight
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return RefreshOutcome::InFlight;
        }
        let _guard = FlightGuard(&self.in_flight);
        let allowed = {
            let state = self.state.lock().unwrap();
            state.enabled && (force || self.clock.now() >= state.next_due)
        };
        if !allowed {
            return RefreshOutcome::NotDue;
        }

        let result = self.collector.collect().await;
        let now = self.clock.now();
        let mut state = self.state.lock().unwrap();
        if matches!(result.status, UsageStatus::Connected | UsageStatus::Partial) {
            state.last_success = Some(result);
            state.last_success_at = Some(now);
            state.last_failure = None;
            state.consecutive_failures = 0;
            state.next_due = now + state.refresh_interval;
        } else {
            state.last_failure = Some(result);
            state.consecutive_failures = state.consecutive_failures.saturating_add(1);
            let exponent = state.consecutive_failures.saturating_sub(1).min(31);
            let delay = self
                .config
                .backoff_initial
                .saturating_mul(1_u32 << exponent)
                .min(self.config.backoff_max);
            let fraction = if self.config.jitter == 0.0 {
                0.0
            } else {
                let nanos = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .subsec_nanos();
                self.config.jitter * f64::from(nanos) / 1_000_000_000.0
            };
            state.next_due = now + delay.mul_f64(1.0 - fraction);
        }
        RefreshOutcome::Refreshed
    }

    /// Drives scheduled refreshes until the shutdown channel becomes true or closes.
    pub async fn run(&self, mut shutdown: watch::Receiver<bool>) {
        loop {
            if *shutdown.borrow() {
                break;
            }
            let notified = self.changed.notified();
            let delay = {
                let state = self.state.lock().unwrap();
                if state.enabled {
                    state.next_due.saturating_duration_since(self.clock.now())
                } else {
                    Duration::from_secs(86400)
                }
            };
            tokio::select! {
                _ = tokio::time::sleep(delay) => {
                    if self.refresh_due().await == RefreshOutcome::InFlight {
                        tokio::time::sleep(Duration::from_millis(50)).await;
                    }
                }
                changed = shutdown.changed() => {
                    if changed.is_err() || *shutdown.borrow() { break; }
                }
                _ = notified => {}
            }
        }
    }
}
