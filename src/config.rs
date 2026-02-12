use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const CONFIG_FILE: &str = "vrc-tools.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_osc_ip")]
    pub osc_ip: String,
    #[serde(default = "default_osc_port")]
    pub osc_port: u16,
    #[serde(default)]
    pub model_path: String,
    #[serde(default)]
    pub mic_device: String,
    #[serde(default = "default_sample_rate")]
    pub sample_rate: u32,
}

fn default_osc_ip() -> String {
    "127.0.0.1".into()
}
fn default_osc_port() -> u16 {
    9000
}
fn default_sample_rate() -> u32 {
    16000
}

impl Default for Config {
    fn default() -> Self {
        Self {
            osc_ip: default_osc_ip(),
            osc_port: default_osc_port(),
            model_path: String::new(),
            mic_device: String::new(),
            sample_rate: default_sample_rate(),
        }
    }
}

impl Config {
    pub fn load() -> Self {
        let path = PathBuf::from(CONFIG_FILE);
        if path.exists() {
            match std::fs::read_to_string(&path) {
                Ok(s) => serde_json::from_str(&s).unwrap_or_default(),
                Err(_) => Self::default(),
            }
        } else {
            Self::default()
        }
    }

    pub fn save(&self) -> eyre::Result<()> {
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(CONFIG_FILE, json)?;
        Ok(())
    }
}
