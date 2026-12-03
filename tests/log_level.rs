use dlt_log::init;
use std::cell::Cell;
use std::fmt;

/// Counts how often it is formatted.
struct CountFormat<'a>(&'a Cell<usize>);

impl fmt::Display for CountFormat<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.set(self.0.get() + 1);
        write!(f, "counted")
    }
}

#[test]
fn log_level_test() {
    // set the log level explicitly, for an app ID not used by other tests, so that a level stored
    // by the daemon does not matter
    std::env::set_var("DLT_INITIAL_LOG_LEVEL", "TLVL:INT:4");
    assert!(init("TLVL", "Rust tests", "INT", "Integration tests").is_ok());

    assert!(log::log_enabled!(log::Level::Error));
    assert!(log::log_enabled!(log::Level::Warn));
    assert!(log::log_enabled!(log::Level::Info));
    assert!(!log::log_enabled!(log::Level::Debug));
    assert!(!log::log_enabled!(log::Level::Trace));

    // messages of disabled levels are not formatted
    let count = Cell::new(0);
    log::trace!("{}", CountFormat(&count));
    log::debug!("{}", CountFormat(&count));
    assert_eq!(count.get(), 0);

    // messages of enabled levels are formatted
    log::info!("{}", CountFormat(&count));
    assert_eq!(count.get(), 1);
}
