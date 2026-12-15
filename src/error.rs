use thiserror::Error;

/// Domain errors for ADB, scrcpy, and filesystem operations.
#[derive(Debug, Error)]
pub enum DroidXisError {
    #[error("failed to execute `{cmd}`: {source}")]
    CommandIo {
        cmd: &'static str,
        #[source]
        source: std::io::Error,
    },

    #[error("`{cmd}` failed: {detail}")]
    CommandFailed { cmd: &'static str, detail: String },

    #[error("screen capture unavailable (screen off or FLAG_SECURE active)")]
    ScreenCaptureBlocked,

    #[error("failed to write file `{path}`: {source}")]
    FileWrite {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("invalid URL or target: {0}")]
    InvalidInput(String),
}
