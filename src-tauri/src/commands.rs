use crate::input::simulate_press;
use crate::state::{SharedState, ANGLE_MAX, ANGLE_MIN, MULTIPLIER_MIN};
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

#[derive(Clone, Serialize)]
struct MeasurementPayload {
    distance_px: f64,
    press_ms: u64,
}

#[derive(Clone, Serialize)]
pub struct UserConfigResponse {
    multiplier: f64,
    #[serde(rename = "angleDeg")]
    angle_deg: f64,
    #[serde(rename = "angleMin")]
    angle_min: f64,
    #[serde(rename = "angleMax")]
    angle_max: f64,
    #[serde(rename = "multiplierMin")]
    multiplier_min: f64,
}

#[tauri::command]
pub fn get_user_config(state: State<SharedState>) -> Result<UserConfigResponse, String> {
    let s = state.lock().map_err(|e| e.to_string())?;
    Ok(UserConfigResponse {
        multiplier: s.multiplier,
        angle_deg: s.angle_deg,
        angle_min: ANGLE_MIN,
        angle_max: ANGLE_MAX,
        multiplier_min: MULTIPLIER_MIN,
    })
}

#[tauri::command]
pub fn set_multiplier(state: State<SharedState>, multiplier: f64) -> Result<(), String> {
    if multiplier <= MULTIPLIER_MIN {
        return Err(format!("倍率必须大于 {MULTIPLIER_MIN}"));
    }
    let mut s = state.lock().map_err(|e| e.to_string())?;
    s.multiplier = multiplier;
    s.save_config();
    Ok(())
}

#[tauri::command]
pub fn set_angle(state: State<SharedState>, angle_deg: f64) -> Result<(), String> {
    if angle_deg <= ANGLE_MIN || angle_deg >= ANGLE_MAX {
        return Err(format!("角度必须在 {ANGLE_MIN} 到 {ANGLE_MAX} 之间"));
    }
    let mut s = state.lock().map_err(|e| e.to_string())?;
    s.angle_deg = angle_deg;
    s.save_config();
    Ok(())
}

#[tauri::command]
pub fn set_last_measurement(
    app: AppHandle,
    state: State<SharedState>,
    distance_px: f64,
    press_ms: u64,
) -> Result<(), String> {
    {
        let mut s = state.lock().map_err(|e| e.to_string())?;
        s.last_distance_px = Some(distance_px);
        s.last_press_ms = Some(press_ms);
    }

    let payload = MeasurementPayload {
        distance_px,
        press_ms,
    };
    app.emit("measurement-updated", payload)
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub fn trigger_press(app: AppHandle, state: State<SharedState>) -> Result<(), String> {
    let state_clone = state.inner().clone();

    let press_ms = {
        let mut s = state_clone.lock().map_err(|e| e.to_string())?;

        if s.is_pressing {
            return Err("正在按压中".into());
        }

        let ms = s.last_press_ms.ok_or("尚未测量")?;
        s.is_pressing = true;
        ms
    };

    let app_clone = app.clone();

    std::thread::spawn(move || {
        let _ = app_clone.emit("press-started", ());

        simulate_press(press_ms);

        let _ = app_clone.emit("press-ended", ());

        if let Ok(mut s) = state_clone.lock() {
            s.is_pressing = false;
        }
    });

    Ok(())
}
