use crate::{dates::validate::is_valid_string_date, days::record::record_day_fraction};

const USAGE: &str = "Usage: nost work-day <YYYY-MM-DD> --half | --full";

/// Read the fraction asked by the flag: --half (0.5) or --full (1.0).
fn parse_fraction(flag: &str) -> Option<f32> {
    match flag {
        "--half" => Some(0.5),
        "--full" => Some(1.0),
        _ => None,
    }
}

/// Count a day as a half day (or back as a full day) in the stats.
pub fn work_day(not_path: &str, args: &[String]) {
    let (Some(day), Some(flag)) = (args.get(2), args.get(3)) else {
        eprintln!("🛑 Missing argument. {}", USAGE);
        std::process::exit(1);
    };
    if !is_valid_string_date(day) {
        eprintln!("🛑 Invalid date format: {}. Expected YYYY-MM-DD.", day);
        std::process::exit(1);
    }
    let Some(fraction) = parse_fraction(flag) else {
        eprintln!("🛑 Unknown option: {}. {}", flag, USAGE);
        std::process::exit(1);
    };

    if let Err(e) = record_day_fraction(not_path, day, fraction) {
        eprintln!("{e}");
        std::process::exit(1);
    }

    println!("✅ {} counts as {} work day.", day, fraction);
}

#[cfg(test)]
mod tests {
    use super::parse_fraction;

    #[test]
    fn parse_fraction_reads_half_and_full() {
        assert_eq!(parse_fraction("--half"), Some(0.5));
        assert_eq!(parse_fraction("--full"), Some(1.0));
        assert_eq!(parse_fraction("--quarter"), None);
    }
}
