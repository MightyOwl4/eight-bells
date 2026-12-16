//! The standalone app: a tray icon, a window, and the watch that
//! reads the game's logs and rings the bells.

mod kept;
mod log;
mod presence;
mod settings;
mod setup;
mod sound;
mod stats;
mod watch;
mod words;

use std::{
    sync::{Arc, Mutex, MutexGuard},
    thread,
    time::Duration,
};

use chrono::{DateTime, Local, TimeDelta};
use eight_bells_engine::{BellKind, Output};
use serde::Serialize;
use tauri::{
    AppHandle, Emitter, Manager, RunEvent, State, WebviewUrl, WebviewWindowBuilder,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};
use tauri_plugin_notification::NotificationExt;

use crate::{
    presence::Running,
    settings::SettingsFile,
    sound::{Bellman, Stroke, sound_name},
    watch::Watch,
};

/// How often the watch looks.
const LOOK_EVERY: Duration = Duration::from_secs(2);
/// How often the whole history is judged anew while nothing else changes.
const HISTORY_EVERY: TimeDelta = TimeDelta::seconds(30);

/// What the watch and the window share.
#[derive(Default)]
struct Shared {
    report: Option<Report>,
    /// Every day there is a log for, judged.
    history: Option<Output>,
    /// Every run known: what statistics are summed from.
    known: Option<stats::Known>,
    silenced_until: Option<DateTime<Local>>,
    /// Asked for from the tray: ring one bell, to hear and see it.
    try_a_bell: bool,
    /// What the splash says, while it shows.
    splash: Option<words::Words>,
}

#[derive(Clone, Default)]
struct Board(Arc<Mutex<Shared>>);

