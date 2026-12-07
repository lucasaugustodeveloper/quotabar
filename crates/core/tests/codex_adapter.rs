use chrono::{TimeZone, Utc};
use quotabar_core::codex::{normalize_rate_limits, CodexError};
use quotabar_core::{UsagePeriod, UsageStatus};
use serde_json::json;

#[test]
fn normalizes_observed_windows_without_claiming_a_period() {
    let response = json!({
        "rateLimits": {
            "primary": {"usedPercent": 42, "windowDurationMins": 300, "resetsAt": 1767243600},
            "secondary": {"usedPercent": 75.5, "windowDurationMins": 10080, "resetsAt": 1767848400},
            "planType": "example-plan",
            "normalModelSlug": "example-model"
        },
        "accountId": "example-account"
    });
    let collected_at = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
    let usage = normalize_rate_limits(&response, collected_at).unwrap();

    assert_eq!(usage.status, UsageStatus::Connected);
    assert_eq!(usage.plan.as_deref(), Some("example-plan"));
    assert_eq!(usage.account.as_deref(), Some("example-account"));
    assert_eq!(usage.updated_at.as_deref(), Some("2026-01-01T00:00:00Z"));
    assert_eq!(usage.windows.len(), 2);
    assert_eq!(usage.windows[0].period, UsagePeriod::Custom);
    assert_eq!(usage.windows[0].duration_seconds, Some(18_000));
    assert_eq!(usage.windows[0].used_percent, Some(42.0));
    assert_eq!(usage.windows[0].remaining_percent, Some(58.0));
    assert_eq!(
        usage.windows[0].resets_at.as_deref(),
        Some("2026-01-01T05:00:00Z")
    );
    assert_eq!(usage.windows[1].used_percent, Some(75.5));
    assert_eq!(usage.windows[0].model.as_deref(), Some("example-model"));
    usage.validate().unwrap();
}

#[test]
fn preserves_missing_fields_as_unknown() {
    let response = json!({"rateLimits": {"primary": {"usedPercent": 20}, "secondary": null}});
    let usage = normalize_rate_limits(
        &response,
        Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap(),
    )
    .unwrap();

    assert_eq!(usage.status, UsageStatus::Partial);
    assert_eq!(usage.windows.len(), 1);
    assert_eq!(usage.windows[0].duration_seconds, None);
    assert_eq!(usage.windows[0].resets_at, None);
    assert_eq!(usage.plan, None);
    assert_eq!(usage.account, None);
}

#[test]
fn rejects_invalid_fields_instead_of_silently_dropping_them() {
    let collected_at = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
    for response in [
        json!({"rateLimits": {"primary": {"usedPercent": 101}}}),
        json!({"rateLimits": {"primary": {"usedPercent": "42"}}}),
        json!({"rateLimits": {"primary": {"windowDurationMins": -1}}}),
        json!({"rateLimits": {"primary": {"resetsAt": 1767243600000_i64}}}),
        json!({"rateLimits": {"primary": []}}),
        json!({"rateLimits": []}),
    ] {
        assert_eq!(
            normalize_rate_limits(&response, collected_at),
            Err(CodexError::InvalidResponse)
        );
    }
}
