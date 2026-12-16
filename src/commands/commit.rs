use std::process::Command;

use chrono::{Datelike, Duration, NaiveDate, Weekday};

use crate::{commands::work::resolve_work_day, files::build_paths::build_folder_path};

/// Folder of nost's own data (events, work days), always committed with the notes.
const NOST_DATA_DIR: &str = ".nost/";

const MONTHS_EN: [&str; 12] = [
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];

/// A path changed in the notes repo, as `git status` lists it.
#[derive(Debug, PartialEq)]
pub struct Change {
    pub path: String,
    pub untracked: bool,
}

#[derive(Debug, Default, PartialEq)]
pub struct Selection {
    /// Notes of the day and nost data: committed.
    pub day: Vec<String>,
    /// Notes of the previous days up to the previous work day: committed, but shown.
    pub previous_days: Vec<String>,
    /// Anything else: left out of the commit.
    pub others: Vec<String>,
}

pub fn previous_work_day(date: NaiveDate) -> NaiveDate {
    let mut previous = date - Duration::days(1);
    while matches!(previous.weekday(), Weekday::Sat | Weekday::Sun) {
        previous -= Duration::days(1);
    }
    previous
}

/// Folder of a day's notes, relative to the notes repo, e.g. `2026/12/3/16/`.
fn day_folder(date: NaiveDate) -> String {
    build_folder_path("", date)
        .trim_start_matches('/')
        .to_string()
}

/// Sort the changed paths: the day's notes and nost data, the notes of the days
/// since the previous work day (e.g. the weekend and Friday on a Monday), the rest.
pub fn select_changes(changes: &[Change], date: NaiveDate) -> Selection {
    let day = day_folder(date);
    let mut previous_folders = Vec::new();
    let mut previous = date - Duration::days(1);
    while previous >= previous_work_day(date) {
        previous_folders.push(day_folder(previous));
        previous -= Duration::days(1);
    }

    let mut selection = Selection::default();
    for change in changes {
        let path = change.path.clone();
        if path.starts_with(&day) || path.starts_with(NOST_DATA_DIR) {
            selection.day.push(path);
        } else if previous_folders.iter().any(|f| path.starts_with(f)) {
            selection.previous_days.push(path);
        } else {
            selection.others.push(path);
        }
    }
    selection
}

fn ordinal(day: u32) -> String {
    let suffix = match day {
        11..=13 => "th",
        _ => match day % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        },
    };
    format!("{}{}", day, suffix)
}

/// `Add 16th of december` for a new day, `Complete 16th of december` once it has been committed.
pub fn commit_message(date: NaiveDate, changes: &[Change]) -> String {
    let day = day_folder(date);
    let already_committed = changes
        .iter()
        .any(|c| c.path.starts_with(&day) && !c.untracked);
    let verb = if already_committed { "Complete" } else { "Add" };
    format!(
        "{} {} of {}",
        verb,
        ordinal(date.day()),
        MONTHS_EN[date.month0() as usize]
    )
}

/// Parse `git status --porcelain=v1 -z -uall`.
pub fn parse_status(output: &str) -> Vec<Change> {
    let mut changes = Vec::new();
    let mut entries = output.split('\0').filter(|e| !e.is_empty());
    while let Some(entry) = entries.next() {
        if entry.len() < 4 {
            continue;
        }
        let (status, path) = entry.split_at(3);
        // A rename or copy is followed by its original path: commit both sides.
        if status.starts_with('R') || status.starts_with('C') {
            if let Some(original) = entries.next() {
                changes.push(Change {
                    path: original.to_string(),
                    untracked: false,
                });
            }
        }
        changes.push(Change {
            path: path.to_string(),
            untracked: status.starts_with("??"),
        });
    }
    changes
}

