mod commands;
mod configurations;
mod dates;
mod days;
mod events;
mod files;
mod projects;
mod statistics;
use crate::commands::commit::commit;
use crate::commands::new::new;
use crate::commands::stats::stats;
use crate::commands::work::work;
use crate::commands::work_day::work_day;
use crate::commands::work_day_recap::work_day_recap;
use crate::commands::work_month_recap::work_month_recap;
use crate::configurations::find::set_config_path;
use crate::configurations::get::get_not_path;
use std::env;

fn main() {
    env_logger::init();

    let args = take_config_option(env::args().collect()).unwrap_or_else(|e| {
        eprintln!("🛑 {e}");
        std::process::exit(1);
    });

    if args.len() <= 1 {
        eprintln!("You need to pass at least one argument.");
        print_help();
        std::process::exit(1);
    } else if args[1] == "--version" || args[1] == "-V" {
        println!("nost {}", env!("CARGO_PKG_VERSION"));
    } else if args[1] == "--help" || args[1] == "-h" || args[1] == "help" {
        print_help();
    } else if args[1] == "new" || args[1] == "n" {
        if args.len() > 2 {
            let date_arg = args[2].clone();
            new(&not_path(), Some(date_arg));
        } else {
            new(&not_path(), None);
        }
    } else if args[1] == "work" || args[1] == "w" {
        if args.len() > 2 {
            let date_arg = args[2].clone();
            work(&not_path(), Some(date_arg));
        } else {
            work(&not_path(), None);
        }
    } else if args[1] == "work-day" || args[1] == "wd" {
        work_day(&not_path(), &args);
    } else if args[1] == "work-day-recap" || args[1] == "d" {
        work_day_recap(&not_path(), args.get(2).cloned());
    } else if args[1] == "work-month-recap" || args[1] == "m" {
        work_month_recap(&not_path(), args.get(2).cloned());
    } else if args[1] == "commit" || args[1] == "c" {
        commit(&not_path(), args.get(2).cloned());
    } else if args[1] == "stats" || args[1] == "s" {
        stats(&not_path(), args);
    } else {
        eprintln!("Unknown command: \"{}\"", args[1]);
        print_help();
        std::process::exit(1);
    }
}

/// Remove `--config <FILE>` (or `--config=<FILE>`) from the arguments and use that file.
fn take_config_option(args: Vec<String>) -> Result<Vec<String>, String> {
    let mut remaining = Vec::with_capacity(args.len());
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        if arg == "--config" {
            let path = iter.next().ok_or("--config needs a file path")?;
            set_config_path(path.into());
        } else if let Some(path) = arg.strip_prefix("--config=") {
            set_config_path(path.into());
        } else {
            remaining.push(arg);
        }
    }
    Ok(remaining)
}

/// Read `not_path` from the configuration, or exit with an actionable error.
fn not_path() -> String {
    get_not_path().unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1);
    })
}

fn print_help() {
    println!(
        "nost {} - a markdown-based NOT note generator

Usage: nost [--config <FILE>] <COMMAND> [ARGS]

Commands:
  new, n [YYYY-MM-DD]             Create (or open) a note for today or the given date
  work, w [YYYY-MM-DD]            Record a work session
  work-day, wd <YYYY-MM-DD> --half|--full
                                  Count a day as a half day (or back as a full day)
  work-day-recap, d [YYYY-MM-DD]  Write the day's recap in the work note with Claude
  work-month-recap, m [YYYY-MM]   Write the month's work summary with Claude
  commit, c [YYYY-MM-DD]          Commit the day's notes and work dates, warn about other changes
  stats, s [YYYY-MM]              Show statistics

Options:
  --config <FILE>                 Use this config file instead of the default one
  -h, --help                      Print this help
  -V, --version                   Print version

Configuration:
  Reads ~/.config/nost/config.toml ($XDG_CONFIG_HOME/nost/config.toml if set),
  or the file given with --config. See config.toml.dist.",
        env!("CARGO_PKG_VERSION")
    );
}
