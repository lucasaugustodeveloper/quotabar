use std::sync::Arc;
use std::time::Duration;

use quotabar_core::{
    codex::CodexAdapter,
    scheduler::{Scheduler, SchedulerConfig, SystemClock, UsageSnapshot},
};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager,
};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_notification::NotificationExt;

mod alerts;
mod presentation;
mod settings;
mod tray_art;

use settings::{Preferences, SettingsStore};

#[cfg(target_os = "linux")]
fn should_disable_dmabuf(nvidia_driver_present: bool, renderer_override_present: bool) -> bool {
    nvidia_driver_present && !renderer_override_present
}

#[cfg(target_os = "linux")]
fn configure_webkit_renderer() {
    let nvidia_driver_present = std::path::Path::new("/proc/driver/nvidia/version").exists();
    let renderer_override_present = std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_some();
    if should_disable_dmabuf(nvidia_driver_present, renderer_override_present) {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }
}

fn show_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

#[tauri::command]
fn get_usage_snapshot(scheduler: tauri::State<'_, Arc<Scheduler>>) -> UsageSnapshot {
    scheduler.snapshot()
}

#[tauri::command]
fn get_preferences(store: tauri::State<'_, Arc<SettingsStore>>) -> Preferences {
    store.get()
}

#[tauri::command]
fn save_preferences(
    preferences: Preferences,
    store: tauri::State<'_, Arc<SettingsStore>>,
    scheduler: tauri::State<'_, Arc<Scheduler>>,
) -> Result<Preferences, &'static str> {
    store.save(preferences.clone())?;
    scheduler.set_refresh_interval(Duration::from_secs(
        u64::from(preferences.refresh_minutes) * 60,
    ));
    scheduler.set_enabled(preferences.codex_enabled);
    Ok(preferences)
}

#[tauri::command]
async fn refresh_usage(
    scheduler: tauri::State<'_, Arc<Scheduler>>,
) -> Result<UsageSnapshot, &'static str> {
    scheduler.refresh_now().await;
    Ok(scheduler.snapshot())
}

#[tauri::command]
fn get_autostart(app: tauri::AppHandle) -> Result<bool, &'static str> {
    app.autolaunch()
        .is_enabled()
        .map_err(|_| "Falha ao consultar início automático")
}

#[tauri::command]
fn set_autostart(app: tauri::AppHandle, enabled: bool) -> Result<bool, &'static str> {
    if enabled {
        app.autolaunch()
            .enable()
            .map_err(|_| "Falha ao ativar início automático")?;
    } else {
        app.autolaunch()
            .disable()
            .map_err(|_| "Falha ao desativar início automático")?;
    }
    get_autostart(app)
}

#[tauri::command]
fn test_notification(app: tauri::AppHandle) -> Result<(), &'static str> {
    app.notification()
        .builder()
        .title("QuotaBar · teste")
        .body("As notificações do QuotaBar estão disponíveis nesta sessão.")
        .show()
        .map_err(|_| "Falha ao enviar notificação")
}

