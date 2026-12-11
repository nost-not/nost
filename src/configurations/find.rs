use std::env;
use std::path::{Path, PathBuf};
use std::sync::{Once, OnceLock};

use crate::files::find::get_project_root;

static CONFIG_PATH: OnceLock<PathBuf> = OnceLock::new();
static LEGACY_WARNING: Once = Once::new();

/// Use this file as configuration (set by `--config <FILE>`).
pub fn set_config_path(path: PathBuf) {
    let _ = CONFIG_PATH.set(path);
}

/// Path of the configuration file, in this order:
/// 1. the file given with `--config <FILE>`;
/// 2. `$XDG_CONFIG_HOME/nost/config.toml`, or `~/.config/nost/config.toml`;
/// 3. the legacy `config.toml` at the root of the nost checkout, with a deprecation warning.
///
/// When no file exists, the default path (2) is returned so that errors name it.
pub fn find_config_path() -> Result<PathBuf, Box<dyn std::error::Error>> {
    if let Some(path) = CONFIG_PATH.get() {
        return Ok(path.clone());
    }

    let default = default_config_path(
        env::var_os("XDG_CONFIG_HOME").map(PathBuf::from),
        env::var_os("HOME").map(PathBuf::from),
    )
    .ok_or("cannot find the configuration folder: neither XDG_CONFIG_HOME nor HOME is set")?;
    let legacy = get_project_root().ok().map(|root| root.join("config.toml"));

    let (path, is_legacy) = choose_config_path(default.clone(), legacy.as_deref());
    if is_legacy {
        LEGACY_WARNING.call_once(|| {
            eprintln!(
                "⚠️  Reading the deprecated {}. Move it to {} (or pass --config <FILE>).",
                path.display(),
                default.display()
            );
        });
    }
    Ok(path)
}

/// `$XDG_CONFIG_HOME/nost/config.toml` when XDG_CONFIG_HOME is an absolute path,
/// otherwise `$HOME/.config/nost/config.toml`.
fn default_config_path(xdg_config_home: Option<PathBuf>, home: Option<PathBuf>) -> Option<PathBuf> {
    let base = match xdg_config_home {
        Some(xdg) if xdg.is_absolute() => xdg,
        _ => home.filter(|h| !h.as_os_str().is_empty())?.join(".config"),
    };
    Some(base.join("nost").join("config.toml"))
}

/// Prefer the default file; fall back to the legacy one only if the default does not exist.
/// Returns the chosen path and whether it is the legacy one.
fn choose_config_path(default: PathBuf, legacy: Option<&Path>) -> (PathBuf, bool) {
    if default.is_file() {
        return (default, false);
    }
    match legacy {
        Some(legacy) if legacy.is_file() => (legacy.to_path_buf(), true),
        _ => (default, false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn default_path_uses_absolute_xdg_config_home() {
        let path = default_config_path(Some("/xdg".into()), Some("/home/me".into()));
        assert_eq!(path, Some(PathBuf::from("/xdg/nost/config.toml")));
    }

    #[test]
    fn default_path_ignores_relative_or_missing_xdg_config_home() {
        let expected = Some(PathBuf::from("/home/me/.config/nost/config.toml"));
        assert_eq!(
            default_config_path(Some("xdg".into()), Some("/home/me".into())),
            expected
        );
        assert_eq!(default_config_path(None, Some("/home/me".into())), expected);
    }

    #[test]
    fn default_path_needs_home_without_xdg() {
        assert_eq!(default_config_path(None, None), None);
        assert_eq!(default_config_path(None, Some("".into())), None);
    }

    #[test]
    fn prefers_default_file_over_legacy() {
        let dir = tempfile::tempdir().unwrap();
        let default = dir.path().join("default.toml");
        let legacy = dir.path().join("legacy.toml");
        fs::write(&default, "").unwrap();
        fs::write(&legacy, "").unwrap();
        assert_eq!(
            choose_config_path(default.clone(), Some(&legacy)),
            (default, false)
        );
    }

    #[test]
    fn falls_back_to_legacy_file() {
        let dir = tempfile::tempdir().unwrap();
        let default = dir.path().join("default.toml");
        let legacy = dir.path().join("legacy.toml");
        fs::write(&legacy, "").unwrap();
        assert_eq!(choose_config_path(default, Some(&legacy)), (legacy, true));
    }

    #[test]
    fn returns_default_when_nothing_exists() {
        let dir = tempfile::tempdir().unwrap();
        let default = dir.path().join("default.toml");
        let legacy = dir.path().join("legacy.toml");
        assert_eq!(
            choose_config_path(default.clone(), Some(&legacy)),
            (default.clone(), false)
        );
        assert_eq!(choose_config_path(default.clone(), None), (default, false));
    }
}
