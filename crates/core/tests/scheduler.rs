use std::collections::VecDeque;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use quotabar_core::scheduler::{
    Clock, RefreshOutcome, Scheduler, SchedulerConfig, SystemClock, UsageCollector,
};
use quotabar_core::{ProviderUsage, UsageStatus};
use tokio::sync::{watch, Notify};

#[derive(Clone)]
struct TestClock(Arc<Mutex<Instant>>);

impl TestClock {
    fn new() -> Self {
        Self(Arc::new(Mutex::new(Instant::now())))
    }

    fn advance(&self, duration: Duration) {
        let mut now = self.0.lock().unwrap();
        *now += duration;
    }
}

impl Clock for TestClock {
    fn now(&self) -> Instant {
        *self.0.lock().unwrap()
    }
}

#[derive(Clone)]
struct FakeCollector(Arc<FakeCollectorInner>);

struct FakeCollectorInner {
    responses: Mutex<VecDeque<ProviderUsage>>,
    calls: AtomicUsize,
}

impl FakeCollector {
    fn new(responses: Vec<ProviderUsage>) -> Self {
        Self(Arc::new(FakeCollectorInner {
            responses: Mutex::new(responses.into()),
            calls: AtomicUsize::new(0),
        }))
    }
}

impl UsageCollector for FakeCollector {
    fn collect(&self) -> Pin<Box<dyn Future<Output = ProviderUsage> + Send + '_>> {
        Box::pin(async move {
            self.0.calls.fetch_add(1, Ordering::SeqCst);
            self.0.responses.lock().unwrap().pop_front().unwrap()
        })
    }
}

fn fixture(name: &str) -> ProviderUsage {
    let json = match name {
        "success" => include_str!("../../../tests/fixtures/codex-success.json"),
        "error" => include_str!("../../../tests/fixtures/codex-error.json"),
        _ => unreachable!(),
    };
    ProviderUsage::from_json(json).unwrap()
}

fn config() -> SchedulerConfig {
    SchedulerConfig {
        refresh_interval: Duration::from_secs(300),
        stale_after: Duration::from_secs(300),
        backoff_initial: Duration::from_secs(10),
        backoff_max: Duration::from_secs(40),
        jitter: 0.0,
    }
}

#[tokio::test]
async fn retains_last_success_and_exposes_failure_separately() {
    let clock = TestClock::new();
    let collector = FakeCollector::new(vec![fixture("success"), fixture("error")]);
    let scheduler = Scheduler::new(collector.clone(), clock.clone(), config());

    assert_eq!(scheduler.refresh_due().await, RefreshOutcome::Refreshed);
    assert_eq!(
        scheduler.snapshot().usage.unwrap().status,
        UsageStatus::Connected
    );
    assert_eq!(scheduler.refresh_due().await, RefreshOutcome::NotDue);
    assert_eq!(collector.0.calls.load(Ordering::SeqCst), 1);

    clock.advance(Duration::from_secs(300));
    assert_eq!(scheduler.refresh_due().await, RefreshOutcome::Refreshed);
    let snapshot = scheduler.snapshot();
    assert_eq!(snapshot.usage.unwrap().windows, fixture("success").windows);
    assert_eq!(snapshot.last_failure.unwrap().status, UsageStatus::Error);
    assert!(snapshot.stale);
    assert_eq!(
        scheduler.snapshot().usage.unwrap().status,
        UsageStatus::Stale
    );
}

#[tokio::test]
async fn retries_with_capped_backoff_and_resets_after_success() {
    let clock = TestClock::new();
    let collector = FakeCollector::new(vec![
        fixture("error"),
        fixture("error"),
        fixture("error"),
        fixture("error"),
        fixture("success"),
    ]);
    let scheduler = Scheduler::new(collector.clone(), clock.clone(), config());

    for delay in [10, 20, 40, 40] {
        assert_eq!(scheduler.refresh_due().await, RefreshOutcome::Refreshed);
        assert_eq!(
            scheduler.snapshot().usage.unwrap().status,
            UsageStatus::Error
        );
        clock.advance(Duration::from_secs(delay - 1));
        assert_eq!(scheduler.refresh_due().await, RefreshOutcome::NotDue);
        clock.advance(Duration::from_secs(1));
    }
    assert_eq!(scheduler.refresh_due().await, RefreshOutcome::Refreshed);
    assert_eq!(
        scheduler.snapshot().usage.unwrap().status,
        UsageStatus::Connected
    );
    assert_eq!(scheduler.snapshot().last_failure, None);
    assert_eq!(collector.0.calls.load(Ordering::SeqCst), 5);
    clock.advance(Duration::from_secs(299));
    assert_eq!(scheduler.refresh_due().await, RefreshOutcome::NotDue);
}

struct BlockingCollector {
    started: Arc<Notify>,
    release: Arc<Notify>,
    calls: Arc<AtomicUsize>,
}

impl UsageCollector for BlockingCollector {
    fn collect(&self) -> Pin<Box<dyn Future<Output = ProviderUsage> + Send + '_>> {
        Box::pin(async move {
            self.calls.fetch_add(1, Ordering::SeqCst);
            self.started.notify_one();
            self.release.notified().await;
            fixture("success")
        })
    }
}

