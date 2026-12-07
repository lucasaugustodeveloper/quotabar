use quotabar_core::codex::CodexAdapter;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let usage = CodexAdapter::default().collect().await;
    println!("status={:?}", usage.status);
    println!("window_count={}", usage.windows.len());
    println!("plan_present={}", usage.plan.is_some());
    println!("account_present={}", usage.account.is_some());
    for window in &usage.windows {
        println!(
            "window={} used_present={} duration_present={} reset_present={}",
            window.id,
            window.used_percent.is_some(),
            window.duration_seconds.is_some(),
            window.resets_at.is_some()
        );
    }
    if let Some(error) = usage.error {
        println!("error={error}");
    }
}
