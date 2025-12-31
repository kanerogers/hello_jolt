use std::sync::LazyLock;

use arcshift::ArcShift;
use serde::{Deserialize, Serialize};

pub static CONFIG: std::sync::LazyLock<ArcShift<Config>> = LazyLock::new(|| {
    let config = match load_config() {
        Ok(config) => config,
        Err(e) => {
            eprintln!("Error loading config: {e:?}");
            Default::default()
        }
    };

    ArcShift::new(config)
});

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Config {
    pub camera_zoom: f32,
    pub camera_move_speed: f32,
    pub camera_look_speed: f32,
}

pub fn load_config() -> anyhow::Result<Config> {
    let config = std::fs::read("config.json")?;
    serde_json::from_slice(&config).map_err(anyhow::Error::from)
}
