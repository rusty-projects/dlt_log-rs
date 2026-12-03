use dlt_log::{init, DltError, InitializeError};

#[test]
fn init_empty_parameters() {
    assert!(matches!(
        init("", "Rust tests", "INT", "Integration tests"),
        Err(InitializeError::DltLibraryError(DltError::WrongParameter))
    ));
    assert!(matches!(
        init("TEST", "Rust tests", "", "Integration tests"),
        Err(InitializeError::DltLibraryError(DltError::WrongParameter))
    ));
    // empty description is ok
    assert!(init("TEST", "", "INT", "Integration tests").is_ok());
}
