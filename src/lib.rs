#![allow(clippy::needless_doctest_main)]
// Overrides the docs.rs fallback link in README.md with an intra-doc link.
//! [`InitializeError`]: crate::InitializeError
//! [`DltError`]: crate::DltError
//! [`Builder`]: crate::Builder
//! [`Prefix::Target`]: crate::Prefix::Target
//! [`Prefix::None`]: crate::Prefix::None
#![doc = include_str!("../README.md")]

use log::{Level, Metadata, Record, SetLoggerError};
use std::ffi::{CStr, CString, NulError};
use std::fmt;
use std::sync::{Mutex, PoisonError};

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
/// to send log messages to the DLT system. Use [`Builder`] to register several contexts.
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
    Builder::new(app_id, app_description, context_id, context_description).init()
}

/// Prefix added to each message, see [`Builder::prefix`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Prefix {
    /// File name without path and line number: `[file.rs:42] message`.
    #[default]
    FileLine,
    /// The `log` target, which is the module path by default: `[my_app::net] message`.
    Target,
    /// No prefix, only the message.
    None,
}

/// Initializes the DLT logging system with several contexts or other options.
///
/// DLT contexts have their own log level, which can be changed at runtime. [`Builder::context`]
/// assigns the messages of a `log` target, which is the module path by default, to a context. All
/// other messages use the default context.
///
/// # Example
///
/// ```rust
/// fn main() {
///     let _ = dlt_log::Builder::new("APID", "Application Description", "MAIN", "Default context")
///         .context("NET", "Network", "my_app::net")
///         .context("DB", "Database", "my_app::db")
///         .init();
///     log::info!("This is an info message of context MAIN");
///     log::info!(target: "my_app::net::http", "This is an info message of context NET");
/// }
/// ```
#[derive(Debug, Clone)]
#[must_use = "the logger is only set by calling `init`"]
pub struct Builder {
    app_id: String,
    app_description: String,
    /// IDs and descriptions, the first one is the default context.
    contexts: Vec<(String, String)>,
    /// Targets and the index of their context.
    targets: Vec<(String, usize)>,
    prefix: Prefix,
}

impl Builder {
    /// Creates a builder with the application and the default context, see [`init`](crate::init())
    /// for the arguments.
    pub fn new(
        app_id: &str,
        app_description: &str,
        context_id: &str,
        context_description: &str,
    ) -> Builder {
        Builder {
            app_id: app_id.to_owned(),
            app_description: app_description.to_owned(),
            contexts: vec![(context_id.to_owned(), context_description.to_owned())],
            targets: Vec::new(),
            prefix: Prefix::default(),
        }
    }

    /// Uses a context for all messages with the given `log` target and the targets below it.
    ///
    /// For example, `my_app::net` also applies to `my_app::net::http`, but not to
    /// `my_app::network`. If several targets match, the longest one is used.
    ///
    /// To use a context for several targets, call this function for each of them with the same
    /// ID. The description of the first call is used. Note that the DLT protocol version 1 only
    /// supports IDs with up to 4 characters, longer ones are truncated.
    pub fn context(mut self, id: &str, description: &str, target: &str) -> Builder {
        let known = self
            .contexts
            .iter()
            .position(|(known_id, _)| known_id == id);
        let index = known.unwrap_or(self.contexts.len());
        if known.is_none() {
            self.contexts.push((id.to_owned(), description.to_owned()));
        }
        self.targets.push((target.to_owned(), index));
        self
    }

    /// Sets the prefix added to each message, [`Prefix::FileLine`] by default.
    pub fn prefix(mut self, prefix: Prefix) -> Builder {
        self.prefix = prefix;
        self
    }

