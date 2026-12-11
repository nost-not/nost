use std::fs;

use crate::configurations::find::find_config_path;
use crate::configurations::models::Config;

// Load and parse the config file into a Config struct
pub fn get_config() -> Result<Config, Box<dyn std::error::Error>> {
    let config_path = find_config_path()?;
    let content = fs::read_to_string(&config_path)
        .map_err(|e| format!("cannot read {}: {}", config_path.display(), e))?;
    let config: Config = toml::from_str(&content)
        .map_err(|e| format!("invalid {}: {}", config_path.display(), e))?;

    Ok(config)
}

/**
 * Get a specific value from the configuration file based on the provided key.
 * i.e. get_value_from_config("not_path") will return the value of the "not_path" key in the configuration file.
 */
/**
 * Get the path of the NOT notes folder from `not_path` in config.toml.
 * This is the only source for this path.
 */
pub fn get_not_path() -> Result<String, String> {
    let hint = "Create ~/.config/nost/config.toml from `config.toml.dist` \
                (or pass another file with --config <FILE>) with a non-empty `not_path` entry.";
    match get_value_from_config("not_path") {
        Ok(path) if !path.trim().is_empty() => Ok(path),
        Ok(_) => Err(format!("🛑 `not_path` is empty in configuration.\n{hint}")),
        Err(e) => Err(format!(
            "🛑 Could not read `not_path` from configuration: {e}.\n{hint}"
        )),
    }
}

pub fn get_value_from_config(key: &str) -> Result<String, Box<dyn std::error::Error>> {
    if key.is_empty() {
        return Err("Config key cannot be empty".into());
    }

    let configurations_keys = Config::keys();
    if !configurations_keys.contains(&key) {
        return Err(format!("Key '{}' not found in configuration", key).into());
    }

    let configuration = get_config()?;

    match configuration.get_value(key) {
        Some(value) => Ok(value),
        None => Err(format!("Key '{}' not found in configuration", key).into()),
    }
}
