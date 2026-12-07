//! Manual XFCE tray probe. Run with:
//! cargo run -p quotabar-desktop --bin t01_tray_spike --features tray-spike

use std::{thread, time::Duration};
use tauri::{
    image::Image,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager,
};

fn square_icon(rgb: [u8; 3]) -> Image<'static> {
    let pixels = (0..16 * 16)
        .flat_map(|_| [rgb[0], rgb[1], rgb[2], 255])
        .collect();
    Image::new_owned(pixels, 16, 16)
}

fn show_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        println!("window: show={:?}", window.show());
        let _ = window.set_focus();
    }
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let open = MenuItem::with_id(app, "open", "Abrir QuotaBar", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Sair", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &quit])?;
            let tray = TrayIconBuilder::with_id("t01-spike")
                .icon(square_icon([49, 116, 143]))
                .tooltip("QuotaBar T01")
                .menu(&menu)
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "open" => {
                        println!("menu: open");
                        show_window(app);
                    }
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
                        println!("tray: left click");
                        show_window(tray.app_handle());
                    }
                })
                .build(app)?;

            app.get_webview_window("main").unwrap().hide()?;
            println!("tray: created; window hidden");
            thread::spawn(move || {
                thread::sleep(Duration::from_secs(5));
                if let Err(error) = tray.set_icon(Some(square_icon([235, 111, 146]))) {
                    eprintln!("tray: icon update failed: {error}");
                } else {
                    println!("tray: icon update requested");
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("failed to run T01 tray spike");
}
