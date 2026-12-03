#![allow(clippy::needless_doctest_main)]
// Overrides the docs.rs fallback link in README.md with an intra-doc link.
//! [`InitializeError`]: crate::InitializeError
//! [`DltError`]: crate::DltError
#![doc = include_str!("../README.md")]

use log::{Level, Metadata, Record, SetLoggerError};
use std::ffi::{c_int, CStr, CString, NulError};
use std::fmt;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, PoisonError, RwLock};

/// this module includes the generated bindings for the DLT library
mod libdlt;

use libdlt::DltReturnValue;

/// Represents an error returned by the DLT library.
///
/// The variants do not depend on the version of the DLT library. Return values without a variant
/// are represented by [`DltError::Unknown`]. Later versions of this crate may add variants for
/// them, so use [`DltError::code`] to check for such a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DltError {
    /// Unspecified error (`DLT_RETURN_ERROR`).
    Error,
    /// Error of the pipe to the DLT daemon (`DLT_RETURN_PIPE_ERROR`).
    PipeError,
    /// The pipe to the DLT daemon is full (`DLT_RETURN_PIPE_FULL`).
    PipeFull,
    /// A buffer is full (`DLT_RETURN_BUFFER_FULL`).
    BufferFull,
    /// A parameter is invalid, e.g. an empty ID (`DLT_RETURN_WRONG_PARAMETER`).
    WrongParameter,
    /// The user buffer is full (`DLT_RETURN_USER_BUFFER_FULL`).
    UserBufferFull,
    /// Logging is disabled (`DLT_RETURN_LOGGING_DISABLED`).
    LoggingDisabled,
    /// Invalid file size (`DLT_RETURN_FILESZERR`).
    FileSizeError,
    /// The trace load limit is exceeded (`DLT_RETURN_LOAD_EXCEEDED`, since DLT v2.18.11).
    LoadExceeded,
    /// Any other return value, e.g. of a newer version of the DLT library.
    Unknown(i32),
}

impl DltError {
    /// Maps a return value to an error, returns `Ok` for `DLT_RETURN_OK`.
    fn check(value: DltReturnValue) -> Result<(), DltError> {
        // use numbers instead of the generated constants, as it depends on the version of the DLT
        // header which constants exist
        Err(match value.0 {
            0 => return Ok(()),
            -1 => DltError::Error,
            -2 => DltError::PipeError,
            -3 => DltError::PipeFull,
            -4 => DltError::BufferFull,
            -5 => DltError::WrongParameter,
            -6 => DltError::UserBufferFull,
            -7 => DltError::LoggingDisabled,
            -8 => DltError::FileSizeError,
            -9 => DltError::LoadExceeded,
            code => DltError::Unknown(code),
        })
    }

    /// Returns the numeric value returned by the DLT library.
    pub fn code(&self) -> i32 {
        match self {
            DltError::Error => -1,
            DltError::PipeError => -2,
            DltError::PipeFull => -3,
            DltError::BufferFull => -4,
            DltError::WrongParameter => -5,
            DltError::UserBufferFull => -6,
            DltError::LoggingDisabled => -7,
            DltError::FileSizeError => -8,
            DltError::LoadExceeded => -9,
            DltError::Unknown(code) => *code,
        }
    }
}

impl fmt::Display for DltError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            DltError::Error => "unspecified error",
            DltError::PipeError => "pipe error",
            DltError::PipeFull => "pipe is full",
            DltError::BufferFull => "buffer is full",
            DltError::WrongParameter => "wrong parameter",
            DltError::UserBufferFull => "user buffer is full",
            DltError::LoggingDisabled => "logging is disabled",
            DltError::FileSizeError => "invalid file size",
            DltError::LoadExceeded => "trace load limit is exceeded",
            DltError::Unknown(_) => "unknown error",
        };
        write!(f, "{} ({})", text, self.code())
    }
}

impl std::error::Error for DltError {}

