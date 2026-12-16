// SPDX-License-Identifier: MIT
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct Config {
    #[serde(default = "default_input_method")]
    pub input_method: String,

    #[serde(default = "default_toggle_key")]
    pub toggle_key: String,

    #[serde(default = "default_toggle_method_key")]
    pub toggle_method_key: String,

    #[serde(default = "default_toggle_modes")]
    pub toggle_modes: Vec<String>,

    #[serde(default = "default_start_enabled")]
    pub start_enabled: bool,

    #[serde(default)]
    pub auto_restore: AutoRestoreConfig,

    #[serde(default = "default_false")]
    pub autocorrect: bool,

    #[serde(default = "default_false")]
    pub auto_capitalize: bool,

    #[serde(default)]
    pub password_detection: PasswordDetectionConfig,

    #[serde(default)]
    pub app_state: AppStateConfig,

    #[serde(default = "default_macros")]
    pub macros: HashMap<String, String>,

    #[serde(default = "default_true")]
    pub grab: bool,

    #[serde(default = "default_false")]
    pub debug: bool,

    #[serde(default)]
    pub log_file: Option<String>,

    #[serde(default)]
    pub log_level: Option<String>,

    #[serde(default = "default_false")]
    pub deduplicate_keys: bool,

    #[serde(default = "default_false")]
    pub deduplicate_two_back: bool,

    #[serde(default = "default_dedup_window_ms")]
    pub deduplicate_window_ms: u64,

    #[serde(default = "default_keyboard_layout")]
    pub keyboard_layout: String,

    #[serde(default = "default_false")]
    pub candidate_bar: bool,
}

fn default_dedup_window_ms() -> u64 {
    35
}

fn default_keyboard_layout() -> String {
    "us".into()
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct PasswordDetectionConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,

    #[serde(default = "default_true")]
    pub check_atspi2: bool,

    #[serde(default = "default_true")]
    pub check_window_title: bool,

    #[serde(default = "default_title_keywords")]
    pub title_keywords: Vec<String>,

    #[serde(default = "default_password_apps")]
    pub password_apps: Vec<String>,
}

impl Default for PasswordDetectionConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            check_atspi2: true,
            check_window_title: true,
            title_keywords: default_title_keywords(),
            password_apps: default_password_apps(),
        }
    }
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct AutoRestoreConfig {
    #[serde(default = "default_false")]
    pub enabled: bool,

    #[serde(default = "default_restore_keys")]
    pub trigger_keys: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct AppStateConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,

    #[serde(default = "default_english_apps")]
    pub english_apps: Vec<String>,

    #[serde(default = "default_vietnamese_apps")]
    pub vietnamese_apps: Vec<String>,

    #[serde(default = "default_bypass_apps")]
    pub bypass_apps: Vec<String>,

    #[serde(default = "default_terminal_apps")]
    pub terminal_apps: Vec<String>,

    #[serde(default = "default_terminal_method")]
    pub terminal_input_method: String,
}

impl Default for AutoRestoreConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            trigger_keys: default_restore_keys(),
        }
    }
}

impl Default for AppStateConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            english_apps: default_english_apps(),
            vietnamese_apps: default_vietnamese_apps(),
            bypass_apps: default_bypass_apps(),
            terminal_apps: default_terminal_apps(),
            terminal_input_method: default_terminal_method(),
        }
    }
}

