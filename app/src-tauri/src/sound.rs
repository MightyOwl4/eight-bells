//! The bells themselves. Played from here, not from the window: a
//! sound needs no window, and the game is in front anyway.

use std::{
    fs::File,
    io::{BufReader, Cursor},
    path::PathBuf,
    sync::mpsc,
    thread,
};

use eight_bells_engine::BellKind;
use rodio::{Decoder, DeviceSinkBuilder, Player};

/// The sounds that come with the app, one per kind of bell.
fn default_sound(kind: BellKind) -> &'static [u8] {
    match kind {
        BellKind::CapAhead | BellKind::WeekAhead => include_bytes!("../sounds/cap_ahead.ogg"),
        BellKind::CapReached | BellKind::CapOver | BellKind::WeekReached | BellKind::WeekOver => {
            include_bytes!("../sounds/cap_reached.ogg")
        }
        BellKind::Commitment => include_bytes!("../sounds/commitment.ogg"),
        BellKind::BedtimeAhead => include_bytes!("../sounds/bedtime_ahead.ogg"),
        BellKind::Bedtime => include_bytes!("../sounds/bedtime.ogg"),
    }
}

/// The name a kind of bell's sound goes by in `settings.json`. The
/// bells past a cap ring as the one at the cap, the week's as the day's.
pub fn sound_name(kind: BellKind) -> &'static str {
    match kind {
        BellKind::CapAhead | BellKind::WeekAhead => "cap_ahead",
        BellKind::CapReached | BellKind::CapOver | BellKind::WeekReached | BellKind::WeekOver => {
            "cap_reached"
        }
        BellKind::Commitment => "commitment",
        BellKind::BedtimeAhead => "bedtime_ahead",
        BellKind::Bedtime => "bedtime",
    }
}

/// The bell a name in `settings.json` stands for.
pub fn kind_named(name: &str) -> Option<BellKind> {
    [
        BellKind::CapAhead,
        BellKind::CapReached,
        BellKind::Commitment,
        BellKind::BedtimeAhead,
        BellKind::Bedtime,
    ]
    .into_iter()
    .find(|kind| sound_name(*kind) == name)
}

pub struct Stroke {
    pub kind: BellKind,
    /// A sound file of the player's own, in place of the default.
    pub own: Option<PathBuf>,
    /// 0.0 to 1.0
    pub volume: f32,
    /// Told when the bell has rung out, or could not ring.
    pub done: Option<mpsc::Sender<()>>,
}

/// Rings one bell after another on a thread of its own.
pub struct Bellman {
    strokes: mpsc::Sender<Stroke>,
}

impl Bellman {
    pub fn start() -> Bellman {
        let (strokes, waiting) = mpsc::channel::<Stroke>();
        thread::Builder::new()
            .name("eight-bells-bellman".into())
            .spawn(move || {
                for stroke in waiting {
                    if let Err(why) = ring(&stroke) {
                        crate::log::fault(&format!("bell not rung: {why}"));
                    }
                    if let Some(done) = &stroke.done {
                        let _ = done.send(());
                    }
                }
            })
            .expect("a thread for the bells");
        Bellman { strokes }
    }

    pub fn ring(&self, stroke: Stroke) {
        let _ = self.strokes.send(stroke);
    }
}

/// Opens the sound device for this one bell — whichever is the
/// default now, a headset plugged in since included — and waits
/// until the bell has rung out.
fn ring(stroke: &Stroke) -> Result<(), String> {
    let device = DeviceSinkBuilder::open_default_sink().map_err(|e| e.to_string())?;
    let player = Player::connect_new(device.mixer());
    player.set_volume(stroke.volume.clamp(0.0, 1.0));
    let own = stroke
        .own
        .as_ref()
        .and_then(|path| File::open(path).ok())
        .and_then(|file| Decoder::new(BufReader::new(file)).ok());
    match own {
        Some(sound) => player.append(sound),
        // a file that is gone or cannot be read: the default rings
        None => player.append(
            Decoder::new(Cursor::new(default_sound(stroke.kind))).map_err(|e| e.to_string())?,
        ),
    }
    player.sleep_until_end();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_default_bell_can_be_read() {
        for kind in [
            BellKind::CapAhead,
            BellKind::CapReached,
            BellKind::Commitment,
            BellKind::BedtimeAhead,
            BellKind::Bedtime,
        ] {
            let sound = Decoder::new(Cursor::new(default_sound(kind))).expect("a sound");
            assert!(sound.count() > 44_100, "{kind:?} is shorter than a second");
        }
    }
}
