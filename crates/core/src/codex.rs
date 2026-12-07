use std::ffi::OsString;
use std::process::Stdio;
use std::time::{Duration, SystemTime};

use chrono::{DateTime, SecondsFormat, Utc};
use serde_json::{json, Value};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt};
use tokio::process::Command;

use crate::{Provider, ProviderUsage, UsagePeriod, UsageSource, UsageStatus, UsageWindow};

const MAX_LINE_BYTES: usize = 64 * 1024;
const MAX_OUTPUT_BYTES: usize = 256 * 1024;
const TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodexError {
    Unavailable,
    Timeout,
    OutputTooLarge,
    InvalidResponse,
    RpcError,
    ProcessError,
}

impl CodexError {
    pub fn message(self) -> &'static str {
        match self {
            Self::Unavailable => "Codex CLI indisponível",
            Self::Timeout => "Tempo de consulta do Codex esgotado",
            Self::OutputTooLarge => "Resposta do Codex excedeu o limite",
            Self::InvalidResponse => "Resposta inválida do Codex",
            Self::RpcError => "Codex recusou a consulta de cotas",
            Self::ProcessError => "Falha na comunicação com o Codex",
        }
    }
}

pub struct CodexAdapter {
    program: OsString,
    timeout: Duration,
}

impl Default for CodexAdapter {
    fn default() -> Self {
        Self::new("codex")
    }
}

impl CodexAdapter {
    pub fn new(program: impl Into<OsString>) -> Self {
        Self {
            program: program.into(),
            timeout: TIMEOUT,
        }
    }

    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub async fn fetch(&self) -> Result<ProviderUsage, CodexError> {
        match tokio::time::timeout(self.timeout, self.fetch_inner()).await {
            Ok(result) => result,
            Err(_) => Err(CodexError::Timeout),
        }
    }

    pub async fn collect(&self) -> ProviderUsage {
        match self.fetch().await {
            Ok(usage) => usage,
            Err(error) => ProviderUsage {
                provider: Provider::Codex,
                source: UsageSource::Cli,
                plan: None,
                account: None,
                status: if error == CodexError::Unavailable {
                    UsageStatus::Unavailable
                } else {
                    UsageStatus::Error
                },
                windows: Vec::new(),
                updated_at: None,
                error: Some(error.message().into()),
            },
        }
    }

    async fn fetch_inner(&self) -> Result<ProviderUsage, CodexError> {
        let mut child = Command::new(&self.program)
            .arg("app-server")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .map_err(|error| {
                if error.kind() == std::io::ErrorKind::NotFound {
                    CodexError::Unavailable
                } else {
                    CodexError::ProcessError
                }
            })?;

        let result = async {
            let mut stdin = child.stdin.take().ok_or(CodexError::ProcessError)?;
            let mut stdout = child.stdout.take().ok_or(CodexError::ProcessError)?;
            let mut output_bytes = 0;

            send(&mut stdin, &json!({"id": 1, "method": "initialize", "params": {"clientInfo": {"name": "quotabar", "version": "0.1.0"}}})).await?;
            receive(&mut stdout, 1, &mut output_bytes).await?;
            send(&mut stdin, &json!({"method": "initialized", "params": {}})).await?;
            send(&mut stdin, &json!({"id": 2, "method": "account/rateLimits/read", "params": {}})).await?;
            let result = receive(&mut stdout, 2, &mut output_bytes).await?;
            normalize_rate_limits(&result, DateTime::<Utc>::from(SystemTime::now()))
        }.await;

        let _ = child.kill().await;
        let _ = child.wait().await;
        result
    }
}

async fn send(
    writer: &mut (impl AsyncWriteExt + Unpin),
    message: &Value,
) -> Result<(), CodexError> {
    let mut bytes = serde_json::to_vec(message).map_err(|_| CodexError::ProcessError)?;
    bytes.push(b'\n');
    writer
        .write_all(&bytes)
        .await
        .map_err(|_| CodexError::ProcessError)
}

async fn receive(
    reader: &mut (impl AsyncRead + Unpin),
    id: u64,
    total: &mut usize,
) -> Result<Value, CodexError> {
    for _ in 0..32 {
        let mut line = Vec::new();
        loop {
            let byte = reader
                .read_u8()
                .await
                .map_err(|_| CodexError::ProcessError)?;
            *total += 1;
            if *total > MAX_OUTPUT_BYTES || line.len() >= MAX_LINE_BYTES {
                return Err(CodexError::OutputTooLarge);
            }
            if byte == b'\n' {
                break;
            }
            line.push(byte);
        }
        let message: Value =
            serde_json::from_slice(&line).map_err(|_| CodexError::InvalidResponse)?;
        if message.get("id").and_then(Value::as_u64) != Some(id) {
            continue;
        }
        if message.get("error").is_some() {
            return Err(CodexError::RpcError);
        }
        return message
            .get("result")
            .cloned()
            .ok_or(CodexError::InvalidResponse);
    }
    Err(CodexError::InvalidResponse)
}

