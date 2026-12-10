use std::fs;
use std::path::PathBuf;

use crate::game::Difficulty;
use crate::ui::i18n::Language;
use crate::ui::theme::ThemeMode;

/// Persisted user preferences and best win times (in seconds).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AppSettings {
    pub theme: ThemeMode,
    pub language: Language,
    pub best_easy: Option<u64>,
    pub best_medium: Option<u64>,
    pub best_hard: Option<u64>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Dark,
            language: Language::En,
            best_easy: None,
            best_medium: None,
            best_hard: None,
        }
    }
}

impl AppSettings {
    /// Resolves the per-user configuration file path across Windows, macOS, and Linux.
    pub fn config_path() -> Option<PathBuf> {
        #[cfg(target_os = "windows")]
        {
            if let Some(appdata) = std::env::var_os("APPDATA")
                && !appdata.is_empty()
            {
                return Some(PathBuf::from(appdata).join("minesweeper-rs").join("config.txt"));
            }
        }

        #[cfg(target_os = "macos")]
        {
            if let Some(home) = std::env::var_os("HOME")
                && !home.is_empty()
            {
                return Some(
                    PathBuf::from(home)
                        .join("Library")
                        .join("Application Support")
                        .join("minesweeper-rs")
                        .join("config.txt"),
                );
            }
        }

        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        {
            if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME")
                && !xdg.is_empty()
            {
                return Some(PathBuf::from(xdg).join("minesweeper-rs").join("config.txt"));
            }
        }

        std::env::var_os("HOME")
            .filter(|home| !home.is_empty())
            .map(|home| {
                PathBuf::from(home)
                    .join(".config")
                    .join("minesweeper-rs")
                    .join("config.txt")
            })
    }

    /// Loads persisted settings, falling back cleanly to defaults if missing or malformed.
    pub fn load() -> Self {
        let Some(path) = Self::config_path() else {
            return Self::default();
        };
        let Ok(content) = fs::read_to_string(path) else {
            return Self::default();
        };
        Self::from_text(&content)
    }

    /// Best-effort write of settings to disk.
    pub fn save(&self) {
        let Some(path) = Self::config_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(path, self.to_text());
    }

    /// Records a winning elapsed time (in seconds); returns `true` if a new preset record was set.
    pub fn record_win(&mut self, difficulty: Difficulty, secs: u64) -> bool {
        let slot = match difficulty {
            Difficulty::Easy => &mut self.best_easy,
            Difficulty::Medium => &mut self.best_medium,
            Difficulty::Hard => &mut self.best_hard,
            Difficulty::Custom { .. } => return false,
        };

        let is_record = match *slot {
            None => true,
            Some(prev) => secs < prev,
        };
        if is_record {
            *slot = Some(secs);
        }
        is_record
    }

    /// Serializes settings into a clean `key=value` format.
    pub fn to_text(&self) -> String {
        let theme = match self.theme {
            ThemeMode::Dark => "dark",
            ThemeMode::Oled => "oled",
            ThemeMode::Light => "light",
        };
        let fmt_opt = |v: Option<u64>| v.map_or_else(String::new, |n| n.to_string());
        format!(
            "theme={theme}\nlanguage={}\nbest_easy={}\nbest_medium={}\nbest_hard={}\n",
            self.language.code(),
            fmt_opt(self.best_easy),
            fmt_opt(self.best_medium),
            fmt_opt(self.best_hard),
        )
    }

    /// Parses `key=value` settings text.
    pub fn from_text(text: &str) -> Self {
        let mut settings = Self::default();
        for line in text.lines() {
            let Some((key, raw_val)) = line.split_once('=') else {
                continue;
            };
            let val = raw_val.trim();
            match key.trim() {
                "theme" => {
                    settings.theme = match val {
                        "oled" => ThemeMode::Oled,
                        "light" => ThemeMode::Light,
                        _ => ThemeMode::Dark,
                    };
                }
                "language" => {
                    if let Some(&lang) = Language::ALL.iter().find(|l| l.code() == val) {
                        settings.language = lang;
                    }
                }
                "best_easy" => settings.best_easy = val.parse().ok(),
                "best_medium" => settings.best_medium = val.parse().ok(),
                "best_hard" => settings.best_hard = val.parse().ok(),
                _ => {}
            }
        }
        settings
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_round_trip_preserves_values() {
        let original = AppSettings {
            theme: ThemeMode::Oled,
            language: Language::Vi,
            best_easy: Some(12),
            best_medium: Some(85),
            best_hard: None,
        };
        let parsed = AppSettings::from_text(&original.to_text());
        assert_eq!(parsed, original);
    }

    #[test]
    fn record_win_tracks_fastest_preset_times_only() {
        let mut s = AppSettings::default();
        assert!(s.record_win(Difficulty::Easy, 30));
        assert!(!s.record_win(Difficulty::Easy, 45));
        assert!(s.record_win(Difficulty::Easy, 19));
        assert_eq!(s.best_easy, Some(19));

        assert!(!s.record_win(Difficulty::custom(15, 15, 30), 10));
    }
}