#[tokio::test]
async fn concurrent_refreshes_never_overlap_even_when_forced() {
    let started = Arc::new(Notify::new());
    let release = Arc::new(Notify::new());
    let calls = Arc::new(AtomicUsize::new(0));
    let collector = BlockingCollector {
        started: started.clone(),
        release: release.clone(),
        calls: calls.clone(),
    };
    let scheduler = Arc::new(Scheduler::new(collector, TestClock::new(), config()));
    let first = tokio::spawn({
        let scheduler = scheduler.clone();
        async move { scheduler.refresh_now().await }
    });
    started.notified().await;
    assert_eq!(scheduler.refresh_due().await, RefreshOutcome::InFlight);
    assert_eq!(scheduler.refresh_now().await, RefreshOutcome::InFlight);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    release.notify_one();
    assert_eq!(first.await.unwrap(), RefreshOutcome::Refreshed);
}

#[tokio::test]
async fn cancelled_refresh_releases_the_in_flight_guard() {
    let started = Arc::new(Notify::new());
    let release = Arc::new(Notify::new());
    let collector = BlockingCollector {
        started: started.clone(),
        release: release.clone(),
        calls: Arc::new(AtomicUsize::new(0)),
    };
    let scheduler = Arc::new(Scheduler::new(collector, TestClock::new(), config()));
    let first = tokio::spawn({
        let scheduler = scheduler.clone();
        async move { scheduler.refresh_now().await }
    });
    started.notified().await;
    first.abort();
    let _ = first.await;

    let second = tokio::spawn({
        let scheduler = scheduler.clone();
        async move { scheduler.refresh_now().await }
    });
    started.notified().await;
    release.notify_one();
    assert_eq!(second.await.unwrap(), RefreshOutcome::Refreshed);
}

struct CountingCollector {
    calls: Arc<AtomicUsize>,
    changed: Arc<Notify>,
}

impl UsageCollector for CountingCollector {
    fn collect(&self) -> Pin<Box<dyn Future<Output = ProviderUsage> + Send + '_>> {
        Box::pin(async move {
            self.calls.fetch_add(1, Ordering::SeqCst);
            self.changed.notify_one();
            fixture("success")
        })
    }
}

#[tokio::test]
async fn driver_refreshes_periodically_until_shutdown() {
    let calls = Arc::new(AtomicUsize::new(0));
    let changed = Arc::new(Notify::new());
    let collector = CountingCollector {
        calls: calls.clone(),
        changed: changed.clone(),
    };
    let scheduler = Arc::new(Scheduler::new(
        collector,
        SystemClock,
        SchedulerConfig {
            refresh_interval: Duration::from_millis(10),
            ..config()
        },
    ));
    let (shutdown, receiver) = watch::channel(false);
    let driver = tokio::spawn({
        let scheduler = scheduler.clone();
        async move { scheduler.run(receiver).await }
    });
    tokio::time::timeout(Duration::from_secs(1), async {
        while calls.load(Ordering::SeqCst) < 2 {
            changed.notified().await;
        }
    })
    .await
    .expect("driver should collect twice");
    shutdown.send(true).unwrap();
    driver.await.unwrap();
    assert!(calls.load(Ordering::SeqCst) >= 2);
}

#[tokio::test]
async fn manual_refresh_ignores_schedule_and_retains_last_success_on_failure() {
    let collector = FakeCollector::new(vec![fixture("success"), fixture("error")]);
    let scheduler = Scheduler::new(collector.clone(), TestClock::new(), config());
    assert_eq!(scheduler.refresh_due().await, RefreshOutcome::Refreshed);
    assert_eq!(scheduler.refresh_now().await, RefreshOutcome::Refreshed);
    assert_eq!(collector.0.calls.load(Ordering::SeqCst), 2);
    assert_eq!(
        scheduler.snapshot().usage.unwrap().windows,
        fixture("success").windows
    );
    assert_eq!(
        scheduler.snapshot().last_failure.unwrap().status,
        UsageStatus::Error
    );
}

#[tokio::test]
async fn settings_change_interval_and_disable_collection() {
    let clock = TestClock::new();
    let collector = FakeCollector::new(vec![fixture("success"), fixture("success")]);
    let scheduler = Scheduler::new(collector.clone(), clock.clone(), config());
    assert_eq!(scheduler.refresh_due().await, RefreshOutcome::Refreshed);
    scheduler.set_refresh_interval(Duration::from_secs(60));
    clock.advance(Duration::from_secs(59));
    assert_eq!(scheduler.refresh_due().await, RefreshOutcome::NotDue);
    clock.advance(Duration::from_secs(1));
    assert_eq!(scheduler.refresh_due().await, RefreshOutcome::Refreshed);
    scheduler.set_enabled(false);
    assert_eq!(scheduler.refresh_now().await, RefreshOutcome::NotDue);
    assert_eq!(collector.0.calls.load(Ordering::SeqCst), 2);
    scheduler.set_enabled(true);
    assert_eq!(
        scheduler.snapshot().usage.unwrap().status,
        UsageStatus::Connected
    );
}
