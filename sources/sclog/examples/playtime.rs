//! Adds up a channel folder's past runs:
//! `cargo run --release --example playtime -- "D:\…\StarCitizen\LIVE"`

use std::{path::PathBuf, time::Instant};

use eight_bells_sclog::{backups, read_log};

fn main() {
    let Some(folder) = std::env::args_os().nth(1).map(PathBuf::from) else {
        eprintln!("usage: playtime <channel folder>");
        std::process::exit(2);
    };
    let begun = Instant::now();
    let (mut logs, mut runs, mut unclean, mut stays) = (0, 0, 0, 0);
    let (mut ran, mut in_universe) = (0i64, 0i64);
    for path in backups(&folder) {
        logs += 1;
        let Ok(Some(run)) = read_log(&path) else {
            continue;
        };
        runs += 1;
        unclean += usize::from(!run.clean);
        stays += run.stays.len();
        ran += run.ended.map_or(0, |end| (end - run.started).num_seconds());
        in_universe += run
            .stays
            .iter()
            .map(|s| s.to.map_or(0, |to| (to - s.from).num_seconds()))
            .sum::<i64>();
    }
    println!(
        "{logs} logs, {runs} runs ({unclean} without a quit line), {stays} stays in the universe"
    );
    println!(
        "the game ran {:.1} h; in the universe {:.1} h",
        ran as f64 / 3600.0,
        in_universe as f64 / 3600.0
    );
    println!("read in {:.1} s", begun.elapsed().as_secs_f64());
}
