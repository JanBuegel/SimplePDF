//! Log file for diagnosing problems on presentation PCs, where release builds have no console.
//!
//! Windows: `%LOCALAPPDATA%\Blattwerk\blattwerk.log`. Linux: `$XDG_STATE_HOME/blattwerk/blattwerk.log`
//! (`~/.local/state/…`, in the Flatpak `~/.var/app/io.github.janbuegel.Blattwerk/.local/state/…`).
//! Without such a folder it goes to the temp folder. Each start appends to it. Panics are logged too.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Instant;

use log::{Level, LevelFilter, Log, Metadata, Record};

struct FileLog {
    file: Mutex<File>,
    start: Instant,
}

impl Log for FileLog {
    fn enabled(&self, meta: &Metadata) -> bool {
        // Everything of our own; only warnings and errors from wgpu, winit and the rest.
        meta.level() <= Level::Warn || meta.target().starts_with("blattwerk")
    }

    fn log(&self, record: &Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let t = self.start.elapsed().as_secs_f64();
        if let Ok(mut f) = self.file.lock() {
            let _ = writeln!(
                f,
                "{t:9.3} {:5} {}: {}",
                record.level(),
                record.target(),
                record.args()
            );
        }
    }

    fn flush(&self) {
        if let Ok(mut f) = self.file.lock() {
            let _ = f.flush();
        }
    }
}

const FILE_NAME: &str = "blattwerk.log";

#[cfg(windows)]
pub fn path() -> PathBuf {
    match dirs::data_local_dir() {
        Some(dir) => dir.join("Blattwerk").join(FILE_NAME),
        None => std::env::temp_dir().join(FILE_NAME),
    }
}

#[cfg(not(windows))]
pub fn path() -> PathBuf {
    match dirs::state_dir().or_else(dirs::data_local_dir) {
        Some(dir) => dir.join("blattwerk").join(FILE_NAME),
        None => std::env::temp_dir().join(FILE_NAME),
    }
}

/// Starts logging; without a writable log file the app runs without one.
pub fn init() {
    let path = path();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    // Appends, so earlier runs stay readable; starts over once the file gets large.
    let large = std::fs::metadata(&path).is_ok_and(|m| m.len() > 4 << 20);
    let file = if large {
        File::create(&path)
    } else {
        OpenOptions::new().create(true).append(true).open(&path)
    };
    let Ok(file) = file else {
        return;
    };
    let logger = FileLog {
        file: Mutex::new(file),
        start: Instant::now(),
    };
    if log::set_boxed_logger(Box::new(logger)).is_err() {
        return;
    }
    log::set_max_level(LevelFilter::Debug);

    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log::error!("PANIC: {info}");
        log::logger().flush();
        default_hook(info);
    }));
}
