use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct MonitorConfig {
    pub width: i32,
    pub height: i32,
    pub scale: i32,
    pub apply: bool,
}

impl Default for MonitorConfig {
    fn default() -> Self {
        MonitorConfig { width: 0, height: 0, scale: 100, apply: false }
    }
}
