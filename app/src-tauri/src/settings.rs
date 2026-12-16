//! The player's own choices that are not limits: how loud the bells
//! are and which sound files ring in place of the defaults.

use std::{collections::BTreeMap, path::PathBuf, time::SystemTime};

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    /// 0.0 to 1.0
    pub volume: f32,
    /// A sound file per bell: `cap_ahead`, `cap_reached`,
    /// `commitment`, `bedtime_ahead`, `bedtime` — and for one
    /// commitment alone, `commitment:<its id>`.
    pub sounds: BTreeMap<String, PathBuf>,
    /// The player's wish to have the app started with Windows. It is
    /// Windows that keeps the start itself, and an update of the app
    /// clears that away: the wish is kept here so it can be put back.
    pub start_with_windows: Option<bool>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            volume: 0.4,
            sounds: BTreeMap::new(),
            start_with_windows: None,
        }
    }
}

impl Settings {
    /// The player's own sound for a bell, if they chose one: the
    /// commitment's own before the one for all commitments.
    pub fn sound_for(&self, bell: &str, id: Option<&str>) -> Option<PathBuf> {
        id.filter(|_| bell == "commitment")
            .and_then(|id| self.sounds.get(&format!("commitment:{id}")))
            .or_else(|| self.sounds.get(bell))
            .cloned()
    }
}

/// `settings.json`, read again whenever it changes.
pub struct SettingsFile {
    path: PathBuf,
    read: Option<SystemTime>,
    pub settings: Settings,
    /// Why the file could not be used, if it could not.
    pub error: Option<String>,
}

impl SettingsFile {
    pub fn new(path: PathBuf) -> SettingsFile {
        SettingsFile {
            path,
            read: None,
            settings: Settings::default(),
            error: None,
        }
    }

    /// A file that cannot be used leaves the settings as they were;
    /// no file at all means the defaults.
    pub fn refresh(&mut self) {
        let changed = std::fs::metadata(&self.path)
            .and_then(|m| m.modified())
            .ok();
        if changed == self.read {
            return;
        }
        self.read = changed;
        if changed.is_none() {
            self.settings = Settings::default();
            self.error = None;
            return;
        }
        let read = std::fs::read_to_string(&self.path)
            .map_err(|e| e.to_string())
            .and_then(|text| parse(&text));
        match read {
            Ok(settings) => {
                self.settings = settings;
                self.error = None;
            }
            Err(why) => self.error = Some(why),
        }
    }
}

fn parse(text: &str) -> Result<Settings, String> {
    // Notepad may put a byte-order mark in front
    serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_set_means_the_defaults() {
        assert_eq!(parse("{}").unwrap(), Settings::default());
    }

    #[test]
    fn a_sound_of_ones_own() {
        let s =
            parse(r#"{"volume": 0.5, "sounds": {"commitment": "C:\\Sounds\\bell.mp3"}}"#).unwrap();
        assert_eq!(s.volume, 0.5);
        assert_eq!(s.sounds["commitment"], PathBuf::from(r"C:\Sounds\bell.mp3"));
    }

    #[test]
    fn a_commitment_may_have_a_bell_of_its_own() {
        let s = parse(r#"{"sounds": {"commitment": "all.mp3", "commitment:run": "run.mp3", "bedtime": "bed.mp3"}}"#).unwrap();
        assert_eq!(
            s.sound_for("commitment", Some("run")),
            Some("run.mp3".into())
        );
        assert_eq!(
            s.sound_for("commitment", Some("evening")),
            Some("all.mp3".into())
        );
        assert_eq!(
            s.sound_for("bedtime", Some("bedtime")),
            Some("bed.mp3".into())
        );
        assert_eq!(s.sound_for("cap_ahead", None), None);
    }

    #[test]
    fn a_misspelt_key_is_said_not_swallowed() {
        assert!(parse(r#"{"sound": {}}"#).is_err());
    }
}
