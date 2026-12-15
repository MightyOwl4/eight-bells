use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};

use crate::parse::{trim, Run, RunReader};

/// Follows the live `Game.log` as the game writes it.
#[derive(Debug)]
pub struct Follower {
    path: PathBuf,
    /// How far the file has been read.
    offset: u64,
    /// A last line still without its ending.
    tail: Vec<u8>,
    reader: RunReader,
}

impl Follower {
    pub fn new(path: impl Into<PathBuf>) -> Follower {
        Follower {
            path: path.into(),
            offset: 0,
            tail: Vec::new(),
            reader: RunReader::new(),
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Reads what was written since the last call. A file that got
    /// shorter is a new run: the game started again.
    pub fn poll(&mut self) -> io::Result<()> {
        let length = match std::fs::metadata(&self.path) {
            Ok(meta) => meta.len(),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                self.reset();
                return Ok(());
            }
            Err(e) => return Err(e),
        };
        if length < self.offset {
            self.reset();
        }
        if length == self.offset {
            return Ok(());
        }
        let mut file = File::open(&self.path)?;
        file.seek(SeekFrom::Start(self.offset))?;
        let mut fresh = Vec::new();
        file.take(length - self.offset).read_to_end(&mut fresh)?;
        self.offset += fresh.len() as u64;

        self.tail.extend_from_slice(&fresh);
        let mut start = 0;
        while let Some(end) = self.tail[start..].iter().position(|b| *b == b'\n') {
            self.reader.feed(trim(&self.tail[start..start + end]));
            start += end + 1;
        }
        self.tail.drain(..start);
        Ok(())
    }

    /// The run in the log. With the game not running, a run without
    /// a quit line is over: it ended at the log's last line.
    pub fn run(&self, game_running: bool) -> Option<Run> {
        if game_running {
            self.reader.run()
        } else {
            self.reader.finished()
        }
    }

    fn reset(&mut self) {
        self.offset = 0;
        self.tail.clear();
        self.reader = RunReader::new();
    }
}