fn default_input_method() -> String {
    "telex".into()
}
fn default_toggle_key() -> String {
    "space".into()
}
fn default_toggle_method_key() -> String {
    "space".into()
}
fn default_toggle_modes() -> Vec<String> {
    vec!["vn".into(), "en".into()]
}
fn default_start_enabled() -> bool {
    true
}
fn default_true() -> bool {
    true
}
fn default_false() -> bool {
    false
}
fn default_restore_keys() -> Vec<String> {
    vec!["space".into(), "escape".into()]
}
fn default_title_keywords() -> Vec<String> {
    vec![
        "password".into(),
        "passphrase".into(),
        "secret".into(),
        "mật khẩu".into(),
        "sudo".into(),
    ]
}
fn default_password_apps() -> Vec<String> {
    vec![
        "pinentry".into(),
        "pinentry-gtk-2".into(),
        "pinentry-qt".into(),
        "lxqt-sudo".into(),
        "kdesudo".into(),
        "gksudo".into(),
        "polkit".into(),
        "polkit-gnome-authentication-agent-1".into(),
        "cosmic-osd".into(),
        "keepassxc".into(),
        "bitwarden".into(),
        "kwallet".into(),
        "gnome-keyring".into(),
        "ssh-askpass".into(),
    ]
}

fn default_english_apps() -> Vec<String> {
    vec![
        "code".into(),
        "jetbrains".into(),
        "intellij".into(),
        "pycharm".into(),
        "webstorm".into(),
        "vim".into(),
        "nvim".into(),
    ]
}

fn default_bypass_apps() -> Vec<String> {
    vec![
        "steam".into(),
        "dota".into(),
        "csgo".into(),
        "cs2".into(),
        "minecraft".into(),
        "factorio".into(),
        "rustdesk".into(),
        "remmina".into(),
        "anydesk".into(),
        "teamviewer".into(),
        "vncviewer".into(),
        "tigervnc".into(),
        "realvnc".into(),
        "freerdp".into(),
        "rdesktop".into(),
        "krdc".into(),
        "gnome.connections".into(),
        "nomachine".into(),
        "nxplayer".into(),
        "x2go".into(),
        "moonlight".into(),
        "parsec".into(),
        "virt-viewer".into(),
        "remote-viewer".into(),
        "virt-manager".into(),
        "virtualbox".into(),
        "vmware".into(),
        "gnome.boxes".into(),
    ]
}

fn default_terminal_apps() -> Vec<String> {
    vec![
        "terminal".into(),
        "kitty".into(),
        "alacritty".into(),
        "foot".into(),
        "wezterm".into(),
        "konsole".into(),
        "gnome-terminal".into(),
        "gnome-terminal-server".into(),
        "ptyxis".into(),
        "kgx".into(),
        "st".into(),
        "urxvt".into(),
        "xterm".into(),
        "termite".into(),
        "terminator".into(),
        "tilix".into(),
        "deepin-terminal".into(),
        "pantheon-terminal".into(),
        "blackbox".into(),
        "contour".into(),
        "cool-retro-term".into(),
        "cosmicterm".into(),
        "cosmic-term".into(),
        "ghostty".into(),
        "rio".into(),
        "warp".into(),
        "tabby".into(),
    ]
}

fn default_terminal_method() -> String {
    "telex".into()
}

fn default_vietnamese_apps() -> Vec<String> {
    vec![
        "telegram".into(),
        "discord".into(),
        "slack".into(),
        "firefox".into(),
        "chromium".into(),
        "thunderbird".into(),
        "gedit".into(),
        "gnome-text-editor".into(),
        "org.gnome.TextEditor".into(),
    ]
}

fn candidate_config_paths() -> [Option<PathBuf>; 3] {
    [
        dirs().map(|d| d.join("dboard").join("config.toml")),
        Some(PathBuf::from("/etc/dboard/config.toml")),
        std::env::current_exe().ok().and_then(|exe| {
            exe.parent()
                .and_then(|p| p.parent())
                .and_then(|p| p.parent())
                .map(|p| p.join("etc").join("dboard").join("config.toml"))
        }),
    ]
}

impl Config {
    fn normalize(mut self) -> Self {
        if self.toggle_key == "space" && self.toggle_method_key != "space" {
            self.toggle_key = self.toggle_method_key.clone();
        }
        self
    }

    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        for path in candidate_config_paths().into_iter().flatten() {
            if path.exists() {
                let content = fs::read_to_string(&path)?;
                let config: Config = toml::from_str::<Config>(&content)?.normalize();
                eprintln!("[dboard] Loaded config from: {}", path.display());
                return Ok(config);
            }
        }

