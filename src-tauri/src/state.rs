use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub const ANGLE_MIN: f64 = 0.0;
pub const ANGLE_MAX: f64 = 90.0;
pub const MULTIPLIER_MIN: f64 = 0.0;
pub const DEFAULT_MULTIPLIER: f64 = 1.0;
pub const DEFAULT_ANGLE_DEG: f64 = 30.0;

#[derive(Debug, Serialize, Deserialize)]
struct PersistedConfig {
    multiplier: f64,
    angle_deg: f64,
}

#[derive(Debug)]
pub struct AppState {
    pub multiplier: f64,
    pub angle_deg: f64,
    pub last_distance_px: Option<f64>,
    pub last_press_ms: Option<u64>,
    pub is_pressing: bool,
    pub config_path: PathBuf,
}

impl AppState {
    pub fn new(config_path: PathBuf) -> Self {
        let persisted = std::fs::read_to_string(&config_path)
            .ok()
            .and_then(|s| serde_json::from_str::<PersistedConfig>(&s).ok());

        let (multiplier, angle_deg) = match persisted {
            Some(c) => (c.multiplier, c.angle_deg),
            None => (DEFAULT_MULTIPLIER, DEFAULT_ANGLE_DEG),
        };

        Self {
            multiplier,
            angle_deg,
            last_distance_px: None,
            last_press_ms: None,
            is_pressing: false,
            config_path,
        }
    }

    pub fn save_config(&self) {
        let config = PersistedConfig {
            multiplier: self.multiplier,
            angle_deg: self.angle_deg,
        };
        if let Some(parent) = self.config_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(&config) {
            let _ = std::fs::write(&self.config_path, json);
        }
    }
}

pub type SharedState = Arc<Mutex<AppState>>;
