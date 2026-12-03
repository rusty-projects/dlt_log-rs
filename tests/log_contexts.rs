mod common;

use dlt_log::{Builder, DltError, InitializeError};
use log::{log_enabled, Level};
use regex::Regex;

#[test]
fn log_contexts_test() {
    // each context has its own log level
    std::env::set_var("DLT_INITIAL_LOG_LEVEL", "TCTX:MAIN:4;TCTX:NET:6;TCTX:DB:2");

    let builder = Builder::new("TCTX", "Rust tests", "MAIN", "Default context")
        .context("NET", "Network", "app::net")
        .context("DB", "Database", "app::db")
        // same context for another target
        .context("NET", "Network", "other_crate");

    // an invalid additional context fails and undoes the registration, so a retry succeeds
    assert!(matches!(
        builder.clone().context("", "Empty ID", "app::empty").init(),
        Err(InitializeError::DltLibraryError(DltError::WrongParameter))
    ));
    assert!(matches!(
        builder.clone().context("A\0", "NUL", "app::nul").init(),
        Err(InitializeError::ConversionError(_))
    ));
    assert!(builder.init().is_ok());

    assert!(log_enabled!(Level::Info));
    assert!(!log_enabled!(Level::Debug));
    assert!(log_enabled!(target: "app::net::http", Level::Trace));
    assert!(log_enabled!(target: "other_crate", Level::Trace));
    assert!(log_enabled!(target: "app::db", Level::Error));
    assert!(!log_enabled!(target: "app::db", Level::Warn));

    // unique marker, so that messages of previous runs do not match
    let marker = format!("contexts marker {}", std::process::id());
    log::info!("{marker} default");
    log::debug!(target: "app::net::http", "{marker} net");
    log::debug!(target: "other_crate", "{marker} other");
    log::error!(target: "app::db", "{marker} db");
    log::warn!(target: "app::db", "{marker} disabled");
    log::logger().flush();

    // get data, skip the check if the daemon is not running
    if let Some(stdout) = common::dlt_receive() {
        for (context_id, level, text) in [
            ("MAIN", "info", "default"),
            ("NET-", "debug", "net"),
            ("NET-", "debug", "other"),
            ("DB--", "error", "db"),
        ] {
            let pattern = format!("TCTX {context_id} log {level} .*{marker} {text}\\]");
            assert!(
                Regex::new(&pattern).unwrap().is_match(&stdout),
                "message {text} not found in stdout"
            );
        }
        assert!(!stdout.contains(&format!("{marker} disabled")));
    }
}
