use std::fs;

use chrono::{Datelike, Local, NaiveDate};

use crate::{
    commands::work_day_recap::{ask_claude, DEFAULT_CLAUDE_PATH},
    configurations::get::get_config,
    dates::validate::is_valid_month_string,
    files::build_paths::build_folder_path,
};

const SUMMARY_FILE: &str = "monthly-summary.work.md";
/// The work month runs from the 25th of the previous month to the 25th of the month.
const PERIOD_DAY: u32 = 25;

/// First day of `month` (1-12) of `year`, shifted by `offset` months.
fn first_of_month(year: i32, month: u32, offset: i32) -> NaiveDate {
    let index = year * 12 + month as i32 - 1 + offset;
    NaiveDate::from_ymd_opt(index.div_euclid(12), index.rem_euclid(12) as u32 + 1, 1).unwrap()
}

/// Days of the work month: from the 25th of the previous month (included)
/// to the 25th of the month (excluded), so that each day belongs to one month.
pub fn period_days(year: i32, month: u32) -> Vec<NaiveDate> {
    let start = first_of_month(year, month, -1)
        .with_day(PERIOD_DAY)
        .unwrap();
    let end = first_of_month(year, month, 0).with_day(PERIOD_DAY).unwrap();
    start.iter_days().take_while(|d| *d < end).collect()
}

fn month_name(month: u32, language: &str) -> &'static str {
    let index = month as usize - 1;
    match language {
        "fr" => [
            "janvier",
            "février",
            "mars",
            "avril",
            "mai",
            "juin",
            "juillet",
            "août",
            "septembre",
            "octobre",
            "novembre",
            "décembre",
        ][index],
        _ => [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ][index],
    }
}

pub fn summary_title(year: i32, month: u32, language: &str) -> String {
    let current = month_name(month, language);
    let previous = month_name(first_of_month(year, month, -1).month(), language);
    match language {
        "fr" => format!(
            "# Résumé du mois de {current} - du {PERIOD_DAY} {previous} au {PERIOD_DAY} {current}"
        ),
        _ => format!(
            "# Month summary for {current} - from {PERIOD_DAY} {previous} to {PERIOD_DAY} {current}"
        ),
    }
}

pub fn build_prompt(language: &str) -> String {
    let output_language = if language == "fr" {
        "French"
    } else {
        "English"
    };

    format!(
        "The work notes of one month are given on stdin, one per day, each starting with a `### YYYY-MM-DD` line. Write a concise summary of the month's work, in {output_language}.

Rules:
- Only a Markdown bullet list: no title, no heading, no introduction.
- Group by topic: one top-level bullet per topic (a short sentence ending with a period), with nested bullets for what was done.
- One short factual sentence per bullet. Keep only work-related content.
- Days without notes are time off: do not mention or infer them.
- Do not name people; say \"the team\", \"code pairing\", \"a colleague\" or the relevant function.
- Keep the project and product names exactly as written in the notes.
- Do not invent anything."
    )
}

/// Join the work notes of the given days, each under a `### YYYY-MM-DD` line.
/// Days without a work note, or with an empty one, are skipped.
pub fn gather_work_notes(not_path: &str, days: &[NaiveDate]) -> String {
    days.iter()
        .filter_map(|day| {
            let path = format!(
                "{}{:02}.work.md",
                build_folder_path(not_path, *day),
                day.day()
            );
            let content = fs::read_to_string(path).ok()?;
            let content = content.trim();
            (!content.is_empty()).then(|| format!("### {}\n\n{}", day.format("%Y-%m-%d"), content))
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn parse_month(month: Option<String>) -> Result<(i32, u32), String> {
    let Some(month) = month else {
        let today = Local::now().date_naive();
        return Ok((today.year(), today.month()));
    };
    if !is_valid_month_string(&month) {
        return Err(format!("invalid month \"{}\", use YYYY-MM", month));
    }
    let date = NaiveDate::parse_from_str(&format!("{}-01", month), "%Y-%m-%d")
        .map_err(|_| format!("invalid month \"{}\", use YYYY-MM", month))?;
    Ok((date.year(), date.month()))
}

pub fn work_month_recap(not_path: &str, month: Option<String>) {
    let config = get_config().unwrap_or_else(|e| {
        eprintln!("🛑 Cannot read the configuration: {}", e);
        std::process::exit(1);
    });
    let (year, month) = parse_month(month).unwrap_or_else(|e| {
        eprintln!("🛑 {}", e);
        std::process::exit(1);
    });

    let days = period_days(year, month);
    let notes = gather_work_notes(not_path, &days);
    if notes.is_empty() {
        eprintln!(
            "🛑 No work note found from {} to {}.",
            days[0],
            days[days.len() - 1]
        );
        std::process::exit(1);
    }

    println!(
        "Writing the work month recap of {}-{:02} with Claude...",
        year, month
    );
    let claude_path = config.claude_path.as_deref().unwrap_or(DEFAULT_CLAUDE_PATH);
    let summary =
        ask_claude(claude_path, &build_prompt(&config.language), &notes).unwrap_or_else(|e| {
            eprintln!("🛑 Claude failed: {}", e);
            std::process::exit(1);
        });

    let content = format!(
        "{}\n\n{}\n",
        summary_title(year, month, &config.language),
        summary.trim()
    );
    let path = format!("{}/{}/{:02}/{}", not_path, year, month, SUMMARY_FILE);
    fs::write(&path, &content).unwrap_or_else(|e| {
        eprintln!("🛑 Cannot write {}: {}", path, e);
        std::process::exit(1);
    });

    println!("\n{}", content);
    println!("✅ Work month recap written in {}", path);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn period_runs_from_25th_to_24th() {
        let days = period_days(2026, 11);
        assert_eq!(days.first(), Some(&date("2026-10-25")));
        assert_eq!(days.last(), Some(&date("2026-11-24")));
        assert_eq!(days.len(), 31);
    }

    #[test]
    fn period_of_january_starts_in_december() {
        let days = period_days(2027, 1);
        assert_eq!(days.first(), Some(&date("2026-12-25")));
        assert_eq!(days.last(), Some(&date("2027-01-24")));
    }

    #[test]
    fn title_in_french_and_english() {
        assert_eq!(
            summary_title(2026, 11, "fr"),
            "# Résumé du mois de novembre - du 25 octobre au 25 novembre"
        );
        assert_eq!(
            summary_title(2027, 1, "en"),
            "# Month summary for January - from 25 December to 25 January"
        );
    }

    #[test]
    fn parse_month_rejects_bad_values() {
        assert_eq!(parse_month(Some("2026-11".into())), Ok((2026, 11)));
        assert!(parse_month(Some("2026-13".into())).is_err());
        assert!(parse_month(Some("11-2026".into())).is_err());
    }

    #[test]
    fn gathers_only_existing_work_notes() {
        let dir = tempfile::tempdir().unwrap();
        let not_path = dir.path().to_str().unwrap();
        let write = |day: &str, name: &str, content: &str| {
            let d = date(day);
            let folder = build_folder_path(not_path, d);
            fs::create_dir_all(&folder).unwrap();
            fs::write(format!("{}{:02}.{}.md", folder, d.day(), name), content).unwrap();
        };
        write("2026-11-02", "work", "# Lundi\n\n- migration\n");
        write("2026-11-03", "default", "perso");
        write("2026-11-04", "work", "  \n");

        let days = period_days(2026, 11);
        assert_eq!(
            gather_work_notes(not_path, &days),
            "### 2026-11-02\n\n# Lundi\n\n- migration"
        );
    }
}