    /// Registers the application and all contexts with the DLT daemon and sets up the logger.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`init`](crate::init()). A failed call leaves no DLT state behind
    /// and does not affect an already running logger.
    pub fn init(self) -> Result<(), InitializeError> {
        // convert all strings first, so that no DLT state is created for invalid input
        let app_id = CString::new(self.app_id)?;
        let app_description = CString::new(self.app_description)?;
        let contexts = self
            .contexts
            .into_iter()
            .map(|(id, description)| Ok((CString::new(id)?, CString::new(description)?)))
            .collect::<Result<Vec<_>, NulError>>()?;

        // serialize initialization, so that concurrent calls cannot interleave their DLT
        // registrations; a panic cannot leave the flag in an inconsistent state, so ignore
        // poisoning
        let mut initialized = INITIALIZED.lock().unwrap_or_else(PoisonError::into_inner);
        if *initialized {
            // registering again would replace the application of the running logger, so fail
            // before any DLT call
            return Err(InitializeError::AlreadyInitialized);
        }

        // in case of an error, dropping the application and the contexts undoes the registration
        let app = App::register(&app_id, &app_description)?;
        let contexts = contexts
            .iter()
            .map(|(id, description)| Context::register(id, description))
            .collect::<Result<Vec<_>, DltError>>()?;

        // set global logger; fails and drops the logger if another logger is already set
        log::set_boxed_logger(Box::new(DltLogger {
            contexts,
            targets: self.targets,
            prefix: self.prefix,
            _app: app,
        }))?;
        *initialized = true;

        // set max level; the DLT log level can change at runtime, so the logger checks it on each
        // call
        log::set_max_level(log::STATIC_MAX_LEVEL);

        Ok(())
    }
}

/// Whether [`Builder::init`] has set the global logger. The mutex also serializes calls to it.
static INITIALIZED: Mutex<bool> = Mutex::new(false);

/// Application registered with DLT, unregistered on drop.
struct App;

impl App {
    fn register(id: &CStr, description: &CStr) -> Result<App, DltError> {
        DltError::check(unsafe { libdlt::dlt_register_app(id.as_ptr(), description.as_ptr()) })?;
        Ok(App)
    }
}

impl Drop for App {
    fn drop(&mut self) {
        let _ = unsafe { libdlt::dlt_unregister_app() };
    }
}

/// Context registered with DLT, unregistered and freed on drop.
struct Context(*mut libdlt::DltContext);

// The `Context` struct is marked as `Send` and `Sync` because the underlying DLT library is
// thread-safe, see https://github.com/COVESA/dlt-daemon/blob/master/doc/dlt_design_specification.md.
unsafe impl Send for Context {}
unsafe impl Sync for Context {}

impl Context {
    fn register(id: &CStr, description: &CStr) -> Result<Context, DltError> {
        let ctx: Box<libdlt::DltContext> = Box::default();
        let ctx = Box::into_raw(ctx);
        let result = DltError::check(unsafe {
            libdlt::dlt_register_context(ctx, id.as_ptr(), description.as_ptr())
        });
        if let Err(err) = result {
            // context is not registered, so DLT does not use it and it can be freed
            drop(unsafe { Box::from_raw(ctx) });
            return Err(err);
        }
        Ok(Context(ctx))
    }

    /// Returns whether DLT currently logs messages of `level` for this context.
    fn is_level_enabled(&self, level: libdlt::DltLogLevelType) -> bool {
        let dlt_return_value = unsafe { libdlt::dlt_user_is_logLevel_enabled(self.0, level) };
        dlt_return_value == DltReturnValue::DLT_RETURN_TRUE
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        let _ = unsafe { libdlt::dlt_unregister_context(self.0) };
        drop(unsafe { Box::from_raw(self.0) });
    }
}

struct DltLogger {
    /// The first one is the default context.
    contexts: Vec<Context>,
    /// Targets and the index of their context.
    targets: Vec<(String, usize)>,
    prefix: Prefix,
    /// Declared last, as fields are dropped in order and contexts have to be unregistered first.
    _app: App,
}

impl DltLogger {
    /// Returns the context for messages with the given `log` target.
    fn context(&self, target: &str) -> &Context {
        &self.contexts[context_index(&self.targets, target)]
    }
}

/// Returns the context index of the longest entry matching `target`, 0 if there is none.
fn context_index(targets: &[(String, usize)], target: &str) -> usize {
    targets
        .iter()
        .filter(|(prefix, _)| {
            target
                .strip_prefix(prefix.as_str())
                .is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
        })
        .max_by_key(|(prefix, _)| prefix.len())
        .map_or(0, |(_, index)| *index)
}

