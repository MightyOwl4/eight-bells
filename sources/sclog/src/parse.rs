use std::{
    fs::File,
    io::{self, BufRead, BufReader},
    path::{Path, PathBuf},
};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// One run of the game: from its start to its close.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Run {
    pub started: DateTime<Utc>,
    /// None: still running, as far as the log says.
    pub ended: Option<DateTime<Utc>>,
    /// The game wrote its quit line. False for a crash or a kill —
    /// the run then ended at the log's last line.
    pub clean: bool,
    /// The time in the universe, earliest first.
    pub stays: Vec<Stay>,
    /// What the game ran as — `PUB`, `PTU`, … — as the head of the
    /// log says it. Not the folder the log lies in: folders are
    /// copied, logs and all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel: Option<String>,
    /// The game's version as far as the minor: `4.10`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stay {
    pub from: DateTime<Utc>,
    /// None: in the universe now.
    pub to: Option<DateTime<Utc>>,
}

/// `<2026-12-13T19:42:54.340Z>`: 24 characters between the brackets.
const STAMP: usize = 24;
const OPENING: &[u8] = b" Log started on ";
/// `<…> [Trace] Environment:   PUB`
const ENVIRONMENT: &[u8] = b" [Trace] Environment:";
/// `<…> Branch: sc-alpha-4.10.0`
const BRANCH: &[u8] = b" Branch:";

/// Reads a log line by line.
#[derive(Debug, Default)]
pub struct RunReader {
    run: Option<Run>,
    /// The time on the last line that carried one.
    last: Option<[u8; STAMP]>,
}

impl RunReader {
    pub fn new() -> RunReader {
        RunReader::default()
    }

    /// One line, without its line ending.
    pub fn feed(&mut self, line: &[u8]) {
        let Some(stamp) = stamp_of(line) else { return };
        self.last = Some(stamp);
        let rest = &line[STAMP + 2..];
        if rest.starts_with(OPENING) {
            self.run = moment(&stamp).map(|started| Run {
                started,
                ended: None,
                clean: false,
                stays: Vec::new(),
                channel: None,
                version: None,
            });
            return;
        }
        let Some(run) = self.run.as_mut() else { return };
        if run.ended.is_some() {
            return;
        }
        // the head of the log says what ran; each is said once
        if run.channel.is_none() {
            if let Some(said) = rest.strip_prefix(ENVIRONMENT) {
                run.channel = word(said);
                return;
            }
        }
        if run.version.is_none() {
            if let Some(said) = rest.strip_prefix(BRANCH) {
                run.version = version_of(said);
                return;
            }
        }
        let Some(what) = tag_of(rest) else { return };
        match what {
            b"Join PU" => {
                // a second entry without a leave is the same stay
                if run.stays.last().is_none_or(|s| s.to.is_some()) {
                    if let Some(from) = moment(&stamp) {
                        run.stays.push(Stay { from, to: None });
                    }
                }
            }
            b"EndSession" => close_stay(run, moment(&stamp)),
            b"SystemQuit" => {
                if let Some(at) = moment(&stamp) {
                    close_stay(run, Some(at));
                    run.ended = Some(at);
                    run.clean = true;
                }
            }
            _ => {}
        }
    }

    /// The run as the log has it so far.
    pub fn run(&self) -> Option<Run> {
        self.run.clone()
    }

    /// The run of a log that will get no more lines: without a quit
    /// line it ended at the last line, and so did a stay left open.
    pub fn finished(&self) -> Option<Run> {
        let mut run = self.run.clone()?;
        if run.ended.is_none() {
            let at = self
                .last
                .as_ref()
                .and_then(moment)
                .unwrap_or(run.started)
                .max(run.started);
            close_stay(&mut run, Some(at));
            run.ended = Some(at);
        }
        Some(run)
    }
}

/// The one word said, without the blanks around it.
fn word(said: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(said).ok()?.trim();
    (!text.is_empty() && !text.contains(char::is_whitespace)).then(|| text.to_string())
}

