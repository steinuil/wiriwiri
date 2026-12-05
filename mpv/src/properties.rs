use std::{ffi::CString, path::PathBuf};

use crate::property::GetProperty;

macro_rules! plain_property {
    ($t:ident: Self = $name:expr; impl $trait:ident $(+ $trait2:ident)*) => {
        impl crate::property::PlainProperty for $t {
            type Value = Self;

            const NAME: &'static ::std::ffi::CStr = $name;
        }

        impl $trait for $t {}

        $(
            impl $trait2 for $t {}
        )*
    };

    ($t:ident: $value:ty = $name:expr; impl $trait:ident $(+ $trait2:ident)*) => {
        pub struct $t;

        impl crate::property::PlainProperty for $t {
            type Value = $value;

            const NAME: &'static ::std::ffi::CStr = $name;
        }

        impl $trait for $t {}

        $(
            impl $trait2 for $t {}
        )*
    }
}

plain_property!(Duration: String = c"duration"; impl GetProperty);

plain_property!(DurationFull: String = c"duration/full"; impl GetProperty);

plain_property!(AudioSpeedCorrection: f64 = c"audio-speed-correction"; impl GetProperty);
plain_property!(VideoSpeedCorrection: f64 = c"video-speed-correction"; impl GetProperty);

plain_property!(DisplaySyncActive: bool = c"display-sync-active"; impl GetProperty);

plain_property!(Filename: CString = c"filename"; impl GetProperty);
plain_property!(FilenameNoExt: CString = c"filename/no-ext"; impl GetProperty);
plain_property!(Path: CString = c"path"; impl GetProperty);
plain_property!(StreamOpenFilename: CString = c"stream-open-filename"; impl GetProperty);
plain_property!(MediaTitle: CString = c"media-title"; impl GetProperty);
plain_property!(FileSize: i64 = c"file-size"; impl GetProperty);
plain_property!(FileFormat: String = c"file-format"; impl GetProperty);

plain_property!(EstimatedFrameCount: i64 = c"estimated-frame-count"; impl GetProperty);
plain_property!(EstimatedFrameNumber: i64 = c"estimated-frame-number"; impl GetProperty);

plain_property!(Pid: i64 = c"pid"; impl GetProperty);
