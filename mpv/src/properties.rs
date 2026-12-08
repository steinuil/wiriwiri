use std::ffi::CString;

use crate::property::{GetProperty, SetProperty};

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

plain_property!(Pid: i64 = c"pid"; impl GetProperty);
// Speed = c"speed"
// Pitch = c"pitch"
plain_property!(AudioSpeedCorrection: f64 = c"audio-speed-correction"; impl GetProperty);
plain_property!(VideoSpeedCorrection: f64 = c"video-speed-correction"; impl GetProperty);
plain_property!(DisplaySyncActive: bool = c"display-sync-active"; impl GetProperty);
plain_property!(Filename: CString = c"filename"; impl GetProperty);
plain_property!(FilenameNoExt: CString = c"filename/no-ext"; impl GetProperty);
// plain_property!(Env: CString = c"env"; impl GetProperty);
plain_property!(StreamOpenFilename: CString = c"stream-open-filename"; impl GetProperty + SetProperty);
plain_property!(FileSize: i64 = c"file-size"; impl GetProperty);
plain_property!(Path: CString = c"path"; impl GetProperty);
plain_property!(MediaTitle: CString = c"media-title"; impl GetProperty);
plain_property!(StreamPath: CString = c"stream-path"; impl GetProperty);
plain_property!(CurrentDemuxer: CString = c"current-demuxer"; impl GetProperty);
plain_property!(FileFormat: CString = c"file-format"; impl GetProperty);
plain_property!(StreamPos: i64 = c"stream-pos"; impl GetProperty);
plain_property!(StreamEnd: i64 = c"stream-end"; impl GetProperty);
plain_property!(Duration: f64 = c"duration"; impl GetProperty);
plain_property!(Avsync: f64 = c"avsync"; impl GetProperty);
plain_property!(TotalAvsyncChange: f64 = c"total-avsync-change"; impl GetProperty);
plain_property!(MistimedFrameCount: i64 = c"mistimed-frame-count"; impl GetProperty);
plain_property!(VsyncRatio: f64 = c"vsync-ratio"; impl GetProperty);
plain_property!(DisplayWidth: i64 = c"display-width"; impl GetProperty);
plain_property!(DisplayHeight: i64 = c"display-height"; impl GetProperty);
plain_property!(DecoderFrameDropCount: i64 = c"decoder-frame-drop-count"; impl GetProperty);
plain_property!(FrameDropCount: i64 = c"frame-drop-count"; impl GetProperty);
plain_property!(VoDelayedFrameCount: i64 = c"vo-delayed-frame-count"; impl GetProperty);
plain_property!(VoPresentationDelay: f64 = c"vo-presentation-delay"; impl GetProperty);
plain_property!(PercentPos: f64 = c"percent-pos"; impl GetProperty + SetProperty);
plain_property!(TimePos: f64 = c"time-pos"; impl GetProperty + SetProperty);
plain_property!(TimeRemaining: f64 = c"time-remaining"; impl GetProperty);
plain_property!(AudioPts: f64 = c"audio-pts"; impl GetProperty);
plain_property!(PlaytimeRemaining: f64 = c"playtime-remaining"; impl GetProperty);
plain_property!(RemainingFileLoops: i64 = c"remaining-file-loops"; impl GetProperty);
plain_property!(RemainingAbLoops: i64 = c"remaining-ab-loops"; impl GetProperty);
// Chapter = c"chapter"
// Edition = c"edition"
plain_property!(CurrentEdition: i64 = c"current-edition"; impl GetProperty);
plain_property!(DiscMenuActive: bool = c"disc-menu-active"; impl GetProperty);
plain_property!(Chapters: i64 = c"chapters"; impl GetProperty);
plain_property!(Editions: i64 = c"editions"; impl GetProperty);
// Metadata = c"metadata"
// FilteredMetadata = c"filtered-metadata"
// ChapterMetadata = c"chapter-metadata"
// VfMetadata = c"vf-metadata"
// AfMetadata = c"af-metadata"
plain_property!(CoreIdle: bool = c"core-idle"; impl GetProperty);
plain_property!(EofReached: bool = c"eof-reached"; impl GetProperty);
plain_property!(Seeking: bool = c"seeking"; impl GetProperty);
plain_property!(PlaybackAbort: bool = c"playback-abort"; impl GetProperty);
plain_property!(CacheSpeed: i64 = c"cache-speed"; impl GetProperty);
plain_property!(DemuxerCacheDuration: f64 = c"demuxer-cache-duration"; impl GetProperty);
plain_property!(DemuxerCacheTime: f64 = c"demuxer-cache-time"; impl GetProperty);
plain_property!(DemuxerCacheIdle: bool = c"demuxer-cache-idle"; impl GetProperty);
plain_property!(DemuxerStartTime: f64 = c"demuxer-start-time"; impl GetProperty);
// DemuxerCacheState = c"demuxer-cache-state"
plain_property!(CacheBufferingState: i64 = c"cache-buffering-state"; impl GetProperty);
plain_property!(PausedForCache: bool = c"paused-for-cache"; impl GetProperty);
plain_property!(DemuxerViaNetwork: bool = c"demuxer-via-network"; impl GetProperty);
plain_property!(Clock: CString = c"clock"; impl GetProperty);
plain_property!(Seekable: bool = c"seekable"; impl GetProperty);
plain_property!(PartiallySeekable: bool = c"partially-seekable"; impl GetProperty);
plain_property!(DeinterlaceActive: bool = c"deinterlace-active"; impl GetProperty);
plain_property!(IdleActive: bool = c"idle-active"; impl GetProperty);
plain_property!(WindowId: i64 = c"window-id"; impl GetProperty);
plain_property!(DisplaySwapchain: i64 = c"display-swapchain"; impl GetProperty);
plain_property!(PlayerOperationMode: CString = c"player-operation-mode"; impl GetProperty);
// ChapterList = c"chapter-list"
// TrackList = c"track-list"
// CurrentTracks = c"current-tracks"
// EditionList = c"edition-list"
// Playlist = c"playlist"
plain_property!(PlaylistPath: CString = c"playlist-path"; impl GetProperty);
// PlaylistPos = c"playlist-pos"
// PlaylistPos1 = c"playlist-pos-1"
// PlaylistCurrentPos = c"playlist-current-pos"
plain_property!(PlaylistPlayingPos: i64 = c"playlist-playing-pos"; impl GetProperty);
plain_property!(MixerActive: bool = c"mixer-active"; impl GetProperty);
// Volume = c"volume"
// VolumeGain = c"volume-gain"
// AoVolume = c"ao-volume"
// AoMute = c"ao-mute"
// AudioDelay = c"audio-delay"
// AudioParams = c"audio-params"
// AudioOutParams = c"audio-out-params"
// Aid = c"aid"
// AudioDevice = c"audio-device"
// AudioDeviceList = c"audio-device-list"
plain_property!(CurrentAo: CString = c"current-ao"; impl GetProperty);
// VideoTargetParams = c"video-target-params"
// VideoOutParams = c"video-out-params"
// VideoDecParams = c"video-dec-params"
// VideoParams = c"video-params"
// VideoFrameInfo = c"video-frame-info"
plain_property!(CurrentWindowScale: f64 = c"current-window-scale"; impl GetProperty + SetProperty);
plain_property!(VoConfigured: bool = c"vo-configured"; impl GetProperty);
// VoPasses = c"vo-passes"
// PerfInfo = c"perf-info"
plain_property!(CurrentVo: CString = c"current-vo"; impl GetProperty);
plain_property!(CurrentGpuContext: CString = c"current-gpu-context"; impl GetProperty);
plain_property!(ContainerFps: f32 = c"container-fps"; impl GetProperty);
plain_property!(EstimatedVfFps: f64 = c"estimated-vf-fps"; impl GetProperty);
// VideoAspectOverride = c"video-aspect-override"
// Vid = c"vid"
plain_property!(HwdecCurrent: CString = c"hwdec-current"; impl GetProperty);
plain_property!(HwdecInterop: CString = c"hwdec-interop"; impl GetProperty);
plain_property!(EstimatedFrameCount: i64 = c"estimated-frame-count"; impl GetProperty);
plain_property!(EstimatedFrameNumber: i64 = c"estimated-frame-number"; impl GetProperty);
// OsdDimensions = c"osd-dimensions"
plain_property!(OsdSymCc: CString = c"osd-sym-cc"; impl GetProperty);
// OsdAssCc = c"osd-ass-cc"
plain_property!(TermClipCc: CString = c"term-clip-cc"; impl GetProperty);
// MousePos = c"mouse-pos"
// TouchPos = c"touch-pos"
// TabletPos = c"tablet-pos"
// DroppedFiles = c"dropped-files"
// Sid = c"sid"
// SecondarySid = c"secondary-sid"
// SubDelay = c"sub-delay"
// SecondarySubDelay = c"secondary-sub-delay"
// SubSpeed = c"sub-speed"
// SubPos = c"sub-pos"
// SecondarySubPos = c"secondary-sub-pos"
// SubAssExtradata = c"sub-ass-extradata"
// SubText = c"sub-text"
// SecondarySubText = c"secondary-sub-text"
plain_property!(SubStart: f64 = c"sub-start"; impl GetProperty);
plain_property!(SecondarySubStart: f64 = c"secondary-sub-start"; impl GetProperty);
plain_property!(SubEnd: f64 = c"sub-end"; impl GetProperty);
plain_property!(SecondarySubEnd: f64 = c"secondary-sub-end"; impl GetProperty);
// SubLines = c"sub-lines"
// SecondarySubLines = c"secondary-sub-lines"
// Vf = c"vf"
// Af = c"af"
// plain_property!(AbLoopA: f64 = c"ab-loop-a"; impl GetProperty + SetProperty);
// plain_property!(AbLoopB: f64 = c"ab-loop-b"; impl GetProperty + SetProperty);
plain_property!(VideoBitrate: i64 = c"video-bitrate"; impl GetProperty);
plain_property!(AudioBitrate: i64 = c"audio-bitrate"; impl GetProperty);
plain_property!(SubBitrate: i64 = c"sub-bitrate"; impl GetProperty);
plain_property!(Focused: bool = c"focused"; impl GetProperty);
// DisplayNames = c"display-names"
plain_property!(DisplayFps: f64 = c"display-fps"; impl GetProperty);
plain_property!(EstimatedDisplayFps: f64 = c"estimated-display-fps"; impl GetProperty);
plain_property!(VsyncJitter: f64 = c"vsync-jitter"; impl GetProperty);
plain_property!(DisplayHidpiScale: f64 = c"display-hidpi-scale"; impl GetProperty);
plain_property!(AmbientLight: f64 = c"ambient-light"; impl GetProperty);
// WorkingDirectory = c"working-directory"
plain_property!(CurrentWatchLaterDir: CString = c"current-watch-later-dir"; impl GetProperty);
// ProtocolList = c"protocol-list"
// DecoderList = c"decoder-list"
// EncoderList = c"encoder-list"
// DemuxerLavfList = c"demuxer-lavf-list"
// InputKeyList = c"input-key-list"
plain_property!(MpvVersion: CString = c"mpv-version"; impl GetProperty);
plain_property!(MpvConfiguration: CString = c"mpv-configuration"; impl GetProperty);
plain_property!(FfmpegVersion: CString = c"ffmpeg-version"; impl GetProperty);
plain_property!(LibassVersion: i64 = c"libass-version"; impl GetProperty);
plain_property!(LibplaceboVersion: CString = c"libplacebo-version"; impl GetProperty);
plain_property!(SubrandrVersion: CString = c"subrandr-version"; impl GetProperty);
plain_property!(Platform: CString = c"platform"; impl GetProperty);
// Options = c"options"
// FileLocalOptions = c"file-local-options"
// OptionInfo = c"option-info"
// PropertyList = c"property-list"
// ProfileList = c"profile-list"
// CommandList = c"command-list"
// InputBindings = c"input-bindings"
// MenuData = c"menu-data"
// DefaultMenu = c"default-menu"
// UserData = c"user-data"
// TermSize = c"term-size"
// Clipboard = c"clipboard"
plain_property!(CurrentClipboardBackend: CString = c"current-clipboard-backend"; impl GetProperty);
