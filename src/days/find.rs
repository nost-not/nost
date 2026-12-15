use std::{collections::HashMap, fs::read_to_string};

use crate::{days::models::DayFraction, projects::initialize::get_project_config_path};

pub fn get_days_file_path(not_path: &str, month: &str) -> String {
    format!("{}days/{}.ndjson", get_project_config_path(not_path), month)
}

/// Read the day fractions of a month (YYYY-MM) as a day -> fraction map.
pub fn find_day_fractions(not_path: &str, month: &str) -> HashMap<String, f32> {
    let content = read_to_string(get_days_file_path(not_path, month)).unwrap_or_default();

    content
        .lines()
        .filter(|line| !line.trim().is_empty())
        .filter_map(|line| serde_json::from_str::<DayFraction>(line.trim()).ok())
        .map(|day_fraction| (day_fraction.day, day_fraction.fraction))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::find_day_fractions;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn find_day_fractions_without_file_is_empty() {
        let dir = tempdir().unwrap();

        assert!(find_day_fractions(dir.path().to_str().unwrap(), "2026-12").is_empty());
    }

    #[test]
    fn find_day_fractions_reads_month_file() {
        let dir = tempdir().unwrap();
        let not_path = dir.path().to_str().unwrap();
        fs::create_dir_all(format!("{}/.nost/days", not_path)).unwrap();
        fs::write(
            format!("{}/.nost/days/2026-12.ndjson", not_path),
            "{\"day\":\"2026-12-11\",\"fraction\":0.5}\n\nnot json\n",
        )
        .unwrap();

        let fractions = find_day_fractions(not_path, "2026-12");

        assert_eq!(fractions.len(), 1);
        assert_eq!(fractions.get("2026-12-11"), Some(&0.5));
    }
}