fn main() {
    #[cfg(target_os = "linux")]
    configure_webkit_renderer();

    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .invoke_handler(tauri::generate_handler![
            get_usage_snapshot,
            get_preferences,
            save_preferences,
            refresh_usage,
            get_autostart,
            set_autostart,
            test_notification
        ])
        .setup(|app| {
            let path = app.path().app_config_dir()?.join("preferences.json");
            let settings = Arc::new(SettingsStore::load(path)?);
            let preferences = settings.get();
            let scheduler = Arc::new(Scheduler::new(
                CodexAdapter::default(),
                SystemClock,
                SchedulerConfig {
                    refresh_interval: Duration::from_secs(
                        u64::from(preferences.refresh_minutes) * 60,
                    ),
                    stale_after: Duration::from_secs(u64::from(preferences.refresh_minutes) * 60),
                    ..SchedulerConfig::default()
                },
            ));
            scheduler.set_enabled(preferences.codex_enabled);
            app.manage(Arc::clone(&settings));
            app.manage(Arc::clone(&scheduler));
            let (shutdown, receiver) = tokio::sync::watch::channel(false);
            app.manage(shutdown);
            let driver = Arc::clone(&scheduler);
            tauri::async_runtime::spawn(async move { driver.run(receiver).await });

            let open = MenuItem::with_id(app, "open", "Abrir QuotaBar", true, None::<&str>)?;
            let summary = MenuItem::with_id(app, "summary", "Codex: N/D", false, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Sair", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &summary, &quit])?;

            let tray = TrayIconBuilder::with_id("quotabar")
                .icon(
                    tray_art::render(tray_art::TrayValues::default())
                        .unwrap_or_else(|| tauri::include_image!("icons/icon.png")),
                )
                .tooltip("QuotaBar")
                .menu(&menu)
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "open" => show_window(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_window(tray.app_handle());
                    }
                })
                .build(app)?;

            let summary_scheduler = Arc::clone(&scheduler);
            let summary_settings = Arc::clone(&settings);
            let notification_app = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let mut interval = tokio::time::interval(std::time::Duration::from_secs(3));
                let mut alert_monitor = alerts::AlertMonitor::new();
                let mut previous_values = tray_art::TrayValues::default();
                loop {
                    interval.tick().await;
                    let preferences = summary_settings.get();
                    let snapshot = summary_scheduler.snapshot();
                    let label = if preferences.codex_enabled {
                        presentation::tray_summary(&snapshot)
                    } else {
                        "Codex: desabilitado".into()
                    };
                    let _ = summary.set_text(&label);
                    let _ = tray.set_tooltip(Some(&format!("QuotaBar — {label}")));
                    let values =
                        tray_art::TrayValues::from_snapshot(&snapshot, preferences.codex_enabled);
                    if values != previous_values {
                        if let Some(icon) = tray_art::render(values) {
                            if tray.set_icon(Some(icon)).is_ok() {
                                previous_values = values;
                            }
                        }
                    }
                    for alert in alert_monitor.observe(
                        &snapshot,
                        preferences.codex_enabled && preferences.notifications_enabled,
                    ) {
                        let _ = notification_app
                            .notification()
                            .builder()
                            .title(alert.title)
                            .body(alert.body)
                            .show();
                    }
                }
            });

            if let Some(window) = app.get_webview_window("main") {
                window.hide()?;
            }

            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .run(tauri::generate_context!())
        .expect("failed to run QuotaBar");
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::should_disable_dmabuf;

    #[test]
    fn webkit_workaround_only_applies_to_nvidia_without_user_override() {
        assert!(should_disable_dmabuf(true, false));
        assert!(!should_disable_dmabuf(false, false));
        assert!(!should_disable_dmabuf(true, true));
    }
}

#[cfg(test)]
mod integration_tests {
    use std::future::Future;
    use std::pin::Pin;
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    use chrono::{TimeZone, Utc};
    use quotabar_core::codex::normalize_rate_limits;
    use quotabar_core::scheduler::{Clock, Scheduler, SchedulerConfig, UsageCollector};
    use quotabar_core::{ProviderUsage, UsageStatus};
    use serde_json::json;

    use super::presentation::tray_summary;

    #[derive(Clone)]
    struct TestClock(Arc<Mutex<Instant>>);

    impl Clock for TestClock {
        fn now(&self) -> Instant {
            *self.0.lock().unwrap()
        }
    }

    struct Responses(Mutex<Vec<ProviderUsage>>);

    impl UsageCollector for Responses {
        fn collect(&self) -> Pin<Box<dyn Future<Output = ProviderUsage> + Send + '_>> {
            Box::pin(async { self.0.lock().unwrap().remove(0) })
        }
    }

    #[tokio::test]
    async fn normalized_collection_flows_through_cache_tray_and_ipc_snapshot() {
        let usage = normalize_rate_limits(
            &json!({"rateLimits": {"primary": {"usedPercent": 42, "windowDurationMins": 300, "resetsAt": 1767243600}}}),
            Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap(),
        )
        .unwrap();
        let mut failure = usage.clone();
        failure.status = UsageStatus::Error;
        failure.windows.clear();
        let clock = TestClock(Arc::new(Mutex::new(Instant::now())));
        let scheduler = Scheduler::new(
            Responses(Mutex::new(vec![usage, failure])),
            clock.clone(),
            SchedulerConfig {
                jitter: 0.0,
                ..SchedulerConfig::default()
            },
        );

        scheduler.refresh_now().await;
        let current = scheduler.snapshot();
        assert_eq!(tray_summary(&current), "Codex: 58% restante");
        let ipc = serde_json::to_value(&current).unwrap();
        assert_eq!(ipc["usage"]["windows"][0]["remainingPercent"], 58.0);
        assert_eq!(
            ipc["usage"]["windows"][0]["resetsAt"],
            "2026-01-01T05:00:00Z"
        );

        scheduler.refresh_now().await;
        *clock.0.lock().unwrap() += Duration::from_secs(300);
        let stale = scheduler.snapshot();
        assert!(stale.stale);
        assert_eq!(stale.usage.as_ref().unwrap().status, UsageStatus::Stale);
        assert_eq!(
            stale.last_failure.as_ref().unwrap().status,
            UsageStatus::Error
        );
        assert_eq!(tray_summary(&stale), "Codex: 58% restante (antigo)");
        assert_eq!(
            serde_json::to_value(stale).unwrap()["usage"]["windows"][0]["remainingPercent"],
            58.0
        );
    }
}
