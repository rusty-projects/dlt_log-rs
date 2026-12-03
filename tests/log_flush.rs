mod common;

use dlt_log::init;
use regex::Regex;

#[test]
fn log_flush_test() {
    assert!(init("TEST", "Rust tests", "INT", "Integration tests").is_ok());

    // unique marker, so that messages of previous runs do not match
    let marker = format!("flush marker {}", std::process::id());
    log::info!("{}", marker);
    // nothing is buffered if the daemon is running, so this must neither block nor repeat messages;
    // without daemon, it must return although the message cannot be sent
    log::logger().flush();

    // get data, skip the check if the daemon is not running
    if let Some(stdout) = common::dlt_receive() {
        let pattern = format!(r"TEST INT.*info.*{}\]", regex::escape(&marker));
        assert_eq!(Regex::new(&pattern).unwrap().find_iter(&stdout).count(), 1);
    }
}
