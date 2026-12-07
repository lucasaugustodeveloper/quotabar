use quotabar_core::{ProviderUsage, UsageStatus};

#[test]
fn accepts_partial_codex_usage_without_inventing_values() {
    let usage =
        ProviderUsage::from_json(include_str!("../../../tests/fixtures/codex-partial.json"))
            .expect("partial fixture should be valid");
    assert_eq!(usage.status, UsageStatus::Partial);
    assert_eq!(usage.windows.len(), 2);
    assert_eq!(usage.windows[0].used_percent, Some(42.0));
    assert_eq!(usage.windows[0].remaining_percent, None);
    assert_eq!(usage.windows[1].used_percent, None);
    assert_eq!(usage.windows[1].resets_at, None);
    assert_eq!(usage.account, None);
}

#[test]
fn accepts_failure_states_and_old_success_separately() {
    for fixture in [
        include_str!("../../../tests/fixtures/codex-success.json"),
        include_str!("../../../tests/fixtures/codex-error.json"),
        include_str!("../../../tests/fixtures/codex-unavailable.json"),
        include_str!("../../../tests/fixtures/codex-stale.json"),
    ] {
        ProviderUsage::from_json(fixture).expect("state fixture should be valid");
    }
}

#[test]
fn rejects_invalid_percentages_periods_and_timestamps() {
    let fixture = include_str!("../../../tests/fixtures/codex-partial.json");
    for invalid in [
        fixture.replace("42", "101"),
        fixture.replace("\"session\"", "\"dailyish\""),
        fixture.replace("2026-01-01T00:00:00Z", "2026-01-01T00:00:00"),
        fixture.replace("\"durationSeconds\": 18000", "\"durationSeconds\": 0"),
    ] {
        assert!(ProviderUsage::from_json(&invalid).is_err());
    }
}
