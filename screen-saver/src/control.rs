use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::fd::AsRawFd;
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use solanum_common::paths;

pub const SAVER: &str = "screen-saver.pid";
pub const VEIL: &str = "veil.pid";

fn path(which: &str) -> PathBuf {
    paths::runtime().join(which)
}

fn flock(file: &File, how: i32) -> bool {
    unsafe { libc::flock(file.as_raw_fd(), how | libc::LOCK_NB) == 0 }
}

pub fn hold(which: &str) -> io::Result<Option<File>> {
    let path = path(which);
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)?;
    for _ in 0..5 {
        if flock(&file, libc::LOCK_EX) {
            file.set_len(0)?;
            write!(file, "{}", std::process::id())?;
            return Ok(Some(file));
        }
        thread::sleep(Duration::from_millis(20));
    }
    Ok(None)
}

pub fn running(which: &str) -> Option<i32> {
    let mut file = File::open(path(which)).ok()?;
    if flock(&file, libc::LOCK_SH) {
        return None;
    }
    let mut text = String::new();
    file.read_to_string(&mut text).ok()?;
    text.trim().parse().ok()
}

pub fn stop(which: &str) -> bool {
    let Some(pid) = running(which) else {
        return false;
    };
    unsafe { libc::kill(pid, libc::SIGTERM) };
    for _ in 0..40 {
        if running(which).is_none() {
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }
    true
}