#[derive(Debug)]
/// Represents possible errors that can occur during initialization.
#[non_exhaustive]
pub enum InitializeError {
    /// Represents an error that occurs when a null byte is found in a string
    /// where it is not allowed.
    ///
    /// This error is typically encountered when converting a Rust string to a C string.
    ConversionError(NulError),
    /// [`init`] has already been called successfully.
    ///
    /// The running logger is not affected and continues to use the IDs of the first call.
    AlreadyInitialized,
    /// Represents an error that occurs when setting the logger.
    ///
    /// This error is encountered when another logger, not set by this crate, has already been set.
    LoggerError(SetLoggerError),
    /// Represents an error returned by the DLT library.
    ///
    /// This variant encapsulates the [`DltError`],
    /// which provides detailed information about the specific error encountered
    /// during DLT operations.
    DltLibraryError(DltError),
}

impl fmt::Display for InitializeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InitializeError::ConversionError(_) => {
                write!(f, "argument contains an interior null byte")
            }
            InitializeError::AlreadyInitialized => write!(f, "DLT logger is already initialized"),
            InitializeError::LoggerError(_) => write!(f, "failed to set the logger"),
            InitializeError::DltLibraryError(err) => {
                write!(f, "DLT library returned an error: {}", err)
            }
        }
    }
}

impl std::error::Error for InitializeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            InitializeError::ConversionError(err) => Some(err),
            InitializeError::AlreadyInitialized => None,
            InitializeError::LoggerError(err) => Some(err),
            InitializeError::DltLibraryError(_) => None,
        }
    }
}

impl From<NulError> for InitializeError {
    fn from(err: NulError) -> InitializeError {
        InitializeError::ConversionError(err)
    }
}

impl From<DltError> for InitializeError {
    fn from(err: DltError) -> InitializeError {
        InitializeError::DltLibraryError(err)
    }
}

impl From<SetLoggerError> for InitializeError {
    fn from(err: SetLoggerError) -> InitializeError {
        InitializeError::LoggerError(err)
    }
}

/// Initializes the DLT logging system with the provided application and context information.
///
/// This function registers the application and context with the DLT daemon and sets up the logger
/// to send log messages to the DLT system.
///
/// # Arguments
///
/// * `app_id` - A string slice that holds the application ID.
/// * `app_description` - A string slice that holds the application description.
/// * `context_id` - A string slice that holds the context ID.
/// * `context_description` - A string slice that holds the context description.
///
/// # Errors
///
/// This function returns an `InitializeError` if there is an error during initialization. Possible
/// errors include:
///
/// * `ConversionError` - If there is a null byte in the provided strings.
/// * `AlreadyInitialized` - If a previous call of this function was successful.
/// * `LoggerError` - If there is an error setting the logger, because another logger is already set.
/// * `DltLibraryError` - If there is an error returned by the DLT library.
///
/// A failed call leaves no DLT state behind and does not affect an already running logger.
///
/// # Example
///
/// ```rust
/// fn main() {
///     let _ = dlt_log::init("APID", "Application Description", "CTID", "Context Description");
///     log::info!("This is an info message");
/// }
/// ```
pub fn init(
    app_id: &str,
    app_description: &str,
    context_id: &str,
    context_description: &str,
) -> Result<(), InitializeError> {
    // convert all strings first, so that no DLT state is created for invalid input
    let c_app_id = CString::new(app_id)?;
    let c_app_description = CString::new(app_description)?;
    let c_context_id = CString::new(context_id)?;
    let c_context_description = CString::new(context_description)?;

    // serialize initialization, so that concurrent calls cannot interleave their DLT
    // registrations; a panic cannot leave the flag in an inconsistent state, so ignore poisoning
    let mut initialized = INITIALIZED.lock().unwrap_or_else(PoisonError::into_inner);
    if *initialized {
        // registering again would replace the application of the running logger, so fail before
        // any DLT call
        return Err(InitializeError::AlreadyInitialized);
    }

    // register application
    DltError::check(unsafe {
        libdlt::dlt_register_app(c_app_id.as_ptr(), c_app_description.as_ptr())
    })?;

    // create logger
    let ctx: Box<libdlt::DltContext> = Box::default();
    let ctx = Box::into_raw(ctx);

    // register context
    if let Err(err) = DltError::check(unsafe {
        libdlt::dlt_register_context(ctx, c_context_id.as_ptr(), c_context_description.as_ptr())
    }) {
        // context is not registered, so DLT does not use it and it can be freed
        drop(unsafe { Box::from_raw(ctx) });
        let _ = unsafe { libdlt::dlt_unregister_app() };
        return Err(err.into());
    }

    // Stop using DLT before its exit handler frees its state. Exit handlers run in reverse order of
    // their registration, and DLT has registered its handler in `dlt_register_app`.
    DLT_GATE.set_owner(std::process::id());
    let _ = unsafe { atexit(close_gate_at_exit) };
    // only fails if out of memory, logging still works in this case

    // set global logger; fails if another logger is already set
    if let Err(err) = log::set_boxed_logger(Box::new(DltLogger { ctx })) {
        // undo the registration, so that no DLT state is left behind
        let _ = unsafe { libdlt::dlt_unregister_context(ctx) };
        drop(unsafe { Box::from_raw(ctx) });
        let _ = unsafe { libdlt::dlt_unregister_app() };
        return Err(err.into());
    }
    *initialized = true;

    // set max level; DLT system takes care on filtering
    log::set_max_level(log::STATIC_MAX_LEVEL);

    Ok(())
}

