//! What the Setup screen asks for: the limits and settings in
//! force, and saving them. The files stay plain JSON a person can
//! read and edit; the watch reads them again when they change.

use std::path::{Path, PathBuf};

use chrono::Local;
use eight_bells_engine::{DayRange, Input, LimitSet, Presence, day_at, judge};
use serde_json::Value;
use tauri::{AppHandle, State};
use tauri_plugin_autostart::ManagerExt;

use crate::{
    data_file,
    settings::Settings,
    sound::{Bellman, Stroke},
};

fn read(path: &Path) -> Result<Option<Value>, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(text.trim_start_matches('\u{feff}'))
            .map(Some)
            .map_err(|e| format!("{}: {e}", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// Written beside and moved into place, so a reader never meets
/// half a file.
fn write(path: &Path, value: &Value) -> Result<(), String> {
    let text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    }
    let beside = path.with_extension("json.new");
    std::fs::write(&beside, text + "\n").map_err(|e| e.to_string())?;
    std::fs::rename(&beside, path).map_err(|e| e.to_string())
}

/// The limit set in force now: the last one saved.
#[tauri::command]
pub fn limits_now(app: AppHandle) -> Result<Option<Value>, String> {
    let Some(Value::Array(sets)) = read(&data_file(&app, "limits.json"))? else {
        return Ok(None);
    };
    // the latest day; of two saved on one day, the later in the list
    let mut latest: Option<Value> = None;
    for set in sets {
        let newer = latest
            .as_ref()
            .is_none_or(|l| set["made_on"].as_str() >= l["made_on"].as_str());
        if newer {
            latest = Some(set);
        }
    }
    Ok(latest)
}

/// Saves the limits as today's set. Sets of earlier days are kept —
/// they go on judging their days; one saved earlier today is
/// replaced. Returns the day the set is made on.
#[tauri::command]
pub fn save_limits(app: AppHandle, set: Value) -> Result<String, String> {
    save_limits_at(&data_file(&app, "limits.json"), set, Local::now())
}

fn save_limits_at(
    path: &Path,
    mut set: Value,
    now: chrono::DateTime<Local>,
) -> Result<String, String> {
    let now = now.fixed_offset();
    let mut all = match read(path)? {
        Some(Value::Array(sets)) => sets,
        Some(_) => return Err(format!("{}: not a list of limit sets", path.display())),
        None => Vec::new(),
    };
    let fields = set.as_object_mut().ok_or("not a limit set")?;
    // the player's day under the new limits: saved at one at night,
    // they are made on the day that night belongs to
    fields.insert("made_on".into(), now.date_naive().to_string().into());
    let dated: LimitSet = serde_json::from_value(set.clone()).map_err(|e| e.to_string())?;
    let day = day_at(&[dated], now);
    set["made_on"] = day.to_string().into();

    all.retain(|other| other["made_on"].as_str() != set["made_on"].as_str());
    all.push(set);
    let all = Value::Array(all);
    let limits: Vec<LimitSet> = serde_json::from_value(all.clone()).map_err(|e| e.to_string())?;
    // the engine has the last word on what makes sense
    judge(&Input {
        now,
        spans: Vec::new(),
        limits,
        range: DayRange { from: day, to: day },
        presence: Presence::default(),
        since: None,
        silenced_until: None,
    })?;
    write(path, &all)?;
    Ok(day.to_string())
}

#[tauri::command]
pub fn settings_now(app: AppHandle) -> Result<Value, String> {
    Ok(read(&data_file(&app, "settings.json"))?.unwrap_or_else(|| serde_json::json!({})))
}

#[tauri::command]
pub fn save_settings(app: AppHandle, settings: Value) -> Result<(), String> {
    serde_json::from_value::<Settings>(settings.clone()).map_err(|e| e.to_string())?;
    // the window knows the volume and the sounds; the wish to start
    // with Windows is not its to drop
    let mut settings = settings;
    if settings.get(WISH).is_none()
        && let (Some(wish), Some(all)) = (wish(&app), settings.as_object_mut())
    {
        all.insert(WISH.into(), wish.into());
    }
    write(&data_file(&app, "settings.json"), &settings)
}

const WISH: &str = "start_with_windows";

/// The wish as `settings.json` has it; None where it was never said.
fn wish(app: &AppHandle) -> Option<bool> {
    read(&data_file(app, "settings.json"))
        .ok()??
        .get(WISH)?
        .as_bool()
}

fn keep_wish(app: &AppHandle, on: bool) -> Result<(), String> {
    let path = data_file(app, "settings.json");
    let mut settings = read(&path)?.unwrap_or_else(|| serde_json::json!({}));
    match settings.as_object_mut() {
        Some(all) => all.insert(WISH.into(), on.into()),
        None => return Err("settings.json is not what it should be".into()),
    };
    write(&path, &settings)
}

/// At each start: an update of the app takes the start with Windows
/// away with the old version. Where the player wished for it, it is
/// put back; where it is on and the wish was never written down (it
/// was switched on before the wish was kept), the wish is written.
pub fn restore_start_with_windows(app: &AppHandle) {
    let launch = app.autolaunch();
    let Ok(on) = launch.is_enabled() else { return };
    match (wish(app), on) {
        (Some(true), false) => match launch.enable() {
            Ok(()) => crate::log::note("start with Windows: put back after an update"),
            Err(why) => {
                crate::log::fault(&format!("start with Windows could not be put back: {why}"))
            }
        },
        (None, true) => {
            if let Err(why) = keep_wish(app, true) {
                crate::log::fault(&format!(
                    "the wish to start with Windows could not be kept: {why}"
                ));
            }
        }
        _ => {}
    }
}

/// Whether Windows starts the app at sign-in. Windows keeps the start
/// itself, among the programs it starts for this user; the wish for
/// it is in `settings.json` as well, to outlive an update.
#[tauri::command]
pub fn starts_with_windows(app: AppHandle) -> Result<bool, String> {
    app.autolaunch().is_enabled().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn start_with_windows(app: AppHandle, on: bool) -> Result<(), String> {
    let launch = app.autolaunch();
    if on {
        launch.enable()
    } else {
        launch.disable()
    }
    .map_err(|e| e.to_string())?;
    keep_wish(&app, on)
}

/// Rings one bell as the Setup screen has it now, saved or not, and
/// answers when it has rung out — so the screen can say it is
/// ringing.
#[tauri::command]
pub async fn try_bell(
    bellman: State<'_, Bellman>,
    name: String,
    volume: f32,
    own: Option<PathBuf>,
) -> Result<(), String> {
    let kind =
        crate::sound::kind_named(&name).ok_or_else(|| format!("no bell is called {name}"))?;
    let (done, rang) = std::sync::mpsc::channel();
    bellman.ring(Stroke {
        kind,
        own,
        volume,
        done: Some(done),
    });
    tauri::async_runtime::spawn_blocking(move || {
        let _ = rang.recv();
    })
    .await
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use serde_json::json;

    fn set(cap: u32) -> Value {
        json!({
            "week": ["work day", "work day", "work day", "work day", "work day", "free day", "free day"],
            "kinds": { "work day": { "daily_cap_minutes": cap } },
        })
    }

    #[test]
    fn saving_keeps_earlier_days_and_replaces_today() {
        let folder = std::env::temp_dir().join(format!("eight-bells-setup-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        let path = folder.join("limits.json");
        let at = |d, h| Local.with_ymd_and_hms(2026, 12, d, h, 0, 0).unwrap();

        assert_eq!(
            save_limits_at(&path, set(60), at(14, 20)).unwrap(),
            "2026-12-14"
        );
        assert_eq!(
            save_limits_at(&path, set(90), at(15, 20)).unwrap(),
            "2026-12-15"
        );
        // one at night is still the 15th: the day turns at six
        assert_eq!(
            save_limits_at(&path, set(120), at(16, 1)).unwrap(),
            "2026-12-15"
        );

        let saved = read(&path).unwrap().unwrap();
        let caps: Vec<_> = saved
            .as_array()
            .unwrap()
            .iter()
            .map(|s| {
                (
                    s["made_on"].as_str().unwrap().to_string(),
                    s["kinds"]["work day"]["daily_cap_minutes"]
                        .as_u64()
                        .unwrap(),
                )
            })
            .collect();
        assert_eq!(
            caps,
            [
                ("2026-12-14".to_string(), 60),
                ("2026-12-15".to_string(), 120)
            ]
        );

        // what the engine refuses is not written
        let mut bad = set(30);
        bad["commitments"] = json!([{ "id": "bedtime", "name": "x", "days": { "kind": "work day" }, "from": "18:00", "to": "19:00" }]);
        assert!(save_limits_at(&path, bad, at(16, 12)).is_err());
        assert_eq!(read(&path).unwrap().unwrap().as_array().unwrap().len(), 2);
        let _ = std::fs::remove_dir_all(&folder);
    }
}