/// `sc-alpha-4.10.0` or `sc-alpha-4.8.0-hotfix`: `4.10`, `4.8` — the
/// first two numbers with a dot between them.
fn version_of(said: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(said).ok()?.trim();
    let start = text.find(|c: char| c.is_ascii_digit())?;
    let mut numbers = text[start..]
        .split(|c: char| !c.is_ascii_digit())
        .take_while(|n| !n.is_empty());
    let (major, minor) = (numbers.next()?, numbers.next()?);
    text[start + major.len()..]
        .starts_with('.')
        .then(|| format!("{major}.{minor}"))
}

fn close_stay(run: &mut Run, at: Option<DateTime<Utc>>) {
    if let (Some(stay), Some(at)) = (run.stays.last_mut(), at) {
        if stay.to.is_none() {
            stay.to = Some(at.max(stay.from));
        }
    }
}

fn stamp_of(line: &[u8]) -> Option<[u8; STAMP]> {
    if line.len() < STAMP + 2 || line[0] != b'<' || line[STAMP + 1] != b'>' {
        return None;
    }
    let stamp: [u8; STAMP] = line[1..=STAMP].try_into().ok()?;
    (stamp[STAMP - 1] == b'Z' && stamp[0].is_ascii_digit()).then_some(stamp)
}

fn moment(stamp: &[u8; STAMP]) -> Option<DateTime<Utc>> {
    let text = std::str::from_utf8(stamp).ok()?;
    DateTime::parse_from_rfc3339(text)
        .ok()
        .map(|at| at.with_timezone(&Utc))
}

/// The tag of ` [Notice] <Some::Class::Tag> …`, without what stands
/// before its last `::`.
fn tag_of(rest: &[u8]) -> Option<&[u8]> {
    let rest = rest.strip_prefix(b" [")?;
    let open = find(rest, b"] <")? + 3;
    let close = open + rest[open..].iter().position(|b| *b == b'>')?;
    let tag = &rest[open..close];
    Some(match rfind(tag, b"::") {
        Some(at) => &tag[at + 2..],
        None => tag,
    })
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

fn rfind(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).rposition(|w| w == needle)
}

/// The run a finished log file holds. None for a file that is not a
/// game log.
pub fn read_log(path: &Path) -> io::Result<Option<Run>> {
    let mut reader = RunReader::new();
    let mut file = BufReader::with_capacity(1 << 20, File::open(path)?);
    let mut line = Vec::new();
    loop {
        line.clear();
        if file.read_until(b'\n', &mut line)? == 0 {
            break;
        }
        reader.feed(trim(&line));
    }
    Ok(reader.finished())
}

pub(crate) fn trim(line: &[u8]) -> &[u8] {
    let line = line.strip_suffix(b"\n").unwrap_or(line);
    line.strip_suffix(b"\r").unwrap_or(line)
}