/// Whether [`init`] has set the global logger. The mutex also serializes calls to [`init`].
static INITIALIZED: Mutex<bool> = Mutex::new(false);

/// Guards the calls to the DLT library of the running logger.
static DLT_GATE: Gate = Gate::new();

extern "C" {
    /// `atexit` of the C standard library, which is always linked as the DLT library needs it.
    fn atexit(callback: extern "C" fn()) -> c_int;
}

/// Exit handler, waits for running calls to the DLT library and prevents further ones.
extern "C" fn close_gate_at_exit() {
    DLT_GATE.close(std::process::id());
}

/// Allows concurrent calls until it is closed.
///
/// The DLT library frees its state in an exit handler, while other threads may still be logging. It
/// is not safe to use it during or after that, as this accesses freed memory.
struct Gate {
    closed: RwLock<bool>,
    /// ID of the process that may close the gate.
    owner: AtomicU32,
}

impl Gate {
    const fn new() -> Gate {
        Gate {
            closed: RwLock::new(false),
            owner: AtomicU32::new(0),
        }
    }

    fn set_owner(&self, pid: u32) {
        self.owner.store(pid, Ordering::Relaxed);
    }

    /// Calls `f`, unless the gate is closed.
    ///
    /// `f` must not call code of the user, as logging or exiting in there could deadlock.
    fn pass(&self, f: impl FnOnce()) {
        let closed = self.closed.read().unwrap_or_else(PoisonError::into_inner);
        if !*closed {
            f();
        }
    }

    /// Waits for running calls and prevents further ones, if `pid` is the owner.
    ///
    /// A forked child inherits the exit handler, but not the threads that may hold the lock, so it
    /// could wait forever. The DLT library does not free its state in a forked child either.
    fn close(&self, pid: u32) {
        if pid == self.owner.load(Ordering::Relaxed) {
            *self.closed.write().unwrap_or_else(PoisonError::into_inner) = true;
        }
    }
}

struct DltLogger {
    ctx: *mut libdlt::DltContext,
}

// The `DltLogger` struct is marked as `Send` and `Sync` because the underlying DLT library is
// thread-safe, see https://github.com/COVESA/dlt-daemon/blob/master/doc/dlt_design_specification.md.
unsafe impl Send for DltLogger {}
unsafe impl Sync for DltLogger {}

impl log::Log for DltLogger {
    fn enabled(&self, _metadata: &Metadata) -> bool {
        // will be handled inside DLT
        true
    }

    fn log(&self, record: &Record) {
        let level = match record.level() {
            Level::Error => libdlt::DltLogLevelType::DLT_LOG_ERROR,
            Level::Warn => libdlt::DltLogLevelType::DLT_LOG_WARN,
            Level::Info => libdlt::DltLogLevelType::DLT_LOG_INFO,
            Level::Debug => libdlt::DltLogLevelType::DLT_LOG_DEBUG,
            Level::Trace => libdlt::DltLogLevelType::DLT_LOG_VERBOSE,
        };

        // the message is only formatted if DLT has enabled the level
        if let Some(message) = DltMessage::start(self.ctx, level) {
            message.send(&to_c_string(format_message(record)));
        }
    }

    fn flush(&self) {
        // Messages are sent to the daemon immediately, only those that could not be sent are
        // buffered. Try once to send them, as waiting for the daemon could block forever.
        DLT_GATE.pass(|| {
            let _dlt_return_value = unsafe { libdlt::dlt_user_log_resend_buffer() };
            // not much we can do here in case of error, the messages stay in the buffer
        });
    }
}

