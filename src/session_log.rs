use std::io::{self, IsTerminal, Write};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

const LEVEL_VAR: &str = "LOG_LEVEL";

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Level {
    Off,
    Info,
    Debug,
}

fn level() -> Level {
    static LEVEL: OnceLock<Level> = OnceLock::new();
    *LEVEL.get_or_init(|| {
        if io::stderr().is_terminal() {
            return Level::Off;
        }
        match std::env::var(LEVEL_VAR).as_deref() {
            Ok("info") => Level::Info,
            Ok("debug" | "trace") => Level::Debug,
            _ => Level::Off,
        }
    })
}

fn write(needed: Level, kind: &str, text: impl FnOnce() -> String) {
    if level() < needed {
        return;
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let _ = writeln!(
        io::stderr(),
        "{}.{:03} {kind} {}",
        now.as_secs(),
        now.subsec_millis(),
        text()
    );
}

pub fn info(kind: &str, text: impl FnOnce() -> String) {
    write(Level::Info, kind, text);
}

pub fn debug(kind: &str, text: impl FnOnce() -> String) {
    write(Level::Debug, kind, text);
}