pub fn normalize_rate_limits(
    result: &Value,
    collected_at: DateTime<Utc>,
) -> Result<ProviderUsage, CodexError> {
    let limits = result
        .as_object()
        .and_then(|object| object.get("rateLimits"))
        .ok_or(CodexError::InvalidResponse)?;
    let limit_object = if limits.is_null() {
        None
    } else {
        Some(limits.as_object().ok_or(CodexError::InvalidResponse)?)
    };
    let model = optional_string(limit_object.and_then(|limits| limits.get("normalModelSlug")))?;
    let mut windows = Vec::new();
    if let Some(limits) = limit_object {
        for (id, label) in [("primary", "Primary"), ("secondary", "Secondary")] {
            let Some(value) = limits.get(id).filter(|value| !value.is_null()) else {
                continue;
            };
            let window = value.as_object().ok_or(CodexError::InvalidResponse)?;
            let used_percent = optional_percent(window.get("usedPercent"))?;
            let duration_seconds = optional_duration(window.get("windowDurationMins"))?;
            let resets_at = optional_reset(window.get("resetsAt"))?;
            windows.push(UsageWindow {
                id: id.into(),
                label: label.into(),
                period: UsagePeriod::Custom,
                duration_seconds,
                used_percent,
                remaining_percent: used_percent.map(|used| 100.0 - used),
                resets_at,
                model: model.clone(),
                shared_quota_id: None,
            });
        }
    }
    let plan = optional_string(limit_object.and_then(|limits| limits.get("planType")))?;
    let account = optional_string(result.get("accountId"))?;
    let status = if windows.is_empty() {
        UsageStatus::Unavailable
    } else if windows.iter().any(|window| {
        window.used_percent.is_none()
            || window.duration_seconds.is_none()
            || window.resets_at.is_none()
    }) {
        UsageStatus::Partial
    } else {
        UsageStatus::Connected
    };
    let usage = ProviderUsage {
        provider: Provider::Codex,
        source: UsageSource::Cli,
        plan,
        account,
        status,
        windows,
        updated_at: Some(collected_at.to_rfc3339_opts(SecondsFormat::Secs, true)),
        error: None,
    };
    usage.validate().map_err(|_| CodexError::InvalidResponse)?;
    Ok(usage)
}

fn optional_percent(value: Option<&Value>) -> Result<Option<f64>, CodexError> {
    let Some(value) = value.filter(|value| !value.is_null()) else {
        return Ok(None);
    };
    let number = value.as_f64().ok_or(CodexError::InvalidResponse)?;
    if !number.is_finite() || !(0.0..=100.0).contains(&number) {
        return Err(CodexError::InvalidResponse);
    }
    Ok(Some(number))
}

fn optional_duration(value: Option<&Value>) -> Result<Option<u64>, CodexError> {
    let Some(value) = value.filter(|value| !value.is_null()) else {
        return Ok(None);
    };
    let minutes = value
        .as_u64()
        .filter(|minutes| *minutes > 0)
        .ok_or(CodexError::InvalidResponse)?;
    minutes
        .checked_mul(60)
        .map(Some)
        .ok_or(CodexError::InvalidResponse)
}

fn optional_reset(value: Option<&Value>) -> Result<Option<String>, CodexError> {
    let Some(value) = value.filter(|value| !value.is_null()) else {
        return Ok(None);
    };
    let seconds = value
        .as_i64()
        .filter(|seconds| (1_000_000_000..100_000_000_000).contains(seconds))
        .ok_or(CodexError::InvalidResponse)?;
    let reset = DateTime::<Utc>::from_timestamp(seconds, 0).ok_or(CodexError::InvalidResponse)?;
    Ok(Some(reset.to_rfc3339_opts(SecondsFormat::Secs, true)))
}

fn optional_string(value: Option<&Value>) -> Result<Option<String>, CodexError> {
    let Some(value) = value.filter(|value| !value.is_null()) else {
        return Ok(None);
    };
    let text = value
        .as_str()
        .filter(|text| !text.trim().is_empty())
        .ok_or(CodexError::InvalidResponse)?;
    Ok(Some(text.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn skips_notifications_and_returns_matching_result() {
        let (mut writer, mut reader) = tokio::io::duplex(512);
        writer
            .write_all(b"{\"method\":\"notice\"}\n{\"id\":2,\"result\":{\"rateLimits\":null}}\n")
            .await
            .unwrap();
        let result = receive(&mut reader, 2, &mut 0).await.unwrap();
        assert!(result.get("rateLimits").unwrap().is_null());
    }

    #[tokio::test]
    async fn reports_rpc_failure_without_returning_server_text() {
        let (mut writer, mut reader) = tokio::io::duplex(512);
        writer
            .write_all(b"{\"id\":2,\"error\":{\"message\":\"private detail\"}}\n")
            .await
            .unwrap();
        assert_eq!(
            receive(&mut reader, 2, &mut 0).await,
            Err(CodexError::RpcError)
        );
    }

    #[tokio::test]
    async fn rejects_oversized_output() {
        let (mut writer, mut reader) = tokio::io::duplex(MAX_LINE_BYTES + 10);
        let mut bytes = vec![b' '; MAX_LINE_BYTES + 1];
        bytes.push(b'\n');
        writer.write_all(&bytes).await.unwrap();
        assert_eq!(
            receive(&mut reader, 2, &mut 0).await,
            Err(CodexError::OutputTooLarge)
        );
    }

    #[tokio::test]
    async fn missing_executable_returns_unavailable_state() {
        let adapter = CodexAdapter::new("/quotabar/no-such-codex-executable");
        let usage = adapter.collect().await;
        assert_eq!(usage.status, UsageStatus::Unavailable);
        assert!(usage.windows.is_empty());
        assert_eq!(usage.updated_at, None);
    }
}