/// A message that has been started, but not sent yet.
struct DltMessage {
    data: libdlt::DltContextData,
}

impl DltMessage {
    /// Starts a message, returns `None` if the level is disabled or in case of an error.
    ///
    /// `ctx` must be null or a registered context.
    fn start(ctx: *mut libdlt::DltContext, level: libdlt::DltLogLevelType) -> Option<DltMessage> {
        let mut message = DltMessage {
            data: libdlt::DltContextData::default(),
        };
        let mut started = false;
        DLT_GATE.pass(|| {
            let value = unsafe { libdlt::dlt_user_log_write_start(ctx, &mut message.data, level) };
            started = value == DltReturnValue::DLT_RETURN_TRUE;
        });
        started.then_some(message)
    }

    /// Sends the message with the given text.
    fn send(mut self, text: &CStr) {
        DLT_GATE.pass(|| {
            // text that is too long is truncated and reported as error, so send it in any case
            let _dlt_return_value =
                unsafe { libdlt::dlt_user_log_write_utf8_string(&mut self.data, text.as_ptr()) };
            let _dlt_return_value = unsafe { libdlt::dlt_user_log_write_finish(&mut self.data) };
            // not much we can do here in case of error
        });
    }
}

impl Drop for DltMessage {
    /// Frees the buffer of a message that has not been sent, because formatting it has panicked.
    fn drop(&mut self) {
        if !self.data.buffer.is_null() {
            // without handle, the message is not sent, only the buffer is freed
            self.data.handle = null_mut();
            DLT_GATE.pass(|| {
                let _dlt_return_value =
                    unsafe { libdlt::dlt_user_log_write_finish(&mut self.data) };
            });
        }
    }
}

/// Formats a log record as `[file:line] message`, with the file name stripped of its path.
fn format_message(record: &Record) -> String {
    // use `file()` instead of `file_static()`, as records created at runtime, e.g. by log
    // bridges, only provide a non-static file name
    format!(
        "[{}:{}] {}",
        record.file().unwrap_or("?").rsplit('/').next().unwrap(),
        record.line().unwrap_or(0),
        record.args()
    )
}

/// Converts a message to a C string, escaping interior NUL bytes as `\0`.
///
/// Escaping instead of dropping the message ensures that data containing NUL bytes cannot
/// suppress a log message. The buffer of `text` is reused, so the common case without NUL bytes
/// does not copy the message.
fn to_c_string(mut text: String) -> CString {
    if text.contains('\0') {
        text = text.replace('\0', "\\0");
    }
    CString::new(text).expect("NUL bytes have been escaped")
}

#[cfg(test)]
mod tests {
    use log::Log;
    use std::cell::Cell;

    use super::*;

    #[test]
    fn test_dlt_error() {
        assert_eq!(DltError::check(DltReturnValue::DLT_RETURN_OK), Ok(()));

        for (value, expected, text) in [
            (-1, DltError::Error, "unspecified error (-1)"),
            (-2, DltError::PipeError, "pipe error (-2)"),
            (-3, DltError::PipeFull, "pipe is full (-3)"),
            (-4, DltError::BufferFull, "buffer is full (-4)"),
            (-5, DltError::WrongParameter, "wrong parameter (-5)"),
            (-6, DltError::UserBufferFull, "user buffer is full (-6)"),
            (-7, DltError::LoggingDisabled, "logging is disabled (-7)"),
            (-8, DltError::FileSizeError, "invalid file size (-8)"),
            (
                -9,
                DltError::LoadExceeded,
                "trace load limit is exceeded (-9)",
            ),
            // not defined in the header
            (-1000, DltError::Unknown(-1000), "unknown error (-1000)"),
            // defined, but neither success nor an error
            (1, DltError::Unknown(1), "unknown error (1)"),
        ] {
            let err = DltError::check(DltReturnValue(value)).unwrap_err();
            assert_eq!(err, expected);
            assert_eq!(err.code(), value);
            assert_eq!(err.to_string(), text);
        }
    }

    #[test]
    fn test_dlt_error_matches_header() {
        for (value, expected) in [
            (DltReturnValue::DLT_RETURN_ERROR, DltError::Error),
            (
                DltReturnValue::DLT_RETURN_WRONG_PARAMETER,
                DltError::WrongParameter,
            ),
        ] {
            assert_eq!(DltError::check(value), Err(expected));
        }
    }

