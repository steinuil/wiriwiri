use std::{
    ffi::{CStr, c_int},
    fmt,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum MpvError {
    /// The event ringbuffer is full. This means the client is choked,
    /// and can't receive any events.
    ///
    /// This can happen when too many asynchronous requests have been made,
    /// but not answered.
    ///
    /// Probably never happens in practice, unless the mpv core is frozen
    /// for some reason, and the client keeps making asynchronous requests.
    /// (Bugs in the client API implementation could also trigger this,
    /// e.g. if events become "lost".)
    EventQueueFull,

    /// Memory allocation failed.
    NoMem,

    /// The mpv core wasn't configured and initialized yet.
    Uninitialized,

    /// Generic catch-all error if a parameter is set to an invalid or unsupported value.
    ///
    /// This is set if there is no better error code.
    InvalidParameter,

    /// Trying to set an option that doesn't exist.
    OptionNotFound,

    /// Trying to set an option using an unsupported MPV_FORMAT.
    OptionFormat,

    /// Setting the option failed.
    ///
    /// Typically this happens if the provided option value could not be parsed.
    OptionError,

    /// The accessed property doesn't exist.
    PropertyNotFound,

    /// Trying to set a property using an unsupported MPV_FORMAT.
    PropertyFormat,

    /// The property exists, but is not available.
    ///
    /// This usually happens when the associated subsystem is not active,
    /// e.g. querying audio parameters while audio is disabled.
    PropertyUnavailable,

    /// Error setting or getting a property.
    PropertyError,

    /// General error when running a command with mpv_command and similar.
    Command,

    /// Generic error on loading (usually used with mpv_event_end_file.error).
    LoadingFailed,

    /// Initializing the audio output failed.
    AoInitFailed,

    /// Initializing the video output failed.
    VoInitFailed,

    /// There was no audio or video data to play.
    ///
    /// This also happens if the file was recognized, but did not contain
    /// any audio or video streams, or no streams were selected.
    NothingToPlay,

    /// When trying to load the file, the file format could not be determined,
    /// or the file was too broken to open it.
    UnknownFormat,

    /// Generic error for signaling that certain system requirements are not fulfilled.
    Unsupported,

    /// The API function which was called is a stub only.
    NotImplemented,

    /// Unspecified error.
    Generic,

    /// Unknown error code.
    Unknown(c_int),
}

impl MpvError {
    pub(crate) fn from_code(code: c_int) -> MpvError {
        match code {
            mpv_sys::MPV_ERROR_EVENT_QUEUE_FULL => Self::EventQueueFull,
            mpv_sys::MPV_ERROR_NOMEM => Self::NoMem,
            mpv_sys::MPV_ERROR_UNINITIALIZED => Self::Uninitialized,
            mpv_sys::MPV_ERROR_INVALID_PARAMETER => Self::InvalidParameter,
            mpv_sys::MPV_ERROR_OPTION_NOT_FOUND => Self::OptionNotFound,
            mpv_sys::MPV_ERROR_OPTION_FORMAT => Self::OptionFormat,
            mpv_sys::MPV_ERROR_OPTION_ERROR => Self::OptionError,
            mpv_sys::MPV_ERROR_PROPERTY_NOT_FOUND => Self::PropertyNotFound,
            mpv_sys::MPV_ERROR_PROPERTY_FORMAT => Self::PropertyFormat,
            mpv_sys::MPV_ERROR_PROPERTY_UNAVAILABLE => Self::PropertyUnavailable,
            mpv_sys::MPV_ERROR_PROPERTY_ERROR => Self::PropertyError,
            mpv_sys::MPV_ERROR_COMMAND => Self::Command,
            mpv_sys::MPV_ERROR_LOADING_FAILED => Self::LoadingFailed,
            mpv_sys::MPV_ERROR_AO_INIT_FAILED => Self::AoInitFailed,
            mpv_sys::MPV_ERROR_VO_INIT_FAILED => Self::VoInitFailed,
            mpv_sys::MPV_ERROR_NOTHING_TO_PLAY => Self::NothingToPlay,
            mpv_sys::MPV_ERROR_UNKNOWN_FORMAT => Self::UnknownFormat,
            mpv_sys::MPV_ERROR_UNSUPPORTED => Self::Unsupported,
            mpv_sys::MPV_ERROR_NOT_IMPLEMENTED => Self::NotImplemented,
            mpv_sys::MPV_ERROR_GENERIC => Self::Generic,
            other => Self::Unknown(other),
        }
    }

    fn to_code(self) -> c_int {
        match self {
            Self::EventQueueFull => mpv_sys::MPV_ERROR_EVENT_QUEUE_FULL,
            Self::NoMem => mpv_sys::MPV_ERROR_NOMEM,
            Self::Uninitialized => mpv_sys::MPV_ERROR_UNINITIALIZED,
            Self::InvalidParameter => mpv_sys::MPV_ERROR_INVALID_PARAMETER,
            Self::OptionNotFound => mpv_sys::MPV_ERROR_OPTION_NOT_FOUND,
            Self::OptionFormat => mpv_sys::MPV_ERROR_OPTION_FORMAT,
            Self::OptionError => mpv_sys::MPV_ERROR_OPTION_ERROR,
            Self::PropertyNotFound => mpv_sys::MPV_ERROR_PROPERTY_NOT_FOUND,
            Self::PropertyFormat => mpv_sys::MPV_ERROR_PROPERTY_FORMAT,
            Self::PropertyUnavailable => mpv_sys::MPV_ERROR_PROPERTY_UNAVAILABLE,
            Self::PropertyError => mpv_sys::MPV_ERROR_PROPERTY_ERROR,
            Self::Command => mpv_sys::MPV_ERROR_COMMAND,
            Self::LoadingFailed => mpv_sys::MPV_ERROR_LOADING_FAILED,
            Self::AoInitFailed => mpv_sys::MPV_ERROR_AO_INIT_FAILED,
            Self::VoInitFailed => mpv_sys::MPV_ERROR_VO_INIT_FAILED,
            Self::NothingToPlay => mpv_sys::MPV_ERROR_NOTHING_TO_PLAY,
            Self::UnknownFormat => mpv_sys::MPV_ERROR_UNKNOWN_FORMAT,
            Self::Unsupported => mpv_sys::MPV_ERROR_UNSUPPORTED,
            Self::NotImplemented => mpv_sys::MPV_ERROR_NOT_IMPLEMENTED,
            Self::Generic => mpv_sys::MPV_ERROR_GENERIC,
            Self::Unknown(other) => other,
        }
    }

    pub(crate) fn result(code: c_int) -> Result<c_int, Self> {
        if code >= 0 {
            Ok(code)
        } else {
            Err(Self::from_code(code))
        }
    }
}

impl fmt::Display for MpvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = unsafe { CStr::from_ptr(mpv_sys::mpv_error_string(self.to_code())) };
        f.write_str(&s.to_string_lossy())
    }
}

impl std::error::Error for MpvError {}
