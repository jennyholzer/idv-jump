mod commands;
mod input;
mod state;

use serde::Serialize;
use state::SharedState;
use std::sync::{Arc, Mutex};
use tauri::{Emitter, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Shortcut, ShortcutState};

#[derive(Clone, Serialize)]
struct ShowOverlayPayload {
    origin: PointPayload,
    config: OverlayConfigPayload,
}

#[derive(Clone, Serialize)]
struct PointPayload {
    x: f64,
    y: f64,
}

#[derive(Clone, Serialize)]
struct OverlayConfigPayload {
    #[serde(rename = "angleDeg")]
    angle_deg: f64,
    multiplier: f64,
    #[serde(rename = "lineColor")]
    line_color: String,
    #[serde(rename = "activeLineColor")]
    active_line_color: String,
    #[serde(rename = "pointColor")]
    point_color: String,
    #[serde(rename = "lineWidth")]
    line_width: f64,
    #[serde(rename = "showText")]
    show_text: bool,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() != ShortcutState::Pressed {
                        return;
                    }

                    let q_shortcut = Shortcut::new(None, Code::KeyQ);
                    let space_shortcut = Shortcut::new(None, Code::Space);

                    if *shortcut == q_shortcut {
                        handle_q_pressed(app);
                    } else if *shortcut == space_shortcut {
                        handle_space_pressed(app);
                    }
                })
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            commands::get_user_config,
            commands::set_multiplier,
            commands::set_angle,
            commands::set_last_measurement,
            commands::trigger_press,
        ])
        .setup(|app| {
            let config_path = app.path().app_data_dir()?.join("config.json");
            let app_state = state::AppState::new(config_path);
            app.manage(Arc::new(Mutex::new(app_state)) as SharedState);

            let q_shortcut = Shortcut::new(None, Code::KeyQ);
            let space_shortcut = Shortcut::new(None, Code::Space);

            app.global_shortcut().register(q_shortcut)?;
            app.global_shortcut().register(space_shortcut)?;

            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| match &event {
            #[cfg(target_os = "macos")]
            tauri::RunEvent::Reopen { .. } => {
                if let Some(main_win) = app.get_webview_window("main") {
                    let _ = main_win.show();
                    let _ = main_win.set_focus();
                }
            }
            tauri::RunEvent::WindowEvent {
                label,
                event: tauri::WindowEvent::CloseRequested { .. },
                ..
            } => {
                if label == "main" {
                    app.exit(0);
                }
            }
            _ => {}
        });
}

fn handle_q_pressed(app: &tauri::AppHandle) {
    let state = app.state::<SharedState>();

    let (multiplier, angle_deg) = {
        let s = match state.lock() {
            Ok(s) => s,
            Err(_) => return,
        };
        (s.multiplier, s.angle_deg)
    };

    let (mouse_x, mouse_y) = match input::get_mouse_position() {
        Some(pos) => pos,
        None => {
            let _ = app.emit(
                "error-message",
                serde_json::json!({"message": "无法获取鼠标位置"}),
            );
            return;
        }
    };

    // macOS: enigo returns logical coordinates (points), no conversion needed
    // Windows: enigo returns physical pixels, must divide by scale factor
    let (logical_x, logical_y) = {
        #[cfg(target_os = "windows")]
        {
            let scale_factor = app
                .get_webview_window("overlay")
                .and_then(|w| w.current_monitor().ok().flatten())
                .map(|m| m.scale_factor())
                .unwrap_or(1.0);
            (mouse_x as f64 / scale_factor, mouse_y as f64 / scale_factor)
        }
        #[cfg(not(target_os = "windows"))]
        {
            (mouse_x as f64, mouse_y as f64)
        }
    };

    let payload = ShowOverlayPayload {
        origin: PointPayload {
            x: logical_x,
            y: logical_y,
        },
        config: OverlayConfigPayload {
            angle_deg,
            multiplier,
            line_color: "rgba(255, 255, 255, 0.45)".into(),
            active_line_color: "rgba(0, 255, 180, 0.95)".into(),
            point_color: "rgba(255, 255, 255, 0.95)".into(),
            line_width: 2.0,
            show_text: true,
        },
    };

    // Windows: minimize to keep taskbar icon; macOS: hide (Dock handles reopen)
    if let Some(main_win) = app.get_webview_window("main") {
        #[cfg(target_os = "windows")]
        let _ = main_win.minimize();
        #[cfg(not(target_os = "windows"))]
        let _ = main_win.hide();
    }

    if let Some(overlay) = app.get_webview_window("overlay") {
        #[cfg(target_os = "windows")]
        {
            let _ = overlay.set_fullscreen(true);
        }
        #[cfg(not(target_os = "windows"))]
        {
            // macOS: avoid native fullscreen which creates a new desktop space
            if let Ok(Some(monitor)) = overlay.current_monitor() {
                let pos = monitor.position();
                let size = monitor.size();
                let _ = overlay.set_position(tauri::Position::Physical(
                    tauri::PhysicalPosition::new(pos.x, pos.y),
                ));
                let _ = overlay.set_size(tauri::Size::Physical(tauri::PhysicalSize::new(
                    size.width,
                    size.height,
                )));
            }
        }
        // Don't show here — let the frontend show after clearing canvas
    }

    let _ = app.emit("show-overlay", payload);
}

fn handle_space_pressed(app: &tauri::AppHandle) {
    let state_clone = app.state::<SharedState>().inner().clone();

    // Don't trigger if overlay is visible (user is measuring)
    if let Some(overlay) = app.get_webview_window("overlay") {
        if overlay.is_visible().unwrap_or(false) {
            return;
        }
    }

    let press_ms = {
        let mut s = match state_clone.lock() {
            Ok(s) => s,
            Err(_) => return,
        };

        if s.is_pressing {
            return;
        }

        match s.last_press_ms {
            Some(ms) => {
                s.is_pressing = true;
                ms
            }
            None => {
                let _ = app.emit(
                    "error-message",
                    serde_json::json!({"message": "尚未完成测量，请先按 Q 创建起点并按 E 确认。"}),
                );
                return;
            }
        }
    };

    let app_clone = app.clone();

    std::thread::spawn(move || {
        let _ = app_clone.emit("press-started", ());

        input::simulate_press(press_ms);

        let _ = app_clone.emit("press-ended", ());

        if let Ok(mut s) = state_clone.lock() {
            s.is_pressing = false;
        }
    });
}