impl Board {
    fn open(&self) -> MutexGuard<'_, Shared> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// What the window shows: the engine's answer and where it came from.
#[derive(Clone, Serialize)]
struct Report {
    /// What is left and the bells; of days, only the last two.
    output: Output,
    /// The player's day now.
    today: chrono::NaiveDate,
    /// `nothing | launcher | game | universe`
    running: &'static str,
    /// The channel folders whose logs are read.
    installs: Vec<String>,
    limits_file: String,
    limits_error: Option<String>,
    settings_file: String,
    settings_error: Option<String>,
    silenced_until: Option<DateTime<Local>>,
}

#[tauri::command]
fn report(board: State<Board>) -> Option<Report> {
    board.open().report.clone()
}

#[tauri::command]
fn history(board: State<Board>) -> Option<Output> {
    board.open().history.clone()
}

/// The sums over a span of days, both ends counted in; an end left
/// out is as far as there is anything.
#[tauri::command]
fn statistics(
    board: State<Board>,
    from: Option<chrono::NaiveDate>,
    to: Option<chrono::NaiveDate>,
) -> Option<stats::Answer> {
    let known = board.open().known.clone()?;
    Some(known.answer(from, to, chrono::Utc::now()))
}

/// What runs: the app's version and the browser the window is drawn by.
fn made_of() -> String {
    format!(
        "Eight Bells {} on {}, WebView {}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        tauri::webview_version().unwrap_or_else(|_| "unknown".into())
    )
}

/// What to send when something went wrong: what runs, and the end
/// of the log. It goes nowhere by itself: the window copies it.
#[tauri::command]
fn report_of_faults() -> String {
    format!("{}\n\n{}", made_of(), log::tail(120))
}

/// The version that runs.
#[tauri::command]
fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Where the releases are. The app asks nothing of the network: it
/// hands this one address to the player's browser, when asked to.
const RELEASES: &str = "https://github.com/MightyOwl4/eight-bells/releases/latest";

/// Shows the latest release in the player's browser.
#[tauri::command]
fn open_releases() {
    #[cfg(windows)]
    let opened = std::process::Command::new("explorer").arg(RELEASES).spawn();
    #[cfg(not(windows))]
    let opened = std::process::Command::new("xdg-open").arg(RELEASES).spawn();
    if let Err(why) = opened {
        log::fault(&format!("the releases could not be shown: {why}"));
    }
}

/// Shows the folder of the app's files.
#[tauri::command]
fn open_folder(app: AppHandle) {
    let folder = data_file(&app, "");
    #[cfg(windows)]
    let opened = std::process::Command::new("explorer").arg(&folder).spawn();
    #[cfg(not(windows))]
    let opened = std::process::Command::new("xdg-open").arg(&folder).spawn();
    if let Err(why) = opened {
        log::fault(&format!("the folder could not be shown: {why}"));
    }
}

/// A fault the window met, for the log.
#[tauri::command]
fn fault(what: String) {
    log::fault(&what);
}

/// What the splash window is to say.
#[tauri::command]
fn splash(board: State<Board>) -> Option<words::Words> {
    board.open().splash.clone()
}

#[tauri::command]
fn dismiss_splash(app: AppHandle) {
    if let Some(window) = app.get_webview_window("splash") {
        let _ = window.destroy();
    }
}

/// The splash: a small window in front of the launcher, said once,
/// closed with a click, and nothing follows from it. Never shown
/// while the game runs.
fn show_splash(app: &AppHandle, words: words::Words) {
    app.state::<Board>().open().splash = Some(words.clone());
    // one that still shows is told the new words: a window cannot be
    // made anew in the moment its like is going
    if let Some(shown) = app.get_webview_window("splash") {
        let _ = shown.emit("splash", &words);
        let _ = shown.show();
        return;
    }
    let built =
        WebviewWindowBuilder::new(app, "splash", WebviewUrl::App("index.html?splash".into()))
            .title("Eight Bells")
            .inner_size(460.0, 250.0)
            .resizable(false)
            .minimizable(false)
            .maximizable(false)
            .always_on_top(true)
            // the ground colour from the first moment, not white
            .background_color(tauri::utils::config::Color(21, 32, 43, 255))
            .skip_taskbar(true)
            .center()
            .build();
    if let Err(why) = built {
        log::fault(&format!("splash not shown: {why}"));
    }
}

/// The window is made when it is asked for and let go when it is
/// closed: a window that merely hides keeps its whole browser in
/// memory, beside a game that wants all there is. The watch needs
/// no window.
fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    // On Windows a window cannot be made from inside the handler of a
    // click or a menu: it is made from a thread of its own.
    let app = app.clone();
    let made = thread::Builder::new()
        .name("eight-bells-window".into())
        .spawn(move || {
            let made = app
                .config()
                .app
                .windows
                .iter()
                .find(|window| window.label == "main")
                .ok_or_else(|| "no main window is described".to_string())
                .and_then(|described| {
                    WebviewWindowBuilder::from_config(&app, described)
                        .and_then(|builder| builder.build())
                        .map_err(|e| e.to_string())
                });
            match made {
                Ok(window) => {
                    fit(&window);
                    let _ = window.show();
                    let _ = window.set_focus();
                }
                // asked for twice in a breath: the first is on its way
                Err(why) => log::fault(&format!("the window could not be made: {why}")),
            }
        });
    if let Err(why) = made {
        log::fault(&format!("the window could not be made: {why}"));
    }
}

/// The window is described as large as shows both screens whole. A
/// screen smaller than that gets a window that fits it: no wider and
/// no taller than the screen, less a margin for the taskbar.
fn fit(window: &tauri::WebviewWindow) {
    let (Ok(Some(screen)), Ok(size)) = (window.current_monitor(), window.outer_size()) else {
        return;
    };
    let room = screen.size();
    let most = tauri::PhysicalSize::new(
        room.width.saturating_sub(40),
        room.height.saturating_sub(100),
    );
    if size.width <= most.width && size.height <= most.height {
        return;
    }
    let fitted = tauri::PhysicalSize::new(size.width.min(most.width), size.height.min(most.height));
    let _ = window.set_size(fitted);
    let at = screen.position();
    let _ = window.set_position(tauri::PhysicalPosition::new(
        at.x + (room.width.saturating_sub(fitted.width) / 2) as i32,
        at.y + (most.height.saturating_sub(fitted.height) / 2) as i32,
    ));
}