/// Converts a `log` level to the corresponding DLT log level.
fn dlt_level(level: Level) -> libdlt::DltLogLevelType {
    match level {
        Level::Error => libdlt::DltLogLevelType::DLT_LOG_ERROR,
        Level::Warn => libdlt::DltLogLevelType::DLT_LOG_WARN,
        Level::Info => libdlt::DltLogLevelType::DLT_LOG_INFO,
        Level::Debug => libdlt::DltLogLevelType::DLT_LOG_DEBUG,
        Level::Trace => libdlt::DltLogLevelType::DLT_LOG_VERBOSE,
    }
}

impl log::Log for DltLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        self.context(metadata.target())
            .is_level_enabled(dlt_level(metadata.level()))
    }

    fn log(&self, record: &Record) {
        let context = self.context(record.target());
        let level = dlt_level(record.level());
        // skip formatting of messages that DLT would drop
        if !context.is_level_enabled(level) {
            return;
        }

        let c_text = to_c_string(format_message(record, self.prefix));

        let _dlt_return_value =
            unsafe { libdlt::dlt_log_string(context.0, level, c_text.as_ptr()) };
        // not much we can do here in case of error
    }

    fn flush(&self) {}
}

/// Formats a log record as message with the given prefix.
fn format_message(record: &Record, prefix: Prefix) -> String {
    match prefix {
        // use `file()` instead of `file_static()`, as records created at runtime, e.g. by log
        // bridges, only provide a non-static file name
        Prefix::FileLine => format!(
            "[{}:{}] {}",
            record.file().unwrap_or("?").rsplit('/').next().unwrap(),
            record.line().unwrap_or(0),
            record.args()
        ),
        Prefix::Target => format!("[{}] {}", record.target(), record.args()),
        Prefix::None => record.args().to_string(),
    }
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
    fn test_context_index() {
        let targets = [("app::net", 1), ("app::net::http", 2), ("app::db", 1)]
            .map(|(target, index)| (target.to_owned(), index));

        for (target, expected) in [
            ("app::net", 1),
            ("app::net::tcp", 1),
            // longest match, independent of the order
            ("app::net::http", 2),
            ("app::net::http::client", 2),
            // several targets with the same context
            ("app::db", 1),
            // default context
            ("app", 0),
            ("app::network", 0),
            ("other::app::net", 0),
            ("", 0),
        ] {
            assert_eq!(context_index(&targets, target), expected, "{target}");
        }
    }

    #[test]
    fn test_format_message_prefix() {
        let record = Record::builder()
            .args(format_args!("message"))
            .target("app::net")
            .file(Some("src/net/mod.rs"))
            .line(Some(42))
            .build();

        for (prefix, expected) in [
            (Prefix::default(), "[mod.rs:42] message"),
            (Prefix::FileLine, "[mod.rs:42] message"),
            (Prefix::Target, "[app::net] message"),
            (Prefix::None, "message"),
        ] {
            assert_eq!(format_message(&record, prefix), expected);
        }
    }

    #[test]
    fn test_format_message_static_file() {
        let record = Record::builder()
            .args(format_args!("message"))
            .file_static(Some("src/static.rs"))
            .line(Some(42))
            .build();

        assert_eq!(
            format_message(&record, Prefix::FileLine),
            "[static.rs:42] message"
        );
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

        assert_eq!(
            format_message(&record, Prefix::FileLine),
            "[dynamic.rs:7] message"
        );
    }

    #[test]
    fn test_format_message_empty_values() {
        let record = Record::builder()
            .args(format_args!("message"))
            .file(None)
            .line(None)
            .build();

        assert_eq!(format_message(&record, Prefix::FileLine), "[?:0] message");
    }

    #[test]
    fn test_format_message_paths() {
        for (file, expected) in [("/my/test/path", "path"), ("path/", ""), ("/", "")] {
            let record = Record::builder()
                .args(format_args!("message"))
                .file(Some(file))
                .line(Some(1))
                .build();

            assert_eq!(
                format_message(&record, Prefix::FileLine),
                format!("[{}:1] message", expected)
            );
        }
    }
}
