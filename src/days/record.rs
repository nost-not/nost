use std::{
    fs::{create_dir_all, read_to_string, write},
    io::Error,
};

use crate::days::{find::get_days_file_path, models::DayFraction};

/// Set the fraction of a day (YYYY-MM-DD). A full day (1.0) is the default,
/// so it removes the day from the file instead of writing it.
pub fn record_day_fraction(not_path: &str, day: &str, fraction: f32) -> Result<(), Error> {
    let path = get_days_file_path(not_path, &day[..7]);

    let mut lines: Vec<String> = read_to_string(&path)
        .unwrap_or_default()
        .lines()
        .filter(|line| !line.trim().is_empty())
        .filter(|line| {
            serde_json::from_str::<DayFraction>(line)
                .map(|day_fraction| day_fraction.day != day)
                .unwrap_or(true)
        })
        .map(|line| line.to_string())
        .collect();

    if fraction != 1.0 {
        let day_fraction = DayFraction {
            day: day.to_string(),
            fraction,
        };
        lines.push(serde_json::to_string(&day_fraction).map_err(|e| {
            Error::other(format!(
                "🛑 Failed to serialize day fraction to JSON: {}",
                e
            ))
        })?);
    }
    lines.sort();

    if let Some(parent) = std::path::Path::new(&path).parent() {
        create_dir_all(parent)
            .map_err(|e| Error::other(format!("🛑 Failed to create days directory: {}", e)))?;
    }

    let content = if lines.is_empty() {
        String::new()
    } else {
        format!("{}\n", lines.join("\n"))
    };
    write(&path, content)
        .map_err(|e| Error::other(format!("🛑 Failed to write days file '{}': {}", path, e)))
}

#[cfg(test)]
mod tests {
    use super::record_day_fraction;
    use crate::days::find::find_day_fractions;
    use tempfile::tempdir;

    #[test]
    fn record_day_fraction_sets_then_replaces_a_day() {
        let dir = tempdir().unwrap();
        let not_path = dir.path().to_str().unwrap();

        record_day_fraction(not_path, "2026-12-11", 0.5).unwrap();
        record_day_fraction(not_path, "2026-12-04", 0.5).unwrap();
        record_day_fraction(not_path, "2026-12-11", 0.25).unwrap();

        let fractions = find_day_fractions(not_path, "2026-12");
        assert_eq!(fractions.len(), 2);
        assert_eq!(fractions.get("2026-12-11"), Some(&0.25));
        assert_eq!(fractions.get("2026-12-04"), Some(&0.5));
    }

    #[test]
    fn record_full_day_removes_the_day() {
        let dir = tempdir().unwrap();
        let not_path = dir.path().to_str().unwrap();

        record_day_fraction(not_path, "2026-12-11", 0.5).unwrap();
        record_day_fraction(not_path, "2026-12-11", 1.0).unwrap();

        assert!(find_day_fractions(not_path, "2026-12").is_empty());
    }
}
