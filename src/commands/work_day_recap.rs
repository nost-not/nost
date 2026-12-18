use std::{
    fs,
    io::Write,
    process::{Command, Stdio},
};

use chrono::{Datelike, Duration, NaiveDate, Weekday};

use crate::{
    commands::work::resolve_work_day,
    configurations::get::get_config,
    files::{build_paths::build_folder_path, name::name_from_iso_date_str},
};

const RECAP_HEADING: &str = "## Bilan";
pub const DEFAULT_CLAUDE_PATH: &str = "claude";

pub fn next_work_day(date: NaiveDate) -> NaiveDate {
    let mut next = date + Duration::days(1);
    while matches!(next.weekday(), Weekday::Sat | Weekday::Sun) {
        next += Duration::days(1);
    }
    next
}

fn weekday_name(date: NaiveDate, language: &str) -> &'static str {
    let index = date.weekday().num_days_from_monday() as usize;
    match language {
        "fr" => [
            "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche",
        ][index],
        _ => [
            "monday",
            "tuesday",
            "wednesday",
            "thursday",
            "friday",
            "saturday",
            "sunday",
        ][index],
    }
}

pub fn build_prompt(date: NaiveDate, language: &str) -> String {
    let today = weekday_name(date, language);
    let next = weekday_name(next_work_day(date), language);
    let output_language = if language == "fr" {
        "French"
    } else {
        "English"
    };

    format!(
        "The work note of the day is given on stdin. Write a short recap of the day for my team, in {output_language}.

Format:
- One Markdown list, no blank line inside it. Two top-level bullets for the days, written exactly `- {today}:` and `- {next}:` (lowercase).
- Each item is a sub-bullet indented by 2 spaces: `  - <Topic> : <what>.` The topic is the project or subject as named in the note.
- An item listing contents (deploy, release...) ends with `:` and its contents are sub-sub-bullets indented by 4 spaces: nouns without article, no final period.
- Example:
- {today}:
  - Admin : correctif du timeout déployé en prod.
  - k8s : déploiement de configurations préparé, lancement prévu à 15h. Il contient :
    - suppression des anciennes clés de signature
    - nouvelles plages d'IP
  - Image Docker : on garde l'ancienne ou on passe sur latest ?
- {next}:
  - 10h: weekly
  - Certificats : reprendre le renouvellement.

Content:
- `{today}`: what was done today, from the note. Ignore the section recapping the previous day, except for items that were also worked on today.
- `{next}`: what is planned for {next}: leftovers from today, todos and next steps found in the note. Meetings with a fixed time first (e.g. `14h: ...`).
- One short factual line per item, grouped by topic, small items merged. State the status in words (deployed, in review, to finish, blocked).
- Done items in nominal style (\"vérification des données\"), not passive sentences (\"les données ont été vérifiées\").
- Keep open questions as items ending with `?`, in a short indirect form (\"le job a disparu, suppression manuelle ou auto ?\").
- Do not name people; say \"the team\", \"a colleague\" or the organisation. Use an initial only if unavoidable.
- Keep the project and product names exactly as written in the note.
- Do not invent anything. Output only the list, no heading, no introduction."
    )
}

/// Replace the body of the `## Bilan` section, or append the section if missing.
pub fn upsert_recap_section(note: &str, recap: &str) -> String {
    let section = format!("{}\n\n{}\n", RECAP_HEADING, recap.trim());
    let lines: Vec<&str> = note.lines().collect();

    let Some(start) = lines
        .iter()
        .rposition(|line| line.trim_end() == RECAP_HEADING)
    else {
        return format!("{}\n\n{}", note.trim_end(), section);
    };
    let end = lines[start + 1..]
        .iter()
        .position(|line| line.starts_with("## ") || line.starts_with("# "))
        .map(|offset| start + 1 + offset)
        .unwrap_or(lines.len());

    let before = lines[..start].join("\n");
    let after = lines[end..].join("\n");
    let mut result = format!("{}\n\n{}", before.trim_end(), section);
    if !after.is_empty() {
        result = format!("{}\n{}\n", result, after.trim_end());
    }
    result
}

/// Describe a failed `claude` run: its exit status and what it printed.
/// `claude -p` prints some errors (e.g. "Not logged in") on stdout, not stderr.
pub fn failure_message(status: &str, stderr: &str, stdout: &str) -> String {
    let details = [stderr.trim(), stdout.trim()]
        .into_iter()
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    if details.is_empty() {
        format!("claude {} without any output", status)
    } else {
        format!("claude {}:\n{}", status, details)
    }
}

pub fn ask_claude(claude_path: &str, prompt: &str, note: &str) -> Result<String, String> {
    let mut child = Command::new(claude_path)
        .args(["-p", prompt, "--output-format", "text"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            format!(
                "cannot run \"{}\": {}.\n\
                 Install Claude Code (https://claude.com/claude-code) or set `claude_path` in the nost configuration.",
                claude_path, e
            )
        })?;

    child
        .stdin
        .take()
        .ok_or("cannot write to claude")?
        .write_all(note.as_bytes())
        .map_err(|e| e.to_string())?;

    let output = child.wait_with_output().map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(failure_message(
            &output.status.to_string(),
            &String::from_utf8_lossy(&output.stderr),
            &String::from_utf8_lossy(&output.stdout),
        ));
    }

    let recap = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if recap.is_empty() {
        return Err("claude returned an empty recap".to_string());
    }
    Ok(recap)
}

pub fn work_day_recap(not_path: &str, date_in_string: Option<String>) {
    let config = get_config().unwrap_or_else(|e| {
        eprintln!("🛑 Cannot read the configuration: {}", e);
        std::process::exit(1);
    });
    let day = resolve_work_day(date_in_string);
    let date = NaiveDate::parse_from_str(&day, "%Y-%m-%d").unwrap();

    let note_path = format!(
        "{}{}.work.md",
        build_folder_path(not_path, date),
        name_from_iso_date_str(&day)
    );
    let note = fs::read_to_string(&note_path).unwrap_or_else(|e| {
        eprintln!("🛑 Cannot read the work note {}: {}", note_path, e);
        std::process::exit(1);
    });

    println!("Writing the work day recap of {} with Claude...", day);
    let claude_path = config.claude_path.as_deref().unwrap_or(DEFAULT_CLAUDE_PATH);
    let recap = ask_claude(claude_path, &build_prompt(date, &config.language), &note)
        .unwrap_or_else(|e| {
            eprintln!("🛑 Claude failed: {}", e);
            std::process::exit(1);
        });

    fs::write(&note_path, upsert_recap_section(&note, &recap)).unwrap_or_else(|e| {
        eprintln!("🛑 Cannot write the work note {}: {}", note_path, e);
        std::process::exit(1);
    });

    println!("\n{}\n", recap);
    println!("✅ Work day recap written in {}", note_path);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn test_next_work_day_midweek() {
        assert_eq!(next_work_day(date("2026-12-02")), date("2026-12-03"));
    }

    #[test]
    fn test_next_work_day_skips_weekend() {
        assert_eq!(next_work_day(date("2026-12-04")), date("2026-12-07"));
        assert_eq!(next_work_day(date("2026-12-05")), date("2026-12-07"));
    }

    #[test]
    fn test_build_prompt_uses_day_names() {
        let prompt = build_prompt(date("2026-12-04"), "fr");
        assert!(prompt.contains("`- vendredi:`"));
        assert!(prompt.contains("`- lundi:`"));
        assert!(!prompt.contains("Vendredi"));
        assert!(prompt.contains("in French"));
    }

    #[test]
    fn test_upsert_appends_when_missing() {
        let note = "# Lundi\n\n## Tâche\n\nfait\n";
        assert_eq!(
            upsert_recap_section(note, "- lundi:\n  - fait"),
            "# Lundi\n\n## Tâche\n\nfait\n\n## Bilan\n\n- lundi:\n  - fait\n"
        );
    }

    #[test]
    fn test_upsert_replaces_existing_section() {
        let note = "# Lundi\n\n## Bilan de la veille\n\n- hier\n\n## Bilan\n\nancien\n";
        assert_eq!(
            upsert_recap_section(note, "nouveau"),
            "# Lundi\n\n## Bilan de la veille\n\n- hier\n\n## Bilan\n\nnouveau\n"
        );
    }

    #[test]
    fn test_upsert_keeps_following_sections() {
        let note = "# Lundi\n\n## Bilan\n\nancien\n\n## Après\n\nreste\n";
        assert_eq!(
            upsert_recap_section(note, "nouveau"),
            "# Lundi\n\n## Bilan\n\nnouveau\n\n## Après\n\nreste\n"
        );
    }

    #[test]
    fn failure_message_shows_stdout_when_stderr_is_empty() {
        assert_eq!(
            failure_message("exit status: 1", "", "Not logged in · Please run /login\n"),
            "claude exit status: 1:\nNot logged in · Please run /login"
        );
    }

    #[test]
    fn failure_message_without_output() {
        assert_eq!(
            failure_message("exit status: 2", " ", ""),
            "claude exit status: 2 without any output"
        );
    }
}
