//! The parts that touch the disk, against files made for the test.

use std::{
    fs,
    io::Write,
    path::PathBuf,
    sync::atomic::{AtomicU32, Ordering},
};

use eight_bells_sclog::{backups, find, read_log, Follower};

const START: &str = "<2026-12-13T19:42:54.340Z> Log started on Sun Dec 13 19:42:54 2026\r\n";
const JOIN: &str = "<2026-12-13T19:43:27.369Z> [Notice] <Join PU> address[10.0.0.1]\r\n";
const NOISE: &str = "<2026-12-13T22:00:00.000Z> [CIG] something else\r\n";
const QUIT: &str = "<2026-12-13T23:34:01.100Z> [Notice] <SystemQuit> CSystem::Quit invoked\r\n";
const START_AGAIN: &str = "<2026-12-14T08:00:00.000Z> Log started on Mon Dec 14 08:00:00 2026\r\n";

/// A folder of its own for one test, under the system's temp folder.
fn scratch(name: &str) -> PathBuf {
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let n = COUNT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("eight-bells-{}-{name}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_finished_log_and_the_backups_folder() {
    let channel = scratch("backups").join("StarCitizen").join("LIVE");
    fs::create_dir_all(channel.join("logbackups")).unwrap();
    let log = channel
        .join("logbackups")
        .join("Game Build(1) 13 Dec 26 (21 42 48).log");
    fs::write(&log, [START, JOIN, NOISE].concat()).unwrap();
    fs::write(channel.join("logbackups").join("notes.txt"), "not a log").unwrap();

    assert_eq!(backups(&channel), vec![log.clone()]);
    let run = read_log(&log).unwrap().unwrap();
    assert!(!run.clean);
    assert_eq!(run.stays.len(), 1);
    assert_eq!(run.stays[0].to, run.ended);

    let library = channel.parent().unwrap().to_path_buf();
    let installs = find::in_libraries(&[library.clone(), library]);
    assert_eq!(installs.len(), 1);
    assert_eq!(installs[0].channel, "LIVE");
    assert_eq!(installs[0].folder, channel);
}

#[test]
fn following_a_log_as_it_grows() {
    let path = scratch("follow").join("Game.log");
    let mut follower = Follower::new(&path);

    // no file yet
    follower.poll().unwrap();
    assert_eq!(follower.run(true), None);

    // the game starts; the last line has not got its ending yet
    let mut file = fs::File::create(&path).unwrap();
    write!(file, "{START}{}", &JOIN[..30]).unwrap();
    follower.poll().unwrap();
    assert!(follower.run(true).unwrap().stays.is_empty());

    // the line is finished: in the universe, and still there
    write!(file, "{}{NOISE}", &JOIN[30..]).unwrap();
    follower.poll().unwrap();
    let live = follower.run(true).unwrap();
    assert_eq!(live.stays.len(), 1);
    assert_eq!(live.stays[0].to, None);
    assert_eq!(live.ended, None);

    // the same log with the game gone: it ended at its last line
    let gone = follower.run(false).unwrap();
    assert!(!gone.clean);
    assert_eq!(gone.stays[0].to, gone.ended);

    // a clean quit
    write!(file, "{QUIT}").unwrap();
    follower.poll().unwrap();
    assert!(follower.run(true).unwrap().clean);

    // the game starts again: the file begins anew, shorter
    drop(file);
    fs::write(&path, START_AGAIN).unwrap();
    follower.poll().unwrap();
    let again = follower.run(true).unwrap();
    assert_eq!(again.started.to_rfc3339(), "2026-12-14T08:00:00+00:00");
    assert!(again.stays.is_empty());
}