/// The logs of past runs kept beside `Game.log`, oldest first.
pub fn backups(channel_folder: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(channel_folder.join("logbackups")) else {
        return Vec::new();
    };
    let mut logs: Vec<(std::time::SystemTime, PathBuf)> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "log"))
        .filter_map(|p| Some((p.metadata().ok()?.modified().ok()?, p)))
        .collect();
    logs.sort();
    logs.into_iter().map(|(_, path)| path).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str) -> DateTime<Utc> {
        text.parse().unwrap()
    }

    fn read(lines: &[&str]) -> RunReader {
        let mut reader = RunReader::new();
        for line in lines {
            reader.feed(line.as_bytes());
        }
        reader
    }

    const START: &str = "<2026-12-13T19:42:54.340Z> Log started on Sun Dec 13 19:42:54 2026";
    const JOIN: &str =
        "<2026-12-13T19:43:27.369Z> [Notice] <Join PU> address[10.0.0.1] port[64300]";
    const LEAVE: &str =
        "<2026-12-13T21:06:50.192Z> [Notice] <CDisciplineServiceExternal::EndSession> Ending session";
    const JOIN_AGAIN: &str = "<2026-12-13T21:10:00.000Z> [Notice] <Join PU> address[10.0.0.2]";
    const NOISE: &str = "<2026-12-13T22:00:00.000Z> [CIG] something else entirely";
    const QUIT: &str = "<2026-12-13T23:34:01.100Z> [Notice] <SystemQuit> CSystem::Quit invoked";

    #[test]
    fn a_clean_run_with_two_stays() {
        let run = read(&[START, JOIN, LEAVE, JOIN_AGAIN, NOISE, QUIT])
            .finished()
            .unwrap();
        assert_eq!(run.started, at("2026-12-13T19:42:54.340Z"));
        assert_eq!(run.ended, Some(at("2026-12-13T23:34:01.100Z")));
        assert!(run.clean);
        assert_eq!(
            run.stays,
            vec![
                Stay {
                    from: at("2026-12-13T19:43:27.369Z"),
                    to: Some(at("2026-12-13T21:06:50.192Z")),
                },
                Stay {
                    from: at("2026-12-13T21:10:00Z"),
                    to: Some(at("2026-12-13T23:34:01.100Z")),
                },
            ]
        );
    }

    #[test]
    fn the_head_of_the_log_says_what_ran() {
        let run = read(&[
            START,
            "<2026-12-13T19:42:54.375Z> [Trace] Environment:   PUB",
            "<2026-12-13T19:42:54.376Z>    [Cmdline* ] --envtag='PUB'",
            "<2026-12-13T19:42:55.014Z> Branch: sc-alpha-4.10.0",
            "<2026-12-13T19:42:55.014Z> Tag: public",
            // said once: a later line of the like changes nothing
            "<2026-12-13T19:42:56.000Z> Branch: sc-alpha-9.9.9",
            JOIN,
            QUIT,
        ])
        .finished()
        .unwrap();
        assert_eq!(run.channel.as_deref(), Some("PUB"));
        assert_eq!(run.version.as_deref(), Some("4.10"));
        assert_eq!(run.stays.len(), 1);

        // a log that says neither is a run all the same
        let bare = read(&[START, JOIN, QUIT]).finished().unwrap();
        assert_eq!((bare.channel, bare.version), (None, None));
    }

    #[test]
    fn a_version_is_its_first_two_numbers() {
        assert_eq!(version_of(b" sc-alpha-4.10.0").as_deref(), Some("4.10"));
        assert_eq!(
            version_of(b" sc-alpha-4.8.0-hotfix").as_deref(),
            Some("4.8")
        );
        assert_eq!(version_of(b" sc-alpha-3.24.3").as_deref(), Some("3.24"));
        assert_eq!(version_of(b" main"), None);
        assert_eq!(version_of(b" build-12345"), None);
    }

    #[test]
    fn a_crash_ends_at_the_last_line() {
        let reader = read(&[START, JOIN, NOISE, "a line with no time on it"]);
        // while the log may still grow, the stay is open
        let live = reader.run().unwrap();
        assert_eq!(live.ended, None);
        assert_eq!(live.stays[0].to, None);
        // once it will not, both end where the log does
        let run = reader.finished().unwrap();
        assert_eq!(run.ended, Some(at("2026-12-13T22:00:00Z")));
        assert!(!run.clean);
        assert_eq!(run.stays[0].to, Some(at("2026-12-13T22:00:00Z")));
    }

    #[test]
    fn a_second_entry_without_a_leave_is_the_same_stay() {
        let run = read(&[START, JOIN, JOIN_AGAIN, QUIT]).finished().unwrap();
        assert_eq!(run.stays.len(), 1);
        assert_eq!(run.stays[0].from, at("2026-12-13T19:43:27.369Z"));
    }

    #[test]
    fn never_in_the_universe() {
        let run = read(&[START, NOISE, QUIT]).finished().unwrap();
        assert!(run.stays.is_empty());
        assert!(run.clean);
    }

    #[test]
    fn not_a_game_log() {
        assert_eq!(read(&["hello", JOIN, QUIT]).finished(), None);
    }

    #[test]
    fn nothing_after_the_quit_counts() {
        let run = read(&[START, QUIT, JOIN_AGAIN, QUIT]).finished().unwrap();
        assert!(run.stays.is_empty());
        assert_eq!(run.ended, Some(at("2026-12-13T23:34:01.100Z")));
    }
}
