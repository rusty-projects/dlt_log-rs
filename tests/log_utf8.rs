mod common;

use dlt_log::init;
use regex::Regex;

#[test]
fn log_utf8_test() {
    assert!(init("TEST", "Rust tests", "UTF8", "Integration tests").is_ok());

    // unique marker, so that messages of previous runs do not match
    let marker = format!("utf8 marker {}", std::process::id());
    log::info!("{} short grüße €", marker);
    // too long messages with characters of 3 and 4 bytes, shifted so that the limit of DLT is at
    // each position within a character
    for character in ["€", "🦀"] {
        for shift in 0..character.len() {
            log::info!(
                "{} long {}{}",
                marker,
                "a".repeat(shift),
                character.repeat(1000)
            );
        }
    }

    // get data, skip the check if the daemon is not running
    if let Some(stdout) = common::dlt_receive() {
        assert!(stdout.contains(&format!("{marker} short grüße €]")));

        // truncated between characters; invalid UTF-8 would be shown as replacement character
        let pattern = format!(
            r"{} long a*(€+|🦀+)\.\.\. <<Message truncated, too long>>",
            regex::escape(&marker)
        );
        assert_eq!(Regex::new(&pattern).unwrap().find_iter(&stdout).count(), 7);
    }
}
