use std::process::Command;
use std::thread;
use std::time::Duration;

/// Environment variable that makes the test binary act as the exiting application.
const CHILD_VAR: &str = "DLT_LOG_TEST_EXIT_CHILD";
const THREADS: usize = 4;
const RUNS: usize = 10;

/// Exits while other threads are still logging.
fn exit_while_logging() -> ! {
    assert!(dlt_log::init("TEXT", "Rust tests", "INT", "Integration tests").is_ok());
    for thread_index in 0..THREADS {
        thread::spawn(move || loop {
            log::info!("thread {thread_index} logs during exit");
            log::logger().flush();
        });
    }
    thread::sleep(Duration::from_millis(20));
    std::process::exit(0);
}

#[test]
fn log_exit_test() {
    if std::env::var_os(CHILD_VAR).is_some() {
        exit_while_logging();
    }

    // the threads only hit the critical time during exit by chance, so try several times
    for _ in 0..RUNS {
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "log_exit_test", "--nocapture"])
            .env(CHILD_VAR, "1")
            .output()
            .expect("failed to execute child process");
        let stderr = String::from_utf8_lossy(&output.stderr);

        assert!(output.status.success(), "child failed: {stderr}");
        // the DLT library prints these if it is used after its exit handler has freed its state
        for text in ["dlt_user_init_state", "process is exiting"] {
            assert!(
                !stderr.contains(text),
                "DLT library used after exit: {stderr}"
            );
        }
    }
}