        eprintln!("[dboard] Using default config");
        Ok(Self::default())
    }

    pub fn load_from(path: &std::path::Path) -> Result<Self, Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path)?;
        let config: Config = toml::from_str::<Config>(&content)?.normalize();
        Ok(config)
    }
}

fn default_macros() -> HashMap<String, String> {
    let mut macros = HashMap::new();
    macros.insert("ko".into(), "không".into());
    macros.insert("kc".into(), "không có".into());
    macros.insert("dc".into(), "được".into());
    macros.insert("ng".into(), "người".into());
    macros.insert("nk".into(), "như".into());
    macros.insert("lm".into(), "làm".into());
    macros.insert("rd".into(), "rất".into());
    macros.insert("bt".into(), "biết".into());
    macros
}

/// Formats `toggle_key` into a human-readable chord label (e.g. `"space"` ->
/// `"Ctrl+Space"`, `"alt+z"` -> `"Alt+Z"`, `"ctrl+shift"` -> `"Ctrl+Shift"`).
pub fn format_toggle_key(toggle_key: &str) -> String {
    let trimmed = toggle_key.trim();
    if trimmed.is_empty() {
        return "Ctrl+Space".into();
    }
    let parts: Vec<String> = trimmed
        .split('+')
        .filter(|p| !p.trim().is_empty())
        .map(|p| {
            let lower = p.trim().to_ascii_lowercase();
            let mut chars = lower.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect();
    if parts.len() == 1 {
        match parts[0].as_str() {
            "Z" => "Alt+Z".into(),
            "Ctrl" | "Shift" | "Alt" | "Super" | "Capslock" | "Scrolllock" | "Pause" => {
                parts[0].clone()
            }
            _ => format!("Ctrl+{}", parts[0]),
        }
    } else {
        parts.join("+")
    }
}

impl Default for Config {
    fn default() -> Self {
        let macros = default_macros();

        Self {
            input_method: default_input_method(),
            toggle_key: default_toggle_key(),
            toggle_method_key: default_toggle_method_key(),
            toggle_modes: default_toggle_modes(),
            start_enabled: default_start_enabled(),
            auto_restore: AutoRestoreConfig::default(),
            autocorrect: false,
            auto_capitalize: false,
            password_detection: PasswordDetectionConfig::default(),
            app_state: AppStateConfig::default(),
            macros,
            grab: true,
            debug: false,
            log_file: None,
            log_level: None,
            deduplicate_keys: false,
            deduplicate_two_back: false,
            deduplicate_window_ms: default_dedup_window_ms(),
            keyboard_layout: default_keyboard_layout(),
            candidate_bar: false,
        }
    }
}

fn dirs() -> Option<PathBuf> {
    std::env::var("XDG_CONFIG_HOME")
        .ok()
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var("HOME")
                .ok()
                .filter(|v| !v.is_empty())
                .map(|h| PathBuf::from(h).join(".config"))
        })
        .or_else(dirs::config_dir)
}

pub fn user_config_path() -> Option<PathBuf> {
    dirs().map(|d| d.join("dboard").join("config.toml"))
}

pub fn user_ipc_file_path(name: &str) -> PathBuf {
    if let Some(base) = dirs() {
        return base.join("dboard").join(name);
    }
    if let Ok(rt) = std::env::var("XDG_RUNTIME_DIR") {
        if !rt.is_empty() && std::path::Path::new(&rt).is_dir() {
            return PathBuf::from(rt).join("dboard").join(name);
        }
    }
    let uid = unsafe { libc::getuid() };
    PathBuf::from(format!("/tmp/dboard-{}-{}", name, uid))
}

