//! Star Citizen's own log files, read for two things only: when the
//! game ran, and when the player was in the universe.
//!
//! The game writes `Game.log` in its channel folder (LIVE, PTU, …)
//! and moves it to `logbackups` at the next start. One file is one
//! run of the game. Four lines are read and nothing else: the log's
//! opening line, entering the universe, leaving it, and the quit.
//! Every other line is looked at only for the time it carries.
//!
//! The files are opened for reading and never written. Times are
//! UTC, as the game writes them; the caller makes them local.

pub mod find;
mod follow;
mod parse;

pub use follow::Follower;
pub use parse::{backups, read_log, Run, RunReader, Stay};
