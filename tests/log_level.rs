mod common;

use dlt_log::init;
use regex::Regex;
use std::cell::Cell;
use std::fmt;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// Counts how often it is formatted.
struct Counter<'a>(&'a Cell<usize>);

impl fmt::Display for Counter<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.set(self.0.get() + 1);
        write!(f, "formatted")
    }
}

/// Logs and panics when it is formatted.
struct Panicking(u32);

impl fmt::Display for Panicking {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        log::info!("nested {}", self.0);
        panic!("formatting failed");
    }
}

#[test]
fn log_level_test() {
    // do not depend on the default level, must be set before DLT is initialized
    std::env::set_var("DLT_INITIAL_LOG_LEVEL", "::4");
    assert!(init("TEST", "Rust tests", "LVL", "Integration tests").is_ok());

    // messages of disabled levels are not formatted
    let count = Cell::new(0);
    log::trace!("{}", Counter(&count));
    log::debug!("{}", Counter(&count));
    assert_eq!(count.get(), 0);
    log::info!("{}", Counter(&count));
    assert_eq!(count.get(), 1);

    // a panic while formatting discards only this message, and logging while formatting works;
    // unique marker, so that messages of previous runs do not match
    let marker = std::process::id();
    assert!(catch_unwind(AssertUnwindSafe(|| {
        log::info!("panicking {} {}", marker, Panicking(marker));
    }))
    .is_err());
    log::info!("after panic {}", marker);

    // get data, skip the check if the daemon is not running
    if let Some(stdout) = common::dlt_receive() {
        for (text, expected) in [
            ("nested", true),
            ("after panic", true),
            ("panicking", false),
        ] {
            let pattern = format!(r"TEST LVL.*info.*\] {} {}", text, marker);
            assert_eq!(
                Regex::new(&pattern).unwrap().is_match(&stdout),
                expected,
                "unexpected result for message '{text}'"
            );
        }
    }
}
