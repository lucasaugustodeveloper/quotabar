use std::collections::HashMap;

use quotabar_core::scheduler::UsageSnapshot;
use quotabar_core::UsageStatus;

#[derive(Clone)]
struct SeenWindow {
    used: f64,
    resets_at: Option<String>,
}

pub struct AlertMonitor {
    updated_at: Option<String>,
    seen: HashMap<String, SeenWindow>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Alert {
    pub title: String,
    pub body: String,
}

impl AlertMonitor {
    pub fn new() -> Self {
        Self {
            updated_at: None,
            seen: HashMap::new(),
        }
    }

    pub fn observe(&mut self, snapshot: &UsageSnapshot, enabled: bool) -> Vec<Alert> {
        let Some(usage) = snapshot.usage.as_ref() else {
            return vec![];
        };
        if snapshot.stale || !matches!(usage.status, UsageStatus::Connected | UsageStatus::Partial)
        {
            return vec![];
        }
        let Some(updated_at) = usage.updated_at.as_ref() else {
            return vec![];
        };
        if self.updated_at.as_ref() == Some(updated_at) {
            return vec![];
        }
        self.updated_at = Some(updated_at.clone());
        let mut alerts = Vec::new();
        for window in &usage.windows {
            let Some(used) = window.used_percent else {
                continue;
            };
            let previous = self.seen.insert(
                window.id.clone(),
                SeenWindow {
                    used,
                    resets_at: window.resets_at.clone(),
                },
            );
            let Some(previous) = previous else { continue };
            if !enabled {
                continue;
            }
            let reset = match (&previous.resets_at, &window.resets_at) {
                (Some(before), Some(after)) => after > before && used < previous.used,
                _ => false,
            };
            if reset {
                alerts.push(Alert {
                    title: "QuotaBar · cota renovada".into(),
                    body: format!("Codex · {}: nova janela de uso disponível", window.label),
                });
            } else if let Some(threshold) = [100, 90, 75].into_iter().find(|threshold| {
                previous.used < f64::from(*threshold) && used >= f64::from(*threshold)
            }) {
                alerts.push(Alert {
                    title: format!("QuotaBar · {threshold}% usado"),
                    body: format!("Codex · {} atingiu {threshold}% de uso", window.label),
                });
            }
        }
        alerts
    }
}

#[cfg(test)]
mod tests {
    use quotabar_core::scheduler::UsageSnapshot;
    use quotabar_core::{
        Provider, ProviderUsage, UsagePeriod, UsageSource, UsageStatus, UsageWindow,
    };

    use super::AlertMonitor;

    fn snapshot(used: Option<f64>, reset: &str, updated: &str, stale: bool) -> UsageSnapshot {
        UsageSnapshot {
            usage: Some(ProviderUsage {
                provider: Provider::Codex,
                source: UsageSource::Cli,
                plan: None,
                account: None,
                status: if stale {
                    UsageStatus::Stale
                } else {
                    UsageStatus::Connected
                },
                windows: vec![UsageWindow {
                    id: "primary".into(),
                    label: "Sessão".into(),
                    period: UsagePeriod::Session,
                    duration_seconds: Some(18000),
                    used_percent: used,
                    remaining_percent: used.map(|value| 100.0 - value),
                    resets_at: Some(reset.into()),
                    model: None,
                    shared_quota_id: None,
                }],
                updated_at: Some(updated.into()),
                error: None,
            }),
            last_failure: None,
            stale,
        }
    }

    #[test]
    fn alerts_only_on_new_valid_crossings_and_confirmed_reset() {
        let mut monitor = AlertMonitor::new();
        let reset = "2026-12-08T00:00:00Z";
        assert!(monitor
            .observe(&snapshot(Some(70.0), reset, "1", false), true)
            .is_empty());
        assert_eq!(
            monitor.observe(&snapshot(Some(92.0), reset, "2", false), true)[0].title,
            "QuotaBar · 90% usado"
        );
        assert!(monitor
            .observe(&snapshot(Some(92.0), reset, "2", false), true)
            .is_empty());
        assert!(monitor
            .observe(&snapshot(Some(92.0), reset, "3", true), true)
            .is_empty());
        assert_eq!(
            monitor.observe(&snapshot(Some(100.0), reset, "4", false), true)[0].title,
            "QuotaBar · 100% usado"
        );
        assert_eq!(
            monitor.observe(
                &snapshot(Some(2.0), "2026-12-09T00:00:00Z", "5", false),
                true
            )[0]
            .title,
            "QuotaBar · cota renovada"
        );
    }

    #[test]
    fn disabled_and_missing_data_do_not_create_alerts() {
        let mut monitor = AlertMonitor::new();
        let reset = "2026-12-08T00:00:00Z";
        monitor.observe(&snapshot(Some(70.0), reset, "1", false), false);
        assert!(monitor
            .observe(&snapshot(Some(80.0), reset, "2", false), false)
            .is_empty());
        assert!(monitor
            .observe(&snapshot(None, reset, "3", false), true)
            .is_empty());
        assert!(monitor
            .observe(&snapshot(Some(82.0), reset, "4", false), true)
            .is_empty());
    }
}
