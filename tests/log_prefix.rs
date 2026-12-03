mod common;

use dlt_log::{Builder, Prefix};
use regex::Regex;

#[test]
fn log_prefix_test() {
    assert!(
        Builder::new("TEST", "Rust tests", "INT", "Integration tests")
            .prefix(Prefix::Target)
            .init()
            .is_ok()
    );

    // unique marker, so that messages of previous runs do not match
    let marker = format!("prefix marker {}", std::process::id());
    log::info!("{marker} default target");
    log::info!(target: "app::net", "{marker} custom target");

    // get data, skip the check if the daemon is not running
    if let Some(stdout) = common::dlt_receive() {
        for (target, text) in [
            ("log_prefix", "default target"),
            ("app::net", "custom target"),
        ] {
            let pattern = format!(r"\[\[{target}\] {marker} {text}\]");
            assert!(
                Regex::new(&pattern).unwrap().is_match(&stdout),
                "message with {text} not found in stdout"
            );
        }
    }
}
