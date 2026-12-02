//! Lightweight structured logging (roadmap M0-9). A `Logger` buffers leveled
//! entries; in a windowed app you'd also tee them to the console.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

#[derive(Clone, Debug, Default)]
pub struct Logger {
    pub entries: Vec<(Level, String)>,
}

impl Logger {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn log(&mut self, level: Level, msg: impl Into<String>) {
        self.entries.push((level, msg.into()));
    }
    pub fn count_at(&self, level: Level) -> usize {
        self.entries.iter().filter(|(l, _)| *l == level).count()
    }
    pub fn last(&self) -> Option<&(Level, String)> {
        self.entries.last()
    }
}

/// Convenience logging macro.
#[macro_export]
macro_rules! nova_log {
    ($logger:expr, $lvl:expr, $($arg:tt)*) => {
        $logger.log($lvl, format!($($arg)*))
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logs_and_counts() {
        let mut l = Logger::new();
        l.log(Level::Info, "boot");
        l.log(Level::Warn, "low mem");
        l.log(Level::Warn, "again");
        assert_eq!(l.count_at(Level::Warn), 2);
        assert_eq!(l.last().unwrap().1, "again");
    }
}