fn git(not_path: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(not_path)
        .args(args)
        .output()
        .map_err(|e| format!("cannot run git: {}", e))?;
    if !output.status.success() {
        return Err(format!(
            "git {} failed:\n{}{}",
            args.first().unwrap_or(&""),
            String::from_utf8_lossy(&output.stderr),
            String::from_utf8_lossy(&output.stdout)
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

fn exit_with(message: String) -> ! {
    eprintln!("🛑 {}", message);
    std::process::exit(1);
}

pub fn commit(not_path: &str, date_in_string: Option<String>) {
    let day = resolve_work_day(date_in_string);
    let date = NaiveDate::parse_from_str(&day, "%Y-%m-%d").unwrap();

    let status = git(not_path, &["status", "--porcelain=v1", "-z", "-uall"])
        .unwrap_or_else(|e| exit_with(e));
    let changes = parse_status(&status);
    let selection = select_changes(&changes, date);

    if selection.day.is_empty() && selection.previous_days.is_empty() {
        println!("Nothing to commit for {}.", day);
    } else {
        let message = commit_message(date, &changes);
        let paths: Vec<&str> = selection
            .day
            .iter()
            .chain(selection.previous_days.iter())
            .map(String::as_str)
            .collect();

        let mut add = vec!["add", "--"];
        add.extend(&paths);
        git(not_path, &add).unwrap_or_else(|e| exit_with(e));
        // Commit only these paths: anything else already staged stays out.
        let mut commit = vec!["commit", "-m", &message, "--"];
        commit.extend(&paths);
        git(not_path, &commit).unwrap_or_else(|e| exit_with(e));

        println!("✅ Committed \"{}\":", message);
        for path in &selection.day {
            println!("  {}", path);
        }
        if !selection.previous_days.is_empty() {
            println!("\nℹ️  Also committed, from the previous days:");
            for path in &selection.previous_days {
                println!("  {}", path);
            }
        }
    }

    if !selection.others.is_empty() {
        println!("\n⚠️  Other changes, not committed:");
        for path in &selection.others {
            println!("  {}", path);
        }
        println!("Check them with: git -C {} status", not_path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    fn change(path: &str, untracked: bool) -> Change {
        Change {
            path: path.to_string(),
            untracked,
        }
    }

    #[test]
    fn test_parse_status() {
        let output =
            " M .nost/events/2026-12.ndjson\0?? 2026/12/3/16/16.work.md\0R  new.md\0old.md\0";
        assert_eq!(
            parse_status(output),
            vec![
                change(".nost/events/2026-12.ndjson", false),
                change("2026/12/3/16/16.work.md", true),
                change("old.md", false),
                change("new.md", false),
            ]
        );
    }

    #[test]
    fn test_select_changes_sorts_day_previous_day_and_others() {
        let changes = vec![
            change(".nost/events/2026-12.ndjson", false),
            change("2026/12/3/16/16.work.md", true),
            change("2026/12/3/15/15.work.md", false),
            change("2026/12/3/14/14.default.md", false),
            change("scripts/tool.py", false),
        ];
        let selection = select_changes(&changes, date("2026-12-16"));
        assert_eq!(
            selection.day,
            vec![".nost/events/2026-12.ndjson", "2026/12/3/16/16.work.md"]
        );
        assert_eq!(selection.previous_days, vec!["2026/12/3/15/15.work.md"]);
        assert_eq!(
            selection.others,
            vec!["2026/12/3/14/14.default.md", "scripts/tool.py"]
        );
    }

    #[test]
    fn test_select_changes_on_monday_takes_the_weekend_and_friday() {
        let changes = vec![
            change("2026/12/2/11/11.work.md", false),
            change("2026/12/2/12/12.default.md", true),
            change("2026/12/2/13/13.default.md", true),
            change("2026/12/2/10/10.work.md", false),
        ];
        let selection = select_changes(&changes, date("2026-12-14"));
        assert_eq!(
            selection.previous_days,
            vec![
                "2026/12/2/11/11.work.md",
                "2026/12/2/12/12.default.md",
                "2026/12/2/13/13.default.md"
            ]
        );
        assert_eq!(selection.others, vec!["2026/12/2/10/10.work.md"]);
    }

    #[test]
    fn test_commit_message() {
        let new_day = vec![change("2026/12/3/16/16.work.md", true)];
        assert_eq!(
            commit_message(date("2026-12-16"), &new_day),
            "Add 16th of december"
        );
        let committed_day = vec![change("2026/12/3/16/16.work.md", false)];
        assert_eq!(
            commit_message(date("2026-12-16"), &committed_day),
            "Complete 16th of december"
        );
        assert_eq!(
            commit_message(date("2026-12-01"), &[]),
            "Add 1st of december"
        );
    }
}