    #[test]
    fn test_gate() {
        let gate = Gate::new();
        gate.set_owner(1);
        let calls = Cell::new(0);
        let pass = || gate.pass(|| calls.set(calls.get() + 1));

        pass();
        assert_eq!(calls.get(), 1);

        // a forked child does not close the gate
        gate.close(2);
        pass();
        assert_eq!(calls.get(), 2);

        gate.close(1);
        pass();
        assert_eq!(calls.get(), 2);
    }

    #[test]
    fn test_to_c_string_without_nul() {
        // spare capacity for the terminating NUL byte avoids a reallocation
        let mut text = String::with_capacity(13);
        text.push_str("no NUL bytes");
        let ptr = text.as_ptr();
        let c_text = to_c_string(text);
        assert_eq!(c_text.to_bytes(), b"no NUL bytes");
        // buffer is reused
        assert_eq!(c_text.as_ptr().cast::<u8>(), ptr);
    }

    #[test]
    fn test_to_c_string_with_nul() {
        let c_text = to_c_string(String::from("a\0b\0"));
        assert_eq!(c_text.to_bytes(), br"a\0b\0");
    }

    #[test]
    fn test_enabled() {
        let logger = DltLogger { ctx: null_mut() };

        // always needs be enabled as this is handled by DLT
        let metadata = Metadata::builder().level(Level::max()).build();
        assert!(logger.enabled(&metadata));
    }

    #[test]
    fn test_log() {
        let logger = DltLogger { ctx: null_mut() };

        let record = Record::builder()
            .args(format_args!("Test log message"))
            .level(Level::Info)
            .file(Some("test_file.rs"))
            .line(Some(42))
            .build();

        // just ensure that log does not panic
        logger.log(&record);
    }

    #[test]
    fn test_log_empty_values() {
        let logger = DltLogger { ctx: null_mut() };

        let record = Record::builder()
            .args(format_args!(""))
            .level(Level::Info)
            .file(None)
            .line(None)
            .build();

        // just ensure that log does not panic
        logger.log(&record);
    }

    #[test]
    fn test_log_paths() {
        let logger = DltLogger { ctx: null_mut() };

        let record = Record::builder()
            .args(format_args!(""))
            .level(Level::Info)
            .file(Some("/my/test/path"))
            .line(None)
            .build();

        // just ensure that log does not panic
        logger.log(&record);
    }

    #[test]
    fn test_log_paths_2() {
        let logger = DltLogger { ctx: null_mut() };

        let record = Record::builder()
            .args(format_args!(""))
            .level(Level::Info)
            .file(Some("path/"))
            .line(None)
            .build();

        // just ensure that log does not panic
        logger.log(&record);
    }

    #[test]
    fn test_log_paths_3() {
        let logger = DltLogger { ctx: null_mut() };

        let record = Record::builder()
            .args(format_args!(""))
            .level(Level::Info)
            .file(Some("/"))
            .line(None)
            .build();

        // just ensure that log does not panic
        logger.log(&record);
    }

    #[test]
    fn test_format_message_static_file() {
        let record = Record::builder()
            .args(format_args!("message"))
            .file_static(Some("src/static.rs"))
            .line(Some(42))
            .build();

        assert_eq!(format_message(&record), "[static.rs:42] message");
    }

    #[test]
    fn test_format_message_non_static_file() {
        // file name only known at runtime, as provided by log bridges
        let file = String::from("src/dynamic.rs");
        let record = Record::builder()
            .args(format_args!("message"))
            .file(Some(&file))
            .line(Some(7))
            .build();

        assert_eq!(format_message(&record), "[dynamic.rs:7] message");
    }

    #[test]
    fn test_format_message_empty_values() {
        let record = Record::builder()
            .args(format_args!("message"))
            .file(None)
            .line(None)
            .build();

        assert_eq!(format_message(&record), "[?:0] message");
    }

    #[test]
    fn test_format_message_paths() {
        for (file, expected) in [("/my/test/path", "path"), ("path/", ""), ("/", "")] {
            let record = Record::builder()
                .args(format_args!("message"))
                .file(Some(file))
                .line(Some(1))
                .build();

            assert_eq!(format_message(&record), format!("[{}:1] message", expected));
        }
    }
}
