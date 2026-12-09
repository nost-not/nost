use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub not_path: PathBuf,
    pub language: String,
    pub work_day_last_hour: Option<u32>,
    pub claude_path: Option<String>,
    pub work_daily_rate: Option<f32>,
    pub work_currency: Option<String>,
}

impl Config {
    pub fn keys() -> &'static [&'static str] {
        &[
            "not_path",
            "language",
            "work_day_last_hour",
            "work_daily_rate",
            "work_currency",
            "claude_path",
        ]
    }

    pub fn get_value(&self, key: &str) -> Option<String> {
        match key {
            "not_path" => Some(self.not_path.to_string_lossy().into_owned()),
            "language" => Some(self.language.clone()),
            "work_day_last_hour" => self.work_day_last_hour.map(|h| h.to_string()),
            "claude_path" => self.claude_path.clone(),
            "work_daily_rate" => self.work_daily_rate.map(|r| r.to_string()),
            "work_currency" => self.work_currency.clone(),
            _ => None,
        }
    }
}