pub fn find_config_path() -> PathBuf {
    for path in candidate_config_paths().into_iter().flatten() {
        if path.exists() {
            return path;
        }
    }

    user_config_path().unwrap_or_else(|| PathBuf::from("/etc/dboard/config.toml"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_full_config() {
        let toml = r#"
input_method = "vni"
toggle_key = "shift"
start_enabled = false

[auto_restore]
enabled = false

[app_state]
enabled = true
english_apps = ["code", "vim"]
vietnamese_apps = ["telegram", "discord"]

[macros]
ko = "không"
dc = "được"
bt = "biết"
"#;
        let config: Config = toml::from_str(toml).unwrap();
        assert_eq!(config.input_method, "vni");
        assert_eq!(config.toggle_key, "shift");
        assert!(!config.start_enabled);
        assert!(!config.auto_restore.enabled);
        assert!(config.app_state.enabled);
        assert_eq!(config.app_state.english_apps, vec!["code", "vim"]);
        assert_eq!(
            config.app_state.vietnamese_apps,
            vec!["telegram", "discord"]
        );
        assert_eq!(config.macros.get("ko").unwrap(), "không");
        assert_eq!(config.macros.get("dc").unwrap(), "được");
        assert_eq!(config.macros.get("bt").unwrap(), "biết");
    }

    #[test]
    fn parse_empty_config_uses_defaults() {
        let toml = "";
        let config: Config = toml::from_str(toml).unwrap();
        assert_eq!(config.input_method, "telex");
        assert_eq!(config.toggle_key, "space");
        assert!(config.start_enabled);
        assert!(!config.auto_restore.enabled);
        assert!(config.grab);
        assert!(config.app_state.enabled);
        assert!(!config.app_state.english_apps.is_empty());
        assert!(!config.app_state.vietnamese_apps.is_empty());
        assert!(!config
            .password_detection
            .title_keywords
            .contains(&"mk".to_string()));
    }

    #[test]
    fn parse_partial_config() {
        let toml = r#"
input_method = "vni"
"#;
        let config: Config = toml::from_str(toml).unwrap();
        assert_eq!(config.input_method, "vni");
        assert_eq!(config.toggle_key, "space");
        assert!(config.start_enabled);
    }

    #[test]
    fn parse_macros_only() {
        let toml = r#"
[macros]
hello = "world"
foo = "bar"
"#;
        let config: Config = toml::from_str(toml).unwrap();
        assert_eq!(config.macros.len(), 2);
        assert_eq!(config.macros.get("hello").unwrap(), "world");
        assert_eq!(config.macros.get("foo").unwrap(), "bar");
    }

    #[test]
    fn parse_empty_macros() {
        let toml = r#"
[macros]
"#;
        let config: Config = toml::from_str(toml).unwrap();
        assert!(config.macros.is_empty());
    }

    #[test]
    fn parse_app_lists() {
        let toml = r#"
[app_state]
english_apps = ["vim", "neovim"]
vietnamese_apps = ["zalo", "messenger"]
bypass_apps = ["steam"]
terminal_apps = ["kitty"]
terminal_input_method = "telex"
"#;
        let config: Config = toml::from_str(toml).unwrap();
        assert_eq!(config.app_state.english_apps, vec!["vim", "neovim"]);
        assert_eq!(config.app_state.vietnamese_apps, vec!["zalo", "messenger"]);
        assert_eq!(config.app_state.bypass_apps, vec!["steam"]);
        assert_eq!(config.app_state.terminal_apps, vec!["kitty"]);
        assert_eq!(config.app_state.terminal_input_method, "telex");
    }

    #[test]
    fn default_config_has_macros() {
        let config = Config::default();
        assert!(config.macros.contains_key("ko"));
        assert!(config.macros.contains_key("dc"));
        assert!(config.macros.contains_key("bt"));
        assert!(config.macros.contains_key("lm"));
    }

    #[test]
    fn default_config_english_apps() {
        let config = Config::default();
        assert!(config.app_state.english_apps.contains(&"code".to_string()));
        assert!(config.app_state.english_apps.contains(&"vim".to_string()));
    }

    #[test]
    fn default_config_bypass_apps() {
        let config = Config::default();
        assert!(config.app_state.bypass_apps.contains(&"steam".to_string()));
        assert!(!config.app_state.bypass_apps.contains(&"kitty".to_string()));
    }

    #[test]
    fn default_config_terminal_apps() {
        let config = Config::default();
        assert!(config
            .app_state
            .terminal_apps
            .contains(&"kitty".to_string()));
        assert!(config
            .app_state
            .terminal_apps
            .contains(&"gnome-terminal".to_string()));
        assert_eq!(config.app_state.terminal_input_method, "telex");
    }

    #[test]
    fn parse_terminal_config() {
        let toml = r#"
[app_state]
terminal_apps = ["foot", "alacritty"]
terminal_input_method = "telex"
"#;
        let config: Config = toml::from_str(toml).unwrap();
        assert_eq!(config.app_state.terminal_apps, vec!["foot", "alacritty"]);
        assert_eq!(config.app_state.terminal_input_method, "telex");
    }

    #[test]
    fn default_config_vietnamese_apps() {
        let config = Config::default();
        assert!(config
            .app_state
            .vietnamese_apps
            .contains(&"telegram".to_string()));
        assert!(config
            .app_state
            .vietnamese_apps
            .contains(&"firefox".to_string()));
    }

    #[test]
    fn parse_auto_restore_config() {
        let toml = r#"
[auto_restore]
enabled = false
"#;
        let config: Config = toml::from_str(toml).unwrap();
        assert!(!config.auto_restore.enabled);
    }

    #[test]
    fn parse_invalid_toml_fails() {
        let toml = "this is not valid toml {{{";
        let result = toml::from_str::<Config>(toml);
        assert!(result.is_err());
    }

    #[test]
    fn parse_unknown_fields_ignored() {
        let toml = r#"
input_method = "telex"
unknown_field = "value"
"#;
        let config: Config = toml::from_str(toml).unwrap();
        assert_eq!(config.input_method, "telex");
    }

    #[test]
    fn parse_password_detection() {
        let toml = r#"
[password_detection]
enabled = true
check_atspi2 = true
check_window_title = true
title_keywords = ["password", "passphrase"]
password_apps = ["pinentry", "kwallet"]
"#;
        let config: Config = toml::from_str(toml).unwrap();
        assert!(config.password_detection.enabled);
        assert!(config.password_detection.check_atspi2);
        assert_eq!(
            config.password_detection.title_keywords,
            vec!["password", "passphrase"]
        );
        assert_eq!(
            config.password_detection.password_apps,
            vec!["pinentry", "kwallet"]
        );
    }

    #[test]
    fn parse_toggle_method_key() {
        let toml = r#"
toggle_method_key = "shift"
"#;
        let config: Config = toml::from_str(toml).unwrap();
        assert_eq!(config.toggle_method_key, "shift");
    }

    #[test]
    fn omitted_macros_preserves_defaults_without_ko_dc() {
        let config: Config = toml::from_str("input_method = \"telex\"\n").unwrap();
        assert_eq!(config.macros.get("ko").map(String::as_str), Some("không"));
        assert_eq!(config.macros.get("dc").map(String::as_str), Some("được"));
        assert!(
            !config.macros.contains_key("ko dc"),
            "unreachable multi-word macro 'ko dc' must not be present"
        );
    }

    #[test]
    fn format_toggle_key_handles_single_and_chord_forms() {
        assert_eq!(format_toggle_key("space"), "Ctrl+Space");
        assert_eq!(format_toggle_key("z"), "Alt+Z");
        assert_eq!(format_toggle_key("ctrl"), "Ctrl");
        assert_eq!(format_toggle_key("alt+z"), "Alt+Z");
        assert_eq!(format_toggle_key("ctrl+shift"), "Ctrl+Shift");
    }

    #[test]
    fn broken_toml_returns_parse_error() {
        let path =
            std::env::temp_dir().join(format!("dboard-broken-config-{}.toml", std::process::id()));
        let _ = fs::write(&path, "input_method = [broken\n");
        let res = Config::load_from(&path);
        let _ = fs::remove_file(&path);
        assert!(
            res.is_err(),
            "broken TOML must return Err, not silent default"
        );
    }
}
