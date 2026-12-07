use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub mod codex;
pub mod scheduler;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Codex,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UsageSource {
    Cli,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UsageStatus {
    Connected,
    Partial,
    Disconnected,
    Expired,
    Unavailable,
    Error,
    Stale,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UsagePeriod {
    Session,
    Daily,
    Weekly,
    Monthly,
    Custom,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageWindow {
    pub id: String,
    pub label: String,
    pub period: UsagePeriod,
    pub duration_seconds: Option<u64>,
    pub used_percent: Option<f64>,
    pub remaining_percent: Option<f64>,
    pub resets_at: Option<String>,
    pub model: Option<String>,
    pub shared_quota_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderUsage {
    pub provider: Provider,
    pub source: UsageSource,
    pub plan: Option<String>,
    pub account: Option<String>,
    pub status: UsageStatus,
    pub windows: Vec<UsageWindow>,
    pub updated_at: Option<String>,
    pub error: Option<String>,
}

impl ProviderUsage {
    pub fn from_json(json: &str) -> Result<Self, String> {
        let usage: Self = serde_json::from_str(json).map_err(|error| error.to_string())?;
        usage.validate()?;
        Ok(usage)
    }

    pub fn validate(&self) -> Result<(), String> {
        if let Some(timestamp) = &self.updated_at {
            validate_utc(timestamp)?;
        }
        for window in &self.windows {
            if window.id.trim().is_empty() || window.label.trim().is_empty() {
                return Err("window id and label must be nonempty".into());
            }
            if window.duration_seconds == Some(0) {
                return Err("durationSeconds must be positive".into());
            }
            for value in [window.used_percent, window.remaining_percent]
                .into_iter()
                .flatten()
            {
                if !value.is_finite() || !(0.0..=100.0).contains(&value) {
                    return Err("percentages must be between 0 and 100".into());
                }
            }
            if let Some(timestamp) = &window.resets_at {
                validate_utc(timestamp)?;
            }
        }
        Ok(())
    }
}

fn validate_utc(value: &str) -> Result<(), String> {
    if !value.ends_with('Z') {
        return Err("timestamp must be UTC".into());
    }
    DateTime::parse_from_rfc3339(value)
        .map(|date| date.with_timezone(&Utc))
        .map_err(|_| String::from("timestamp must be ISO 8601 UTC"))?;
    Ok(())
}
