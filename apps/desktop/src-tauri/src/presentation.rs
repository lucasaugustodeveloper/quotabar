use quotabar_core::scheduler::UsageSnapshot;
use quotabar_core::UsageStatus;

pub fn tray_summary(snapshot: &UsageSnapshot) -> String {
    let Some(usage) = snapshot.usage.as_ref() else {
        return "Codex: N/D".into();
    };
    if !matches!(
        usage.status,
        UsageStatus::Connected | UsageStatus::Partial | UsageStatus::Stale
    ) {
        return "Codex: N/D".into();
    }
    let Some(remaining) = usage
        .windows
        .first()
        .and_then(|window| window.remaining_percent)
    else {
        return "Codex: N/D".into();
    };
    let suffix = if snapshot.stale { " (antigo)" } else { "" };
    format!("Codex: {:.0}% restante{suffix}", remaining)
}

#[cfg(test)]
mod tests {
    use super::tray_summary;
    use quotabar_core::scheduler::UsageSnapshot;
    use quotabar_core::{
        Provider, ProviderUsage, UsagePeriod, UsageSource, UsageStatus, UsageWindow,
    };

    fn snapshot(status: UsageStatus, remaining: Option<f64>) -> UsageSnapshot {
        UsageSnapshot {
            usage: Some(ProviderUsage {
                provider: Provider::Codex,
                source: UsageSource::Cli,
                plan: None,
                account: None,
                status,
                windows: vec![UsageWindow {
                    id: "primary".into(),
                    label: "Primary".into(),
                    period: UsagePeriod::Custom,
                    duration_seconds: None,
                    used_percent: remaining.map(|value| 100.0 - value),
                    remaining_percent: remaining,
                    resets_at: None,
                    model: None,
                    shared_quota_id: None,
                }],
                updated_at: None,
                error: None,
            }),
            last_failure: None,
            stale: false,
        }
    }

    #[test]
    fn tray_summary_shows_remaining_from_primary_window() {
        assert_eq!(
            tray_summary(&snapshot(UsageStatus::Connected, Some(74.6))),
            "Codex: 75% restante"
        );
    }

    #[test]
    fn tray_summary_never_turns_absent_or_failed_data_into_zero() {
        assert_eq!(
            tray_summary(&snapshot(UsageStatus::Partial, None)),
            "Codex: N/D"
        );
        assert_eq!(
            tray_summary(&UsageSnapshot {
                usage: None,
                last_failure: None,
                stale: false
            }),
            "Codex: N/D"
        );
        assert_eq!(
            tray_summary(&snapshot(UsageStatus::Error, Some(42.0))),
            "Codex: N/D"
        );
    }

    #[test]
    fn tray_summary_marks_stale_data() {
        let mut value = snapshot(UsageStatus::Stale, Some(42.0));
        value.stale = true;
        assert_eq!(tray_summary(&value), "Codex: 42% restante (antigo)");
    }
}