fn silence(app: &AppHandle, minutes: i64) {
    app.state::<Board>().open().silenced_until = Some(Local::now() + TimeDelta::minutes(minutes));
}

/// A file of the app's own, in its data folder.
fn data_file(app: &AppHandle, name: &str) -> std::path::PathBuf {
    app.path()
        .app_data_dir()
        .map(|dir| dir.join(name))
        .unwrap_or_else(|_| name.into())
}

fn keep_watch(app: AppHandle, board: Board) {
    let limits_file = app
        .path()
        .app_data_dir()
        .map(|dir| dir.join("limits.json"))
        .unwrap_or_else(|_| "limits.json".into());
    let settings_path = limits_file.with_file_name("settings.json");
    log::start(limits_file.with_file_name("eight-bells.log"));
    log::note(&format!("started: {}", made_of()));
    setup::restore_start_with_windows(&app);
    let mut settings = SettingsFile::new(settings_path.clone());
    let mut watch = Watch::begin(limits_file.clone());
    let bellman = app.state::<Bellman>();
    // what the history was last judged for, and when
    let mut judged: Option<(u64, &'static str, chrono::NaiveDate, DateTime<Local>)> = None;
    loop {
        let now = Local::now();
        settings.refresh();
        if std::mem::take(&mut board.open().try_a_bell) {
            bellman.ring(Stroke {
                kind: BellKind::Commitment,
                own: settings.settings.sound_for("commitment", None),
                volume: settings.settings.volume,
                done: None,
            });
            if let Err(why) = app
                .notification()
                .builder()
                .title("A bell, to try it")
                .body("This is how Eight Bells sounds and where it shows.")
                .show()
            {
                log::fault(&format!("notification not shown: {why}"));
            }
        }
        let silenced_until = board.open().silenced_until.filter(|until| *until > now);
        match watch.look(now, silenced_until) {
            Ok(look) => {
                // the splash belongs to the launcher: it goes when the
                // launcher's window does, and never stays over the game
                if !matches!(look.running, Running::Launcher { .. }) {
                    dismiss_splash(app.clone());
                }
                // however many slots have nothing left, one splash
                let splashes: Vec<_> = look.output.bells.due.iter().filter(|b| b.splash).collect();
                if let Some(words) = words::splash(&splashes, &look.output.left) {
                    log::note(&format!("splash: {}", words.title));
                    show_splash(&app, words);
                }
                for bell in look.output.bells.due.iter().filter(|b| !b.splash) {
                    bellman.ring(Stroke {
                        kind: bell.kind,
                        own: settings
                            .settings
                            .sound_for(sound_name(bell.kind), bell.id.as_deref()),
                        volume: settings.settings.volume,
                        done: None,
                    });
                    let words = words::words(bell, &look.output.left);
                    if let Err(why) = app
                        .notification()
                        .builder()
                        .title(words.title)
                        .body(words.body)
                        .show()
                    {
                        log::fault(&format!("notification not shown: {why}"));
                    }
                }
                if let Some(tray) = app.tray_by_id("main") {
                    let _ = tray.set_tooltip(Some(words::tooltip(&look.output.left)));
                }
                let running = match look.running {
                    Running::Nothing => "nothing",
                    Running::Launcher { .. } => "launcher",
                    Running::Game { .. } if look.in_universe => "universe",
                    Running::Game { .. } => "game",
                };
                if judged.is_none_or(|(_, was, _, _)| was != running) {
                    log::note(&format!("running: {running}"));
                }
                // the history: when something changed, and now and
                // then while play goes on
                let state = (watch.limits_version, running, look.today);
                let stale = judged.is_none_or(|(version, was, day, at)| {
                    (version, was, day) != state || now - at >= HISTORY_EVERY
                });
                if stale {
                    match watch.history(now) {
                        Ok(history) => {
                            let _ = app.emit("history", &history);
                            let mut shared = board.open();
                            shared.history = Some(history);
                            shared.known = Some(watch.facts(now));
                            judged = Some((state.0, state.1, state.2, now));
                        }
                        Err(why) => log::fault(&format!("the history could not be judged: {why}")),
                    }
                }
                let report = Report {
                    output: look.output,
                    today: look.today,
                    running,
                    installs: watch
                        .installs
                        .iter()
                        .map(|i| i.folder.display().to_string())
                        .collect(),
                    limits_file: limits_file.display().to_string(),
                    limits_error: watch.limits_error.clone(),
                    settings_file: settings_path.display().to_string(),
                    settings_error: settings.error.clone(),
                    silenced_until,
                };
                let _ = app.emit("report", &report);
                board.open().report = Some(report);
            }
            Err(why) => log::fault(&format!("the watch could not judge: {why}")),
        }
        thread::sleep(LOOK_EVERY);
    }
}

/// Said to the app when Windows starts it at sign-in: no window.
const HIDDEN: &str = "--hidden";

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    log::heed_panics();
    tauri::Builder::default()
        // must be the first plugin: a second start shows the first
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if !args.iter().any(|arg| arg == HIDDEN) {
                show_main(app)
            }
        }))
        .plugin(tauri_plugin_notification::init())
        // started by Windows at sign-in, it is told to keep to the tray
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![HIDDEN]),
        ))
        // the main window comes back where and as large as it was left;
        // not whether it showed — it is hidden to the tray, not closed
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(
                    tauri_plugin_window_state::StateFlags::SIZE
                        | tauri_plugin_window_state::StateFlags::POSITION
                        | tauri_plugin_window_state::StateFlags::MAXIMIZED,
                )
                .with_denylist(&["splash"])
                .build(),
        )
        .manage(Board::default())
        .manage(Bellman::start())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            report,
            history,
            statistics,
            fault,
            report_of_faults,
            open_folder,
            version,
            open_releases,
            splash,
            dismiss_splash,
            setup::limits_now,
            setup::save_limits,
            setup::settings_now,
            setup::save_settings,
            setup::starts_with_windows,
            setup::start_with_windows,
            setup::try_bell
        ])
        .setup(|app| {
            let open = MenuItem::with_id(app, "open", "Open Eight Bells", true, None::<&str>)?;
            let silence_15 =
                MenuItem::with_id(app, "silence-15", "Silence for 15 min", true, None::<&str>)?;
            let silence_30 =
                MenuItem::with_id(app, "silence-30", "Silence for 30 min", true, None::<&str>)?;
            let try_it =
                MenuItem::with_id(app, "try", "Ring a bell, to try it", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let line = PredefinedMenuItem::separator(app)?;
            let line_2 = PredefinedMenuItem::separator(app)?;
            let menu = Menu::with_items(
                app,
                &[
                    &open,
                    &line,
                    &silence_15,
                    &silence_30,
                    &try_it,
                    &line_2,
                    &quit,
                ],
            )?;
            let mut tray = TrayIconBuilder::with_id("main")
                .tooltip("Eight Bells")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => show_main(app),
                    "silence-15" => silence(app, 15),
                    "silence-30" => silence(app, 30),
                    "try" => app.state::<Board>().open().try_a_bell = true,
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_main(tray.app_handle());
                    }
                });
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.build(app)?;

            // the window is made unseen, so that a start at sign-in
            // shows nothing but the tray icon
            if !std::env::args().any(|arg| arg == HIDDEN) {
                show_main(app.handle());
            }

            let handle = app.handle().clone();
            let board = app.state::<Board>().inner().clone();
            thread::Builder::new()
                .name("eight-bells-watch".into())
                .spawn(move || keep_watch(handle, board))?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("Eight Bells could not start")
        // closing the last window is not quitting: the app stays in
        // the tray, and only its menu's Quit ends it
        .run(|_app, event| {
            if let RunEvent::ExitRequested {
                code: None, api, ..
            } = event
            {
                api.prevent_exit();
            }
        });
}
