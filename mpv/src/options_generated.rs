use std::ffi::{CStr, CString};

use serde::{Deserialize, Serialize};

use crate::property::{Color, DefaultOr, GetProperty, PlainProperty, SetProperty};

pub struct Include;

impl PlainProperty for Include {
    type Value = CString;

    const NAME: &CStr = c"include";
}

impl SetProperty for Include {}

pub struct Profile;

impl PlainProperty for Profile {
    type Value = Vec<CString>;

    const NAME: &CStr = c"profile";
}

impl SetProperty for Profile {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayerOperationMode {
    #[serde(rename = "cplayer")]
    Cplayer,
    #[serde(rename = "pseudo-gui")]
    PseudoGui,
}

impl PlainProperty for PlayerOperationMode {
    type Value = Self;

    const NAME: &CStr = c"player-operation-mode";
}

impl GetProperty for PlayerOperationMode {}

pub struct Shuffle;

impl PlainProperty for Shuffle {
    type Value = bool;

    const NAME: &CStr = c"shuffle";
}

impl GetProperty for Shuffle {}

impl SetProperty for Shuffle {}

pub struct Quiet;

impl PlainProperty for Quiet {
    type Value = bool;

    const NAME: &CStr = c"quiet";
}

impl GetProperty for Quiet {}

impl SetProperty for Quiet {}

pub struct ReallyQuiet;

impl PlainProperty for ReallyQuiet {
    type Value = bool;

    const NAME: &CStr = c"really-quiet";
}

impl GetProperty for ReallyQuiet {}

impl SetProperty for ReallyQuiet {}

pub struct Terminal;

impl PlainProperty for Terminal {
    type Value = bool;

    const NAME: &CStr = c"terminal";
}

impl GetProperty for Terminal {}

impl SetProperty for Terminal {}

pub struct MsgLevel;

impl PlainProperty for MsgLevel {
    // type: Output verbosity levels
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"msg-level";
}

impl GetProperty for MsgLevel {}

impl SetProperty for MsgLevel {}

pub struct DumpStats;

impl PlainProperty for DumpStats {
    type Value = CString;

    const NAME: &CStr = c"dump-stats";
}

impl GetProperty for DumpStats {}

impl SetProperty for DumpStats {}

pub struct MsgColor;

impl PlainProperty for MsgColor {
    type Value = bool;

    const NAME: &CStr = c"msg-color";
}

impl GetProperty for MsgColor {}

impl SetProperty for MsgColor {}

pub struct LogFile;

impl PlainProperty for LogFile {
    type Value = CString;

    const NAME: &CStr = c"log-file";
}

impl GetProperty for LogFile {}

impl SetProperty for LogFile {}

pub struct MsgModule;

impl PlainProperty for MsgModule {
    type Value = bool;

    const NAME: &CStr = c"msg-module";
}

impl GetProperty for MsgModule {}

impl SetProperty for MsgModule {}

pub struct MsgTime;

impl PlainProperty for MsgTime {
    type Value = bool;

    const NAME: &CStr = c"msg-time";
}

impl GetProperty for MsgTime {}

impl SetProperty for MsgTime {}

pub struct MediaControls;

impl PlainProperty for MediaControls {
    type Value = bool;

    const NAME: &CStr = c"media-controls";
}

impl GetProperty for MediaControls {}

impl SetProperty for MediaControls {}

pub struct Config;

impl PlainProperty for Config {
    type Value = bool;

    const NAME: &CStr = c"config";
}

impl GetProperty for Config {}

impl SetProperty for Config {}

pub struct ConfigDir;

impl PlainProperty for ConfigDir {
    type Value = CString;

    const NAME: &CStr = c"config-dir";
}

impl GetProperty for ConfigDir {}

impl SetProperty for ConfigDir {}

pub struct ResetOnNextFile;

impl PlainProperty for ResetOnNextFile {
    type Value = Vec<CString>;

    const NAME: &CStr = c"reset-on-next-file";
}

impl GetProperty for ResetOnNextFile {}

impl SetProperty for ResetOnNextFile {}

pub struct Scripts;

impl PlainProperty for Scripts {
    type Value = Vec<CString>;

    const NAME: &CStr = c"scripts";
}

impl GetProperty for Scripts {}

impl SetProperty for Scripts {}

pub struct ScriptOpts;

impl PlainProperty for ScriptOpts {
    // type: Key/value list
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"script-opts";
}

impl GetProperty for ScriptOpts {}

impl SetProperty for ScriptOpts {}

pub struct LoadScripts;

impl PlainProperty for LoadScripts {
    type Value = bool;

    const NAME: &CStr = c"load-scripts";
}

impl GetProperty for LoadScripts {}

impl SetProperty for LoadScripts {}

pub struct JsMemoryReport;

impl PlainProperty for JsMemoryReport {
    type Value = bool;

    const NAME: &CStr = c"js-memory-report";
}

impl GetProperty for JsMemoryReport {}

impl SetProperty for JsMemoryReport {}

pub struct Osc;

impl PlainProperty for Osc {
    type Value = bool;

    const NAME: &CStr = c"osc";
}

impl GetProperty for Osc {}

impl SetProperty for Osc {}

pub struct Ytdl;

impl PlainProperty for Ytdl {
    type Value = bool;

    const NAME: &CStr = c"ytdl";
}

impl GetProperty for Ytdl {}

impl SetProperty for Ytdl {}

pub struct YtdlFormat;

impl PlainProperty for YtdlFormat {
    type Value = CString;

    const NAME: &CStr = c"ytdl-format";
}

impl GetProperty for YtdlFormat {}

impl SetProperty for YtdlFormat {}

pub struct YtdlRawOptions;

impl PlainProperty for YtdlRawOptions {
    // type: Key/value list
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"ytdl-raw-options";
}

impl GetProperty for YtdlRawOptions {}

impl SetProperty for YtdlRawOptions {}

pub struct LoadStatsOverlay;

impl PlainProperty for LoadStatsOverlay {
    type Value = bool;

    const NAME: &CStr = c"load-stats-overlay";
}

impl GetProperty for LoadStatsOverlay {}

impl SetProperty for LoadStatsOverlay {}

pub struct LoadConsole;

impl PlainProperty for LoadConsole {
    type Value = bool;

    const NAME: &CStr = c"load-console";
}

impl GetProperty for LoadConsole {}

impl SetProperty for LoadConsole {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LoadAutoProfiles {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "auto")]
    Auto,
}

impl PlainProperty for LoadAutoProfiles {
    type Value = Self;

    const NAME: &CStr = c"load-auto-profiles";
}

impl GetProperty for LoadAutoProfiles {}

impl SetProperty for LoadAutoProfiles {}

pub struct LoadSelect;

impl PlainProperty for LoadSelect {
    type Value = bool;

    const NAME: &CStr = c"load-select";
}

impl GetProperty for LoadSelect {}

impl SetProperty for LoadSelect {}

pub struct LoadPositioning;

impl PlainProperty for LoadPositioning {
    type Value = bool;

    const NAME: &CStr = c"load-positioning";
}

impl GetProperty for LoadPositioning {}

impl SetProperty for LoadPositioning {}

pub struct LoadCommands;

impl PlainProperty for LoadCommands {
    type Value = bool;

    const NAME: &CStr = c"load-commands";
}

impl GetProperty for LoadCommands {}

impl SetProperty for LoadCommands {}

pub struct LoadContextMenu;

impl PlainProperty for LoadContextMenu {
    type Value = bool;

    const NAME: &CStr = c"load-context-menu";
}

impl GetProperty for LoadContextMenu {}

impl SetProperty for LoadContextMenu {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Edition {
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Index(i64),
}

impl PlainProperty for Edition {
    type Value = Self;

    const NAME: &CStr = c"edition";
}

impl GetProperty for Edition {}

impl SetProperty for Edition {}

pub struct FlattenEditions;

impl PlainProperty for FlattenEditions {
    type Value = bool;

    const NAME: &CStr = c"flatten-editions";
}

impl GetProperty for FlattenEditions {}

impl SetProperty for FlattenEditions {}

pub struct DiscMenu;

impl PlainProperty for DiscMenu {
    type Value = bool;

    const NAME: &CStr = c"disc-menu";
}

impl GetProperty for DiscMenu {}

impl SetProperty for DiscMenu {}

pub struct ShowDependentTracks;

impl PlainProperty for ShowDependentTracks {
    type Value = bool;

    const NAME: &CStr = c"show-dependent-tracks";
}

impl GetProperty for ShowDependentTracks {}

impl SetProperty for ShowDependentTracks {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Frames {
    #[serde(rename = "all")]
    All,
    #[serde(untagged)]
    Frames(i64),
}

impl PlainProperty for Frames {
    type Value = Self;

    const NAME: &CStr = c"frames";
}

impl GetProperty for Frames {}

impl SetProperty for Frames {}

pub struct Start;

impl PlainProperty for Start {
    // type: Relative time or percent position
    // default_value: Some(String("none"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"start";
}

impl GetProperty for Start {}

impl SetProperty for Start {}

pub struct End;

impl PlainProperty for End {
    // type: Relative time or percent position
    // default_value: Some(String("none"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"end";
}

impl GetProperty for End {}

impl SetProperty for End {}

pub struct Length;

impl PlainProperty for Length {
    // type: Relative time or percent position
    // default_value: Some(String("none"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"length";
}

impl GetProperty for Length {}

impl SetProperty for Length {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayDirection {
    #[serde(rename = "forward")]
    Forward,
    #[serde(rename = "backward")]
    Backward,
}

impl PlainProperty for PlayDirection {
    type Value = Self;

    const NAME: &CStr = c"play-direction";
}

impl GetProperty for PlayDirection {}

impl SetProperty for PlayDirection {}

pub struct RebaseStartTime;

impl PlainProperty for RebaseStartTime {
    type Value = bool;

    const NAME: &CStr = c"rebase-start-time";
}

impl GetProperty for RebaseStartTime {}

impl SetProperty for RebaseStartTime {}

pub struct AbLoopA;

impl PlainProperty for AbLoopA {
    // type: Time
    // default_value: Some(String("no"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"ab-loop-a";
}

impl GetProperty for AbLoopA {}

impl SetProperty for AbLoopA {}

pub struct AbLoopB;

impl PlainProperty for AbLoopB {
    // type: Time
    // default_value: Some(String("no"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"ab-loop-b";
}

impl GetProperty for AbLoopB {}

impl SetProperty for AbLoopB {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AbLoopCount {
    #[serde(rename = "inf")]
    Inf,
    #[serde(untagged)]
    Times(i64),
}

impl PlainProperty for AbLoopCount {
    type Value = Self;

    const NAME: &CStr = c"ab-loop-count";
}

impl GetProperty for AbLoopCount {}

impl SetProperty for AbLoopCount {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlaylistStart {
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Index(i64),
}

impl PlainProperty for PlaylistStart {
    type Value = Self;

    const NAME: &CStr = c"playlist-start";
}

impl GetProperty for PlaylistStart {}

impl SetProperty for PlaylistStart {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlaylistInheritOptions {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "current")]
    Current,
}

impl PlainProperty for PlaylistInheritOptions {
    type Value = Self;

    const NAME: &CStr = c"playlist-inherit-options";
}

impl GetProperty for PlaylistInheritOptions {}

impl SetProperty for PlaylistInheritOptions {}

pub struct Pause;

impl PlainProperty for Pause {
    type Value = bool;

    const NAME: &CStr = c"pause";
}

impl GetProperty for Pause {}

impl SetProperty for Pause {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeepOpen {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "always")]
    Always,
}

impl PlainProperty for KeepOpen {
    type Value = Self;

    const NAME: &CStr = c"keep-open";
}

impl GetProperty for KeepOpen {}

impl SetProperty for KeepOpen {}

pub struct KeepOpenPause;

impl PlainProperty for KeepOpenPause {
    type Value = bool;

    const NAME: &CStr = c"keep-open-pause";
}

impl GetProperty for KeepOpenPause {}

impl SetProperty for KeepOpenPause {}

pub struct ImageDisplayDuration;

impl PlainProperty for ImageDisplayDuration {
    type Value = f64;

    const NAME: &CStr = c"image-display-duration";
}

impl GetProperty for ImageDisplayDuration {}

impl SetProperty for ImageDisplayDuration {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Aid {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Id(i64),
}

impl PlainProperty for Aid {
    type Value = Self;

    const NAME: &CStr = c"aid";
}

impl GetProperty for Aid {}

impl SetProperty for Aid {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Vid {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Id(i64),
}

impl PlainProperty for Vid {
    type Value = Self;

    const NAME: &CStr = c"vid";
}

impl GetProperty for Vid {}

impl SetProperty for Vid {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sid {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Id(i64),
}

impl PlainProperty for Sid {
    type Value = Self;

    const NAME: &CStr = c"sid";
}

impl GetProperty for Sid {}

impl SetProperty for Sid {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SecondarySid {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Id(i64),
}

impl PlainProperty for SecondarySid {
    type Value = Self;

    const NAME: &CStr = c"secondary-sid";
}

impl GetProperty for SecondarySid {}

impl SetProperty for SecondarySid {}

pub struct Alang;

impl PlainProperty for Alang {
    type Value = Vec<CString>;

    const NAME: &CStr = c"alang";
}

impl GetProperty for Alang {}

impl SetProperty for Alang {}

pub struct Slang;

impl PlainProperty for Slang {
    type Value = Vec<CString>;

    const NAME: &CStr = c"slang";
}

impl GetProperty for Slang {}

impl SetProperty for Slang {}

pub struct Vlang;

impl PlainProperty for Vlang {
    type Value = Vec<CString>;

    const NAME: &CStr = c"vlang";
}

impl GetProperty for Vlang {}

impl SetProperty for Vlang {}

pub struct TrackAutoSelection;

impl PlainProperty for TrackAutoSelection {
    type Value = bool;

    const NAME: &CStr = c"track-auto-selection";
}

impl GetProperty for TrackAutoSelection {}

impl SetProperty for TrackAutoSelection {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubsWithMatchingAudio {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "forced")]
    Forced,
    #[serde(rename = "yes")]
    Yes,
}

impl PlainProperty for SubsWithMatchingAudio {
    type Value = Self;

    const NAME: &CStr = c"subs-with-matching-audio";
}

impl GetProperty for SubsWithMatchingAudio {}

impl SetProperty for SubsWithMatchingAudio {}

pub struct SubsMatchOsLanguage;

impl PlainProperty for SubsMatchOsLanguage {
    type Value = bool;

    const NAME: &CStr = c"subs-match-os-language";
}

impl GetProperty for SubsMatchOsLanguage {}

impl SetProperty for SubsMatchOsLanguage {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubsFallback {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "yes")]
    Yes,
}

impl PlainProperty for SubsFallback {
    type Value = Self;

    const NAME: &CStr = c"subs-fallback";
}

impl GetProperty for SubsFallback {}

impl SetProperty for SubsFallback {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubsFallbackForced {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "always")]
    Always,
}

impl PlainProperty for SubsFallbackForced {
    type Value = Self;

    const NAME: &CStr = c"subs-fallback-forced";
}

impl GetProperty for SubsFallbackForced {}

impl SetProperty for SubsFallbackForced {}

pub struct LavfiComplex;

impl PlainProperty for LavfiComplex {
    type Value = CString;

    const NAME: &CStr = c"lavfi-complex";
}

impl GetProperty for LavfiComplex {}

impl SetProperty for LavfiComplex {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AudioDisplay {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "embedded-first")]
    EmbeddedFirst,
    #[serde(rename = "external-first")]
    ExternalFirst,
}

impl PlainProperty for AudioDisplay {
    type Value = Self;

    const NAME: &CStr = c"audio-display";
}

impl GetProperty for AudioDisplay {}

impl SetProperty for AudioDisplay {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HlsBitrate {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "min")]
    Min,
    #[serde(rename = "max")]
    Max,
    #[serde(untagged)]
    Bitrate(i64),
}

impl PlainProperty for HlsBitrate {
    type Value = Self;

    const NAME: &CStr = c"hls-bitrate";
}

impl GetProperty for HlsBitrate {}

impl SetProperty for HlsBitrate {}

pub struct DisplayTags;

impl PlainProperty for DisplayTags {
    type Value = Vec<CString>;

    const NAME: &CStr = c"display-tags";
}

impl GetProperty for DisplayTags {}

impl SetProperty for DisplayTags {}

pub struct Demuxer;

impl PlainProperty for Demuxer {
    type Value = CString;

    const NAME: &CStr = c"demuxer";
}

impl GetProperty for Demuxer {}

impl SetProperty for Demuxer {}

pub struct AudioDemuxer;

impl PlainProperty for AudioDemuxer {
    type Value = CString;

    const NAME: &CStr = c"audio-demuxer";
}

impl GetProperty for AudioDemuxer {}

impl SetProperty for AudioDemuxer {}

pub struct SubDemuxer;

impl PlainProperty for SubDemuxer {
    type Value = CString;

    const NAME: &CStr = c"sub-demuxer";
}

impl GetProperty for SubDemuxer {}

impl SetProperty for SubDemuxer {}

pub struct DemuxerThread;

impl PlainProperty for DemuxerThread {
    type Value = bool;

    const NAME: &CStr = c"demuxer-thread";
}

impl GetProperty for DemuxerThread {}

impl SetProperty for DemuxerThread {}

pub struct DemuxerTerminationTimeout;

impl PlainProperty for DemuxerTerminationTimeout {
    type Value = f64;

    const NAME: &CStr = c"demuxer-termination-timeout";
}

impl GetProperty for DemuxerTerminationTimeout {}

impl SetProperty for DemuxerTerminationTimeout {}

pub struct DemuxerCacheWait;

impl PlainProperty for DemuxerCacheWait {
    type Value = bool;

    const NAME: &CStr = c"demuxer-cache-wait";
}

impl GetProperty for DemuxerCacheWait {}

impl SetProperty for DemuxerCacheWait {}

pub struct PrefetchPlaylist;

impl PlainProperty for PrefetchPlaylist {
    type Value = bool;

    const NAME: &CStr = c"prefetch-playlist";
}

impl GetProperty for PrefetchPlaylist {}

impl SetProperty for PrefetchPlaylist {}

pub struct CachePause;

impl PlainProperty for CachePause {
    type Value = bool;

    const NAME: &CStr = c"cache-pause";
}

impl GetProperty for CachePause {}

impl SetProperty for CachePause {}

pub struct CachePauseInitial;

impl PlainProperty for CachePauseInitial {
    type Value = bool;

    const NAME: &CStr = c"cache-pause-initial";
}

impl GetProperty for CachePauseInitial {}

impl SetProperty for CachePauseInitial {}

pub struct CachePauseWait;

impl PlainProperty for CachePauseWait {
    type Value = f32;

    const NAME: &CStr = c"cache-pause-wait";
}

impl GetProperty for CachePauseWait {}

impl SetProperty for CachePauseWait {}

pub struct Mc;

impl PlainProperty for Mc {
    type Value = f32;

    const NAME: &CStr = c"mc";
}

impl GetProperty for Mc {}

impl SetProperty for Mc {}

pub struct AudioSamplerate;

impl PlainProperty for AudioSamplerate {
    type Value = i64;

    const NAME: &CStr = c"audio-samplerate";
}

impl GetProperty for AudioSamplerate {}

impl SetProperty for AudioSamplerate {}

pub struct AudioChannels;

impl PlainProperty for AudioChannels {
    // type: Audio channels or channel map
    // default_value: Some(String("auto-safe"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"audio-channels";
}

impl GetProperty for AudioChannels {}

impl SetProperty for AudioChannels {}

pub struct AudioFormat;

impl PlainProperty for AudioFormat {
    // type: Audio format
    // default_value: Some(String("no"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"audio-format";
}

impl GetProperty for AudioFormat {}

impl SetProperty for AudioFormat {}

pub struct Speed;

impl PlainProperty for Speed {
    type Value = f64;

    const NAME: &CStr = c"speed";
}

impl GetProperty for Speed {}

impl SetProperty for Speed {}

pub struct Pitch;

impl PlainProperty for Pitch {
    type Value = f64;

    const NAME: &CStr = c"pitch";
}

impl GetProperty for Pitch {}

impl SetProperty for Pitch {}

pub struct AudioPitchCorrection;

impl PlainProperty for AudioPitchCorrection {
    type Value = bool;

    const NAME: &CStr = c"audio-pitch-correction";
}

impl GetProperty for AudioPitchCorrection {}

impl SetProperty for AudioPitchCorrection {}

pub struct AudioDelay;

impl PlainProperty for AudioDelay {
    type Value = f64;

    const NAME: &CStr = c"audio-delay";
}

impl GetProperty for AudioDelay {}

impl SetProperty for AudioDelay {}

pub struct Af;

impl PlainProperty for Af {
    // type: Object settings list
    // default_value: Some(Array([]))
    // choices: Some(["lavfi", "lavfi-bridge", "scaletempo", "scaletempo2", "lavfi-tempo", "format", "rubberband", "lavcac3enc", "drop", "abench", "acompressor", "acontrast", "acopy", "acue", "acrossfade", "acrossover", "acrusher", "adeclick", "adeclip", "adecorrelate", "adelay", "adenorm", "aderivative", "adrc", "adynamicequalizer", "adynamicsmooth", "aecho", "aemphasis", "aeval", "aexciter", "afade", "afftdn", "afftfilt", "afir", "aformat", "afreqshift", "afwtdn", "agate", "aiir", "aintegral", "ainterleave", "alatency", "alimiter", "allpass", "aloop", "amerge", "ametadata", "amix", "anequalizer", "anlmdn", "anull", "apad", "aperms", "aphaser", "aphaseshift", "apsyclip", "apulsator", "arealtime", "aresample", "areverse", "arnndn", "asegment", "aselect", "asendcmd", "asetnsamples", "asetpts", "asetrate", "asettb", "ashowinfo", "asidedata", "asoftclip", "aspectralstats", "asplit", "astats", "astreamselect", "asubboost", "asubcut", "asupercut", "asuperpass", "asuperstop", "atempo", "atilt", "atrim", "bandpass", "bandreject", "bass", "biquad", "channelmap", "channelsplit", "chorus", "compand", "compensationdelay", "crossfeed", "crystalizer", "dcshift", "deesser", "dialoguenhance", "drmeter", "dynaudnorm", "earwax", "ebur128", "equalizer", "extrastereo", "firequalizer", "flanger", "haas", "hdcd", "headphone", "highpass", "highshelf", "join", "loudnorm", "lowpass", "lowshelf", "mcompand", "pan", "replaygain", "rubberband", "silencedetect", "silenceremove", "speechnorm", "stereotools", "stereowiden", "superequalizer", "surround", "tiltshelf", "treble", "tremolo", "vibrato", "virtualbass", "volume", "volumedetect", "streamselect", "aphasemeter", "concat"])
    type Value = ();

    const NAME: &CStr = c"af";
}

impl GetProperty for Af {}

impl SetProperty for Af {}

pub struct Vf;

impl PlainProperty for Vf {
    // type: Object settings list
    // default_value: Some(Array([]))
    // choices: Some(["format", "lavfi", "lavfi-bridge", "sub", "fingerprint", "vdpaupp", "vavpp", "gpu", "astreamselect", "addroi", "alphaextract", "amplify", "ass", "atadenoise", "avgblur", "avgblur_opencl", "backgroundkey", "bbox", "bench", "bilateral", "bilateral_cuda", "bitplanenoise", "blackdetect", "blackframe", "blockdetect", "blurdetect", "bm3d", "boxblur", "boxblur_opencl", "bwdif", "bwdif_cuda", "cas", "ccrepack", "chromahold", "chromakey", "chromakey_cuda", "chromanr", "chromashift", "ciescope", "codecview", "colorbalance", "colorchannelmixer", "colorcontrast", "colorcorrect", "colordetect", "colorize", "colorkey", "colorkey_opencl", "colorhold", "colorlevels", "colormatrix", "colorspace", "colorspace_cuda", "colortemperature", "convolution", "convolution_opencl", "copy", "cover_rect", "crop", "cropdetect", "cue", "curves", "datascope", "dblur", "dctdnoiz", "deband", "deblock", "decimate", "dedot", "deflate", "deflicker", "deinterlace_vaapi", "dejudder", "delogo", "denoise_vaapi", "deshake", "deshake_opencl", "despill", "detelecine", "dilation", "dilation_opencl", "doubleweave", "drawbox", "drawgraph", "drawgrid", "drawtext", "edgedetect", "elbg", "entropy", "epx", "eq", "erosion", "erosion_opencl", "estdif", "exposure", "extractplanes", "fade", "fftdnoiz", "fftfilt", "field", "fieldhint", "fieldmatch", "fieldorder", "fillborders", "find_rect", "floodfill", "format", "fps", "framerate", "framestep", "freezedetect", "fspp", "fsync", "gblur", "geq", "gradfun", "graphmonitor", "grayworld", "greyedge", "guided", "hflip", "histeq", "histogram", "hqdn3d", "hqx", "hstack", "hsvhold", "hsvkey", "hue", "huesaturation", "hwdownload", "hwmap", "hwupload", "hwupload_cuda", "idet", "il", "inflate", "interlace", "interleave", "kerndeint", "kirsch", "lagfun", "latency", "lenscorrection", "limitdiff", "limiter", "loop", "lumakey", "lut", "lut1d", "lut3d", "lutrgb", "lutyuv", "maskfun", "mcdeint", "median", "mergeplanes", "mestimate", "metadata", "minterpolate", "mix", "monochrome", "mpdecimate", "negate", "nlmeans", "nlmeans_opencl", "nnedi", "noformat", "noise", "normalize", "null", "oscilloscope", "owdenoise", "pad", "pad_cuda", "pad_opencl", "palettegen", "perms", "perspective", "phase", "photosensitivity", "pixdesctest", "pixelize", "pixscope", "pp7", "premultiply", "premultiply_dynamic", "prewitt", "prewitt_opencl", "procamp_vaapi", "program_opencl", "pseudocolor", "pullup", "qp", "random", "readeia608", "readvitc", "realtime", "removegrain", "removelogo", "repeatfields", "reverse", "rgbashift", "roberts", "roberts_opencl", "rotate", "sab", "scale", "vpp_amf", "sr_amf", "scale_cuda", "scale_vaapi", "scdet", "scharr", "scroll", "segment", "select", "selectivecolor", "sendcmd", "separatefields", "setdar", "setfield", "setparams", "setpts", "setrange", "setsar", "settb", "sharpness_vaapi", "shear", "showinfo", "showpalette", "shuffleframes", "shufflepixels", "shuffleplanes", "sidedata", "signalstats", "signature", "siti", "smartblur", "sobel", "sobel_opencl", "split", "spp", "stereo3d", "streamselect", "subtitles", "super2xsai", "swaprect", "swapuv", "tblend", "telecine", "thistogram", "thumbnail", "thumbnail_cuda", "tile", "tiltandshift", "tinterlace", "tlut2", "tmedian", "tmidequalizer", "tmix", "tonemap", "tonemap_opencl", "tonemap_vaapi", "tpad", "transpose", "transpose_cuda", "transpose_opencl", "transpose_vaapi", "trim", "unpremultiply", "unsharp", "unsharp_opencl", "untile", "uspp", "v360", "vaguedenoiser", "vectorscope", "vflip", "vfrdet", "vibrance", "vidstabdetect", "vidstabtransform", "vignette", "vmafmotion", "vstack", "w3fdif", "waveform", "weave", "xbr", "xmedian", "xstack", "yadif", "yadif_cuda", "yaepblur", "zoompan", "zscale", "hstack_vaapi", "vstack_vaapi", "xstack_vaapi", "pad_vaapi", "drawbox_vaapi", "concat"])
    type Value = ();

    const NAME: &CStr = c"vf";
}

impl GetProperty for Vf {}

impl SetProperty for Vf {}

pub struct SubFiles;

impl PlainProperty for SubFiles {
    type Value = Vec<CString>;

    const NAME: &CStr = c"sub-files";
}

impl GetProperty for SubFiles {}

impl SetProperty for SubFiles {}

pub struct AudioFiles;

impl PlainProperty for AudioFiles {
    type Value = Vec<CString>;

    const NAME: &CStr = c"audio-files";
}

impl GetProperty for AudioFiles {}

impl SetProperty for AudioFiles {}

pub struct CoverArtFiles;

impl PlainProperty for CoverArtFiles {
    type Value = Vec<CString>;

    const NAME: &CStr = c"cover-art-files";
}

impl GetProperty for CoverArtFiles {}

impl SetProperty for CoverArtFiles {}

pub struct SubFilePaths;

impl PlainProperty for SubFilePaths {
    type Value = Vec<CString>;

    const NAME: &CStr = c"sub-file-paths";
}

impl GetProperty for SubFilePaths {}

impl SetProperty for SubFilePaths {}

pub struct AudioFilePaths;

impl PlainProperty for AudioFilePaths {
    type Value = Vec<CString>;

    const NAME: &CStr = c"audio-file-paths";
}

impl GetProperty for AudioFilePaths {}

impl SetProperty for AudioFilePaths {}

pub struct ExternalFiles;

impl PlainProperty for ExternalFiles {
    type Value = Vec<CString>;

    const NAME: &CStr = c"external-files";
}

impl GetProperty for ExternalFiles {}

impl SetProperty for ExternalFiles {}

pub struct AutoloadFiles;

impl PlainProperty for AutoloadFiles {
    type Value = bool;

    const NAME: &CStr = c"autoload-files";
}

impl GetProperty for AutoloadFiles {}

impl SetProperty for AutoloadFiles {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubAuto {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "exact")]
    Exact,
    #[serde(rename = "fuzzy")]
    Fuzzy,
    #[serde(rename = "all")]
    All,
}

impl PlainProperty for SubAuto {
    type Value = Self;

    const NAME: &CStr = c"sub-auto";
}

impl GetProperty for SubAuto {}

impl SetProperty for SubAuto {}

pub struct SubAutoExts;

impl PlainProperty for SubAutoExts {
    type Value = Vec<CString>;

    const NAME: &CStr = c"sub-auto-exts";
}

impl GetProperty for SubAutoExts {}

impl SetProperty for SubAutoExts {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AudioFileAuto {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "exact")]
    Exact,
    #[serde(rename = "fuzzy")]
    Fuzzy,
    #[serde(rename = "all")]
    All,
}

impl PlainProperty for AudioFileAuto {
    type Value = Self;

    const NAME: &CStr = c"audio-file-auto";
}

impl GetProperty for AudioFileAuto {}

impl SetProperty for AudioFileAuto {}

pub struct AudioExts;

impl PlainProperty for AudioExts {
    type Value = Vec<CString>;

    const NAME: &CStr = c"audio-exts";
}

impl GetProperty for AudioExts {}

impl SetProperty for AudioExts {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CoverArtAuto {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "exact")]
    Exact,
    #[serde(rename = "fuzzy")]
    Fuzzy,
    #[serde(rename = "all")]
    All,
}

impl PlainProperty for CoverArtAuto {
    type Value = Self;

    const NAME: &CStr = c"cover-art-auto";
}

impl GetProperty for CoverArtAuto {}

impl SetProperty for CoverArtAuto {}

pub struct ImageExts;

impl PlainProperty for ImageExts {
    type Value = Vec<CString>;

    const NAME: &CStr = c"image-exts";
}

impl GetProperty for ImageExts {}

impl SetProperty for ImageExts {}

pub struct CoverArtWhitelist;

impl PlainProperty for CoverArtWhitelist {
    type Value = Vec<CString>;

    const NAME: &CStr = c"cover-art-whitelist";
}

impl GetProperty for CoverArtWhitelist {}

impl SetProperty for CoverArtWhitelist {}

pub struct VideoExts;

impl PlainProperty for VideoExts {
    type Value = Vec<CString>;

    const NAME: &CStr = c"video-exts";
}

impl GetProperty for VideoExts {}

impl SetProperty for VideoExts {}

pub struct ArchiveExts;

impl PlainProperty for ArchiveExts {
    type Value = Vec<CString>;

    const NAME: &CStr = c"archive-exts";
}

impl GetProperty for ArchiveExts {}

impl SetProperty for ArchiveExts {}

pub struct PlaylistExts;

impl PlainProperty for PlaylistExts {
    type Value = Vec<CString>;

    const NAME: &CStr = c"playlist-exts";
}

impl GetProperty for PlaylistExts {}

impl SetProperty for PlaylistExts {}

pub struct OsdBar;

impl PlainProperty for OsdBar {
    type Value = bool;

    const NAME: &CStr = c"osd-bar";
}

impl GetProperty for OsdBar {}

impl SetProperty for OsdBar {}

pub struct AudioExclusive;

impl PlainProperty for AudioExclusive {
    type Value = bool;

    const NAME: &CStr = c"audio-exclusive";
}

impl GetProperty for AudioExclusive {}

impl SetProperty for AudioExclusive {}

pub struct AudioFallbackToNull;

impl PlainProperty for AudioFallbackToNull {
    type Value = bool;

    const NAME: &CStr = c"audio-fallback-to-null";
}

impl GetProperty for AudioFallbackToNull {}

impl SetProperty for AudioFallbackToNull {}

pub struct AudioStreamSilence;

impl PlainProperty for AudioStreamSilence {
    type Value = bool;

    const NAME: &CStr = c"audio-stream-silence";
}

impl GetProperty for AudioStreamSilence {}

impl SetProperty for AudioStreamSilence {}

pub struct AudioWaitOpen;

impl PlainProperty for AudioWaitOpen {
    type Value = f32;

    const NAME: &CStr = c"audio-wait-open";
}

impl GetProperty for AudioWaitOpen {}

impl SetProperty for AudioWaitOpen {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ForceWindow {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "immediate")]
    Immediate,
}

impl PlainProperty for ForceWindow {
    type Value = Self;

    const NAME: &CStr = c"force-window";
}

impl GetProperty for ForceWindow {}

impl SetProperty for ForceWindow {}

pub struct VolumeMax;

impl PlainProperty for VolumeMax {
    type Value = f32;

    const NAME: &CStr = c"volume-max";
}

impl GetProperty for VolumeMax {}

impl SetProperty for VolumeMax {}

pub struct Volume;

impl PlainProperty for Volume {
    type Value = f32;

    const NAME: &CStr = c"volume";
}

impl GetProperty for Volume {}

impl SetProperty for Volume {}

pub struct VolumeGainMax;

impl PlainProperty for VolumeGainMax {
    type Value = f32;

    const NAME: &CStr = c"volume-gain-max";
}

impl GetProperty for VolumeGainMax {}

impl SetProperty for VolumeGainMax {}

pub struct VolumeGainMin;

impl PlainProperty for VolumeGainMin {
    type Value = f32;

    const NAME: &CStr = c"volume-gain-min";
}

impl GetProperty for VolumeGainMin {}

impl SetProperty for VolumeGainMin {}

pub struct VolumeGain;

impl PlainProperty for VolumeGain {
    type Value = f32;

    const NAME: &CStr = c"volume-gain";
}

impl GetProperty for VolumeGain {}

impl SetProperty for VolumeGain {}

pub struct Mute;

impl PlainProperty for Mute {
    type Value = bool;

    const NAME: &CStr = c"mute";
}

impl GetProperty for Mute {}

impl SetProperty for Mute {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Replaygain {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "track")]
    Track,
    #[serde(rename = "album")]
    Album,
}

impl PlainProperty for Replaygain {
    type Value = Self;

    const NAME: &CStr = c"replaygain";
}

impl GetProperty for Replaygain {}

impl SetProperty for Replaygain {}

pub struct ReplaygainPreamp;

impl PlainProperty for ReplaygainPreamp {
    type Value = f32;

    const NAME: &CStr = c"replaygain-preamp";
}

impl GetProperty for ReplaygainPreamp {}

impl SetProperty for ReplaygainPreamp {}

pub struct ReplaygainClip;

impl PlainProperty for ReplaygainClip {
    type Value = bool;

    const NAME: &CStr = c"replaygain-clip";
}

impl GetProperty for ReplaygainClip {}

impl SetProperty for ReplaygainClip {}

pub struct ReplaygainFallback;

impl PlainProperty for ReplaygainFallback {
    type Value = f32;

    const NAME: &CStr = c"replaygain-fallback";
}

impl GetProperty for ReplaygainFallback {}

impl SetProperty for ReplaygainFallback {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GaplessAudio {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "weak")]
    Weak,
}

impl PlainProperty for GaplessAudio {
    type Value = Self;

    const NAME: &CStr = c"gapless-audio";
}

impl GetProperty for GaplessAudio {}

impl SetProperty for GaplessAudio {}

pub struct Title;

impl PlainProperty for Title {
    type Value = CString;

    const NAME: &CStr = c"title";
}

impl GetProperty for Title {}

impl SetProperty for Title {}

pub struct ForceMediaTitle;

impl PlainProperty for ForceMediaTitle {
    type Value = CString;

    const NAME: &CStr = c"force-media-title";
}

impl GetProperty for ForceMediaTitle {}

impl SetProperty for ForceMediaTitle {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CursorAutohide {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "always")]
    Always,
    #[serde(untagged)]
    AfterMs(i64),
}

impl PlainProperty for CursorAutohide {
    type Value = Self;

    const NAME: &CStr = c"cursor-autohide";
}

impl GetProperty for CursorAutohide {}

impl SetProperty for CursorAutohide {}

pub struct CursorAutohideFsOnly;

impl PlainProperty for CursorAutohideFsOnly {
    type Value = bool;

    const NAME: &CStr = c"cursor-autohide-fs-only";
}

impl GetProperty for CursorAutohideFsOnly {}

impl SetProperty for CursorAutohideFsOnly {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StopScreensaver {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "always")]
    Always,
}

impl PlainProperty for StopScreensaver {
    type Value = Self;

    const NAME: &CStr = c"stop-screensaver";
}

impl GetProperty for StopScreensaver {}

impl SetProperty for StopScreensaver {}

pub struct UseFiledirConf;

impl PlainProperty for UseFiledirConf {
    type Value = bool;

    const NAME: &CStr = c"use-filedir-conf";
}

impl GetProperty for UseFiledirConf {}

impl SetProperty for UseFiledirConf {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OsdLevel {
    #[serde(rename = "0")]
    Level0,
    #[serde(rename = "1")]
    Level1,
    #[serde(rename = "2")]
    Level2,
    #[serde(rename = "3")]
    Level3,
}

impl PlainProperty for OsdLevel {
    type Value = Self;

    const NAME: &CStr = c"osd-level";
}

impl GetProperty for OsdLevel {}

impl SetProperty for OsdLevel {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OsdOnSeek {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "bar")]
    Bar,
    #[serde(rename = "msg")]
    Msg,
    #[serde(rename = "msg-bar")]
    MsgBar,
}

impl PlainProperty for OsdOnSeek {
    type Value = Self;

    const NAME: &CStr = c"osd-on-seek";
}

impl GetProperty for OsdOnSeek {}

impl SetProperty for OsdOnSeek {}

pub struct OsdDuration;

impl PlainProperty for OsdDuration {
    type Value = i64;

    const NAME: &CStr = c"osd-duration";
}

impl GetProperty for OsdDuration {}

impl SetProperty for OsdDuration {}

pub struct OsdFractions;

impl PlainProperty for OsdFractions {
    type Value = bool;

    const NAME: &CStr = c"osd-fractions";
}

impl GetProperty for OsdFractions {}

impl SetProperty for OsdFractions {}

pub struct Sstep;

impl PlainProperty for Sstep {
    type Value = f64;

    const NAME: &CStr = c"sstep";
}

impl GetProperty for Sstep {}

impl SetProperty for Sstep {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Framedrop {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "vo")]
    Vo,
    #[serde(rename = "decoder")]
    Decoder,
    #[serde(rename = "decoder+vo")]
    DecoderPlusVo,
}

impl PlainProperty for Framedrop {
    type Value = Self;

    const NAME: &CStr = c"framedrop";
}

impl GetProperty for Framedrop {}

impl SetProperty for Framedrop {}

pub struct VideoLatencyHacks;

impl PlainProperty for VideoLatencyHacks {
    type Value = bool;

    const NAME: &CStr = c"video-latency-hacks";
}

impl GetProperty for VideoLatencyHacks {}

impl SetProperty for VideoLatencyHacks {}

pub struct Untimed;

impl PlainProperty for Untimed {
    type Value = bool;

    const NAME: &CStr = c"untimed";
}

impl GetProperty for Untimed {}

impl SetProperty for Untimed {}

pub struct StreamDump;

impl PlainProperty for StreamDump {
    type Value = CString;

    const NAME: &CStr = c"stream-dump";
}

impl GetProperty for StreamDump {}

impl SetProperty for StreamDump {}

pub struct StopPlaybackOnInitFailure;

impl PlainProperty for StopPlaybackOnInitFailure {
    type Value = bool;

    const NAME: &CStr = c"stop-playback-on-init-failure";
}

impl GetProperty for StopPlaybackOnInitFailure {}

impl SetProperty for StopPlaybackOnInitFailure {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LoopPlaylist {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "inf")]
    Inf,
    #[serde(rename = "force")]
    Force,
    #[serde(untagged)]
    Times(i64),
}

impl PlainProperty for LoopPlaylist {
    type Value = Self;

    const NAME: &CStr = c"loop-playlist";
}

impl GetProperty for LoopPlaylist {}

impl SetProperty for LoopPlaylist {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LoopFile {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "inf")]
    Inf,
    #[serde(untagged)]
    Times(i64),
}

impl PlainProperty for LoopFile {
    type Value = Self;

    const NAME: &CStr = c"loop-file";
}

impl GetProperty for LoopFile {}

impl SetProperty for LoopFile {}

pub struct ResumePlayback;

impl PlainProperty for ResumePlayback {
    type Value = bool;

    const NAME: &CStr = c"resume-playback";
}

impl GetProperty for ResumePlayback {}

impl SetProperty for ResumePlayback {}

pub struct ResumePlaybackCheckMtime;

impl PlainProperty for ResumePlaybackCheckMtime {
    type Value = bool;

    const NAME: &CStr = c"resume-playback-check-mtime";
}

impl GetProperty for ResumePlaybackCheckMtime {}

impl SetProperty for ResumePlaybackCheckMtime {}

pub struct SavePositionOnQuit;

impl PlainProperty for SavePositionOnQuit {
    type Value = bool;

    const NAME: &CStr = c"save-position-on-quit";
}

impl GetProperty for SavePositionOnQuit {}

impl SetProperty for SavePositionOnQuit {}

pub struct WriteFilenameInWatchLaterConfig;

impl PlainProperty for WriteFilenameInWatchLaterConfig {
    type Value = bool;

    const NAME: &CStr = c"write-filename-in-watch-later-config";
}

impl GetProperty for WriteFilenameInWatchLaterConfig {}

impl SetProperty for WriteFilenameInWatchLaterConfig {}

pub struct IgnorePathInWatchLaterConfig;

impl PlainProperty for IgnorePathInWatchLaterConfig {
    type Value = bool;

    const NAME: &CStr = c"ignore-path-in-watch-later-config";
}

impl GetProperty for IgnorePathInWatchLaterConfig {}

impl SetProperty for IgnorePathInWatchLaterConfig {}

pub struct WatchLaterDir;

impl PlainProperty for WatchLaterDir {
    type Value = CString;

    const NAME: &CStr = c"watch-later-dir";
}

impl GetProperty for WatchLaterDir {}

impl SetProperty for WatchLaterDir {}

pub struct WatchLaterOptions;

impl PlainProperty for WatchLaterOptions {
    type Value = Vec<CString>;

    const NAME: &CStr = c"watch-later-options";
}

impl GetProperty for WatchLaterOptions {}

impl SetProperty for WatchLaterOptions {}

pub struct SaveWatchHistory;

impl PlainProperty for SaveWatchHistory {
    type Value = bool;

    const NAME: &CStr = c"save-watch-history";
}

impl GetProperty for SaveWatchHistory {}

impl SetProperty for SaveWatchHistory {}

pub struct WatchHistoryPath;

impl PlainProperty for WatchHistoryPath {
    type Value = CString;

    const NAME: &CStr = c"watch-history-path";
}

impl GetProperty for WatchHistoryPath {}

impl SetProperty for WatchHistoryPath {}

pub struct OrderedChapters;

impl PlainProperty for OrderedChapters {
    type Value = bool;

    const NAME: &CStr = c"ordered-chapters";
}

impl GetProperty for OrderedChapters {}

impl SetProperty for OrderedChapters {}

pub struct OrderedChaptersFiles;

impl PlainProperty for OrderedChaptersFiles {
    type Value = CString;

    const NAME: &CStr = c"ordered-chapters-files";
}

impl GetProperty for OrderedChaptersFiles {}

impl SetProperty for OrderedChaptersFiles {}

pub struct ChapterMergeThreshold;

impl PlainProperty for ChapterMergeThreshold {
    type Value = i64;

    const NAME: &CStr = c"chapter-merge-threshold";
}

impl GetProperty for ChapterMergeThreshold {}

impl SetProperty for ChapterMergeThreshold {}

pub struct ChapterSeekThreshold;

impl PlainProperty for ChapterSeekThreshold {
    type Value = f64;

    const NAME: &CStr = c"chapter-seek-threshold";
}

impl GetProperty for ChapterSeekThreshold {}

impl SetProperty for ChapterSeekThreshold {}

pub struct ChaptersFile;

impl PlainProperty for ChaptersFile {
    type Value = CString;

    const NAME: &CStr = c"chapters-file";
}

impl GetProperty for ChaptersFile {}

impl SetProperty for ChaptersFile {}

pub struct MergeFiles;

impl PlainProperty for MergeFiles {
    type Value = bool;

    const NAME: &CStr = c"merge-files";
}

impl GetProperty for MergeFiles {}

impl SetProperty for MergeFiles {}

pub struct InitialAudioSync;

impl PlainProperty for InitialAudioSync {
    type Value = bool;

    const NAME: &CStr = c"initial-audio-sync";
}

impl GetProperty for InitialAudioSync {}

impl SetProperty for InitialAudioSync {}

pub struct VideoSyncMaxVideoChange;

impl PlainProperty for VideoSyncMaxVideoChange {
    type Value = f64;

    const NAME: &CStr = c"video-sync-max-video-change";
}

impl GetProperty for VideoSyncMaxVideoChange {}

impl SetProperty for VideoSyncMaxVideoChange {}

pub struct VideoSyncMaxAudioChange;

impl PlainProperty for VideoSyncMaxAudioChange {
    type Value = f64;

    const NAME: &CStr = c"video-sync-max-audio-change";
}

impl GetProperty for VideoSyncMaxAudioChange {}

impl SetProperty for VideoSyncMaxAudioChange {}

pub struct VideoSyncMaxFactor;

impl PlainProperty for VideoSyncMaxFactor {
    type Value = i64;

    const NAME: &CStr = c"video-sync-max-factor";
}

impl GetProperty for VideoSyncMaxFactor {}

impl SetProperty for VideoSyncMaxFactor {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HrSeek {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "absolute")]
    Absolute,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "default")]
    Default,
}

impl PlainProperty for HrSeek {
    type Value = Self;

    const NAME: &CStr = c"hr-seek";
}

impl GetProperty for HrSeek {}

impl SetProperty for HrSeek {}

pub struct HrSeekDemuxerOffset;

impl PlainProperty for HrSeekDemuxerOffset {
    type Value = f32;

    const NAME: &CStr = c"hr-seek-demuxer-offset";
}

impl GetProperty for HrSeekDemuxerOffset {}

impl SetProperty for HrSeekDemuxerOffset {}

pub struct HrSeekFramedrop;

impl PlainProperty for HrSeekFramedrop {
    type Value = bool;

    const NAME: &CStr = c"hr-seek-framedrop";
}

impl GetProperty for HrSeekFramedrop {}

impl SetProperty for HrSeekFramedrop {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Autosync {
    #[serde(rename = "no")]
    No,
    #[serde(untagged)]
    Factor(i64),
}

impl PlainProperty for Autosync {
    type Value = Self;

    const NAME: &CStr = c"autosync";
}

impl GetProperty for Autosync {}

impl SetProperty for Autosync {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TermOsd {
    #[serde(rename = "force")]
    Force,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "no")]
    No,
}

impl PlainProperty for TermOsd {
    type Value = Self;

    const NAME: &CStr = c"term-osd";
}

impl GetProperty for TermOsd {}

impl SetProperty for TermOsd {}

pub struct TermOsdBar;

impl PlainProperty for TermOsdBar {
    type Value = bool;

    const NAME: &CStr = c"term-osd-bar";
}

impl GetProperty for TermOsdBar {}

impl SetProperty for TermOsdBar {}

pub struct TermOsdBarChars;

impl PlainProperty for TermOsdBarChars {
    type Value = CString;

    const NAME: &CStr = c"term-osd-bar-chars";
}

impl GetProperty for TermOsdBarChars {}

impl SetProperty for TermOsdBarChars {}

pub struct TermTitle;

impl PlainProperty for TermTitle {
    type Value = CString;

    const NAME: &CStr = c"term-title";
}

impl GetProperty for TermTitle {}

impl SetProperty for TermTitle {}

pub struct TermPlayingMsg;

impl PlainProperty for TermPlayingMsg {
    type Value = CString;

    const NAME: &CStr = c"term-playing-msg";
}

impl GetProperty for TermPlayingMsg {}

impl SetProperty for TermPlayingMsg {}

pub struct OsdPlayingMsg;

impl PlainProperty for OsdPlayingMsg {
    type Value = CString;

    const NAME: &CStr = c"osd-playing-msg";
}

impl GetProperty for OsdPlayingMsg {}

impl SetProperty for OsdPlayingMsg {}

pub struct OsdPlayingMsgDuration;

impl PlainProperty for OsdPlayingMsgDuration {
    type Value = i64;

    const NAME: &CStr = c"osd-playing-msg-duration";
}

impl GetProperty for OsdPlayingMsgDuration {}

impl SetProperty for OsdPlayingMsgDuration {}

pub struct TermStatusMsg;

impl PlainProperty for TermStatusMsg {
    type Value = CString;

    const NAME: &CStr = c"term-status-msg";
}

impl GetProperty for TermStatusMsg {}

impl SetProperty for TermStatusMsg {}

pub struct OsdStatusMsg;

impl PlainProperty for OsdStatusMsg {
    type Value = CString;

    const NAME: &CStr = c"osd-status-msg";
}

impl GetProperty for OsdStatusMsg {}

impl SetProperty for OsdStatusMsg {}

pub struct OsdMsg1;

impl PlainProperty for OsdMsg1 {
    type Value = CString;

    const NAME: &CStr = c"osd-msg1";
}

impl GetProperty for OsdMsg1 {}

impl SetProperty for OsdMsg1 {}

pub struct OsdMsg2;

impl PlainProperty for OsdMsg2 {
    type Value = CString;

    const NAME: &CStr = c"osd-msg2";
}

impl GetProperty for OsdMsg2 {}

impl SetProperty for OsdMsg2 {}

pub struct OsdMsg3;

impl PlainProperty for OsdMsg3 {
    type Value = CString;

    const NAME: &CStr = c"osd-msg3";
}

impl GetProperty for OsdMsg3 {}

impl SetProperty for OsdMsg3 {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OsdPlaylistEntry {
    #[serde(rename = "title")]
    Title,
    #[serde(rename = "filename")]
    Filename,
    #[serde(rename = "both")]
    Both,
}

impl PlainProperty for OsdPlaylistEntry {
    type Value = Self;

    const NAME: &CStr = c"osd-playlist-entry";
}

impl GetProperty for OsdPlaylistEntry {}

impl SetProperty for OsdPlaylistEntry {}

pub struct VideoOsd;

impl PlainProperty for VideoOsd {
    type Value = bool;

    const NAME: &CStr = c"video-osd";
}

impl GetProperty for VideoOsd {}

impl SetProperty for VideoOsd {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Idle {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "once")]
    Once,
    #[serde(rename = "yes")]
    Yes,
}

impl PlainProperty for Idle {
    type Value = Self;

    const NAME: &CStr = c"idle";
}

impl GetProperty for Idle {}

impl SetProperty for Idle {}

pub struct InputCommands;

impl PlainProperty for InputCommands {
    type Value = Vec<CString>;

    const NAME: &CStr = c"input-commands";
}

impl GetProperty for InputCommands {}

impl SetProperty for InputCommands {}

pub struct InputTerminal;

impl PlainProperty for InputTerminal {
    type Value = bool;

    const NAME: &CStr = c"input-terminal";
}

impl GetProperty for InputTerminal {}

impl SetProperty for InputTerminal {}

pub struct InputIpcServer;

impl PlainProperty for InputIpcServer {
    type Value = CString;

    const NAME: &CStr = c"input-ipc-server";
}

impl GetProperty for InputIpcServer {}

impl SetProperty for InputIpcServer {}

pub struct InputIpcClient;

impl PlainProperty for InputIpcClient {
    type Value = CString;

    const NAME: &CStr = c"input-ipc-client";
}

impl GetProperty for InputIpcClient {}

impl SetProperty for InputIpcClient {}

pub struct ScreenshotTemplate;

impl PlainProperty for ScreenshotTemplate {
    type Value = CString;

    const NAME: &CStr = c"screenshot-template";
}

impl GetProperty for ScreenshotTemplate {}

impl SetProperty for ScreenshotTemplate {}

pub struct ScreenshotDir;

impl PlainProperty for ScreenshotDir {
    type Value = CString;

    const NAME: &CStr = c"screenshot-dir";
}

impl GetProperty for ScreenshotDir {}

impl SetProperty for ScreenshotDir {}

pub struct ScreenshotSw;

impl PlainProperty for ScreenshotSw {
    type Value = bool;

    const NAME: &CStr = c"screenshot-sw";
}

impl GetProperty for ScreenshotSw {}

impl SetProperty for ScreenshotSw {}

pub struct InputBuiltinDragAndDrop;

impl PlainProperty for InputBuiltinDragAndDrop {
    type Value = bool;

    const NAME: &CStr = c"input-builtin-drag-and-drop";
}

impl GetProperty for InputBuiltinDragAndDrop {}

impl SetProperty for InputBuiltinDragAndDrop {}

pub struct DvdDevice;

impl PlainProperty for DvdDevice {
    type Value = CString;

    const NAME: &CStr = c"dvd-device";
}

impl GetProperty for DvdDevice {}

impl SetProperty for DvdDevice {}

pub struct DvdSpeed;

impl PlainProperty for DvdSpeed {
    type Value = i64;

    const NAME: &CStr = c"dvd-speed";
}

impl GetProperty for DvdSpeed {}

impl SetProperty for DvdSpeed {}

pub struct DvdAngle;

impl PlainProperty for DvdAngle {
    type Value = i64;

    const NAME: &CStr = c"dvd-angle";
}

impl GetProperty for DvdAngle {}

impl SetProperty for DvdAngle {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DvdRegion {
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Code(i64),
}

impl PlainProperty for DvdRegion {
    type Value = Self;

    const NAME: &CStr = c"dvd-region";
}

impl GetProperty for DvdRegion {}

impl SetProperty for DvdRegion {}

pub struct BlurayDevice;

impl PlainProperty for BlurayDevice {
    type Value = CString;

    const NAME: &CStr = c"bluray-device";
}

impl GetProperty for BlurayDevice {}

impl SetProperty for BlurayDevice {}

pub struct BlurayKeyFile;

impl PlainProperty for BlurayKeyFile {
    type Value = CString;

    const NAME: &CStr = c"bluray-key-file";
}

impl GetProperty for BlurayKeyFile {}

impl SetProperty for BlurayKeyFile {}

pub struct BlurayAngle;

impl PlainProperty for BlurayAngle {
    type Value = i64;

    const NAME: &CStr = c"bluray-angle";
}

impl GetProperty for BlurayAngle {}

impl SetProperty for BlurayAngle {}

pub struct BlurayMinTitleLength;

impl PlainProperty for BlurayMinTitleLength {
    type Value = i64;

    const NAME: &CStr = c"bluray-min-title-length";
}

impl GetProperty for BlurayMinTitleLength {}

impl SetProperty for BlurayMinTitleLength {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlurayRegion {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "a")]
    A,
    #[serde(rename = "b")]
    B,
    #[serde(rename = "c")]
    C,
}

impl PlainProperty for BlurayRegion {
    type Value = Self;

    const NAME: &CStr = c"bluray-region";
}

impl GetProperty for BlurayRegion {}

impl SetProperty for BlurayRegion {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlurayUoRestriction {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "disabled")]
    Disabled,
    #[serde(rename = "relaxed")]
    Relaxed,
    #[serde(rename = "safe")]
    Safe,
    #[serde(rename = "compliant")]
    Compliant,
}

impl PlainProperty for BlurayUoRestriction {
    type Value = Self;

    const NAME: &CStr = c"bluray-uo-restriction";
}

impl GetProperty for BlurayUoRestriction {}

impl SetProperty for BlurayUoRestriction {}

pub struct DvbinProg;

impl PlainProperty for DvbinProg {
    type Value = CString;

    const NAME: &CStr = c"dvbin-prog";
}

impl GetProperty for DvbinProg {}

impl SetProperty for DvbinProg {}

pub struct DvbinCard;

impl PlainProperty for DvbinCard {
    type Value = i64;

    const NAME: &CStr = c"dvbin-card";
}

impl GetProperty for DvbinCard {}

impl SetProperty for DvbinCard {}

pub struct DvbinTimeout;

impl PlainProperty for DvbinTimeout {
    type Value = f32;

    const NAME: &CStr = c"dvbin-timeout";
}

impl GetProperty for DvbinTimeout {}

impl SetProperty for DvbinTimeout {}

pub struct DvbinFile;

impl PlainProperty for DvbinFile {
    type Value = CString;

    const NAME: &CStr = c"dvbin-file";
}

impl GetProperty for DvbinFile {}

impl SetProperty for DvbinFile {}

pub struct DvbinFullTransponder;

impl PlainProperty for DvbinFullTransponder {
    type Value = bool;

    const NAME: &CStr = c"dvbin-full-transponder";
}

impl GetProperty for DvbinFullTransponder {}

impl SetProperty for DvbinFullTransponder {}

pub struct DvbinChannelSwitchOffset;

impl PlainProperty for DvbinChannelSwitchOffset {
    type Value = i64;

    const NAME: &CStr = c"dvbin-channel-switch-offset";
}

impl GetProperty for DvbinChannelSwitchOffset {}

impl SetProperty for DvbinChannelSwitchOffset {}

pub struct HttpHeaderFields;

impl PlainProperty for HttpHeaderFields {
    type Value = Vec<CString>;

    const NAME: &CStr = c"http-header-fields";
}

impl GetProperty for HttpHeaderFields {}

impl SetProperty for HttpHeaderFields {}

pub struct UserAgent;

impl PlainProperty for UserAgent {
    type Value = CString;

    const NAME: &CStr = c"user-agent";
}

impl GetProperty for UserAgent {}

impl SetProperty for UserAgent {}

pub struct Referrer;

impl PlainProperty for Referrer {
    type Value = CString;

    const NAME: &CStr = c"referrer";
}

impl GetProperty for Referrer {}

impl SetProperty for Referrer {}

pub struct Cookies;

impl PlainProperty for Cookies {
    type Value = bool;

    const NAME: &CStr = c"cookies";
}

impl GetProperty for Cookies {}

impl SetProperty for Cookies {}

pub struct CookiesFile;

impl PlainProperty for CookiesFile {
    type Value = CString;

    const NAME: &CStr = c"cookies-file";
}

impl GetProperty for CookiesFile {}

impl SetProperty for CookiesFile {}

pub struct TlsVerify;

impl PlainProperty for TlsVerify {
    type Value = bool;

    const NAME: &CStr = c"tls-verify";
}

impl GetProperty for TlsVerify {}

impl SetProperty for TlsVerify {}

pub struct TlsCaFile;

impl PlainProperty for TlsCaFile {
    type Value = CString;

    const NAME: &CStr = c"tls-ca-file";
}

impl GetProperty for TlsCaFile {}

impl SetProperty for TlsCaFile {}

pub struct TlsCertFile;

impl PlainProperty for TlsCertFile {
    type Value = CString;

    const NAME: &CStr = c"tls-cert-file";
}

impl GetProperty for TlsCertFile {}

impl SetProperty for TlsCertFile {}

pub struct TlsKeyFile;

impl PlainProperty for TlsKeyFile {
    type Value = CString;

    const NAME: &CStr = c"tls-key-file";
}

impl GetProperty for TlsKeyFile {}

impl SetProperty for TlsKeyFile {}

pub struct NetworkTimeout;

impl PlainProperty for NetworkTimeout {
    type Value = f64;

    const NAME: &CStr = c"network-timeout";
}

impl GetProperty for NetworkTimeout {}

impl SetProperty for NetworkTimeout {}

pub struct HttpProxy;

impl PlainProperty for HttpProxy {
    type Value = CString;

    const NAME: &CStr = c"http-proxy";
}

impl GetProperty for HttpProxy {}

impl SetProperty for HttpProxy {}

pub struct StreamLavfO;

impl PlainProperty for StreamLavfO {
    // type: Key/value list
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"stream-lavf-o";
}

impl GetProperty for StreamLavfO {}

impl SetProperty for StreamLavfO {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Deinterlace {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "auto")]
    Auto,
}

impl PlainProperty for Deinterlace {
    type Value = Self;

    const NAME: &CStr = c"deinterlace";
}

impl GetProperty for Deinterlace {}

impl SetProperty for Deinterlace {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeinterlaceFieldParity {
    #[serde(rename = "tff")]
    Tff,
    #[serde(rename = "bff")]
    Bff,
    #[serde(rename = "auto")]
    Auto,
}

impl PlainProperty for DeinterlaceFieldParity {
    type Value = Self;

    const NAME: &CStr = c"deinterlace-field-parity";
}

impl GetProperty for DeinterlaceFieldParity {}

impl SetProperty for DeinterlaceFieldParity {}

pub struct CorrectPts;

impl PlainProperty for CorrectPts {
    type Value = bool;

    const NAME: &CStr = c"correct-pts";
}

impl GetProperty for CorrectPts {}

impl SetProperty for CorrectPts {}

pub struct ContainerFpsOverride;

impl PlainProperty for ContainerFpsOverride {
    type Value = f64;

    const NAME: &CStr = c"container-fps-override";
}

impl GetProperty for ContainerFpsOverride {}

impl SetProperty for ContainerFpsOverride {}

pub struct Ad;

impl PlainProperty for Ad {
    type Value = CString;

    const NAME: &CStr = c"ad";
}

impl GetProperty for Ad {}

impl SetProperty for Ad {}

pub struct Vd;

impl PlainProperty for Vd {
    type Value = CString;

    const NAME: &CStr = c"vd";
}

impl GetProperty for Vd {}

impl SetProperty for Vd {}

pub struct AudioSpdif;

impl PlainProperty for AudioSpdif {
    type Value = CString;

    const NAME: &CStr = c"audio-spdif";
}

impl GetProperty for AudioSpdif {}

impl SetProperty for AudioSpdif {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VideoRotate {
    #[serde(rename = "no")]
    No,
    #[serde(untagged)]
    Degrees(i64),
}

impl PlainProperty for VideoRotate {
    type Value = Self;

    const NAME: &CStr = c"video-rotate";
}

impl GetProperty for VideoRotate {}

impl SetProperty for VideoRotate {}

pub struct VideoAspectOverride;

impl PlainProperty for VideoAspectOverride {
    type Value = f64;

    const NAME: &CStr = c"video-aspect-override";
}

impl GetProperty for VideoAspectOverride {}

impl SetProperty for VideoAspectOverride {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VideoAspectMethod {
    #[serde(rename = "bitstream")]
    Bitstream,
    #[serde(rename = "container")]
    Container,
    #[serde(rename = "ignore")]
    Ignore,
}

impl PlainProperty for VideoAspectMethod {
    type Value = Self;

    const NAME: &CStr = c"video-aspect-method";
}

impl GetProperty for VideoAspectMethod {}

impl SetProperty for VideoAspectMethod {}

pub struct VideoReversalBuffer;

impl PlainProperty for VideoReversalBuffer {
    type Value = i64;

    const NAME: &CStr = c"video-reversal-buffer";
}

impl GetProperty for VideoReversalBuffer {}

impl SetProperty for VideoReversalBuffer {}

pub struct AudioReversalBuffer;

impl PlainProperty for AudioReversalBuffer {
    type Value = i64;

    const NAME: &CStr = c"audio-reversal-buffer";
}

impl GetProperty for AudioReversalBuffer {}

impl SetProperty for AudioReversalBuffer {}

pub struct VdQueueEnable;

impl PlainProperty for VdQueueEnable {
    type Value = bool;

    const NAME: &CStr = c"vd-queue-enable";
}

impl GetProperty for VdQueueEnable {}

impl SetProperty for VdQueueEnable {}

pub struct VdQueueMaxSecs;

impl PlainProperty for VdQueueMaxSecs {
    type Value = f64;

    const NAME: &CStr = c"vd-queue-max-secs";
}

impl GetProperty for VdQueueMaxSecs {}

impl SetProperty for VdQueueMaxSecs {}

pub struct VdQueueMaxBytes;

impl PlainProperty for VdQueueMaxBytes {
    type Value = i64;

    const NAME: &CStr = c"vd-queue-max-bytes";
}

impl GetProperty for VdQueueMaxBytes {}

impl SetProperty for VdQueueMaxBytes {}

pub struct VdQueueMaxSamples;

impl PlainProperty for VdQueueMaxSamples {
    type Value = i64;

    const NAME: &CStr = c"vd-queue-max-samples";
}

impl GetProperty for VdQueueMaxSamples {}

impl SetProperty for VdQueueMaxSamples {}

pub struct AdQueueEnable;

impl PlainProperty for AdQueueEnable {
    type Value = bool;

    const NAME: &CStr = c"ad-queue-enable";
}

impl GetProperty for AdQueueEnable {}

impl SetProperty for AdQueueEnable {}

pub struct AdQueueMaxSecs;

impl PlainProperty for AdQueueMaxSecs {
    type Value = f64;

    const NAME: &CStr = c"ad-queue-max-secs";
}

impl GetProperty for AdQueueMaxSecs {}

impl SetProperty for AdQueueMaxSecs {}

pub struct AdQueueMaxBytes;

impl PlainProperty for AdQueueMaxBytes {
    type Value = i64;

    const NAME: &CStr = c"ad-queue-max-bytes";
}

impl GetProperty for AdQueueMaxBytes {}

impl SetProperty for AdQueueMaxBytes {}

pub struct AdQueueMaxSamples;

impl PlainProperty for AdQueueMaxSamples {
    type Value = i64;

    const NAME: &CStr = c"ad-queue-max-samples";
}

impl GetProperty for AdQueueMaxSamples {}

impl SetProperty for AdQueueMaxSamples {}

pub struct VdLavcFast;

impl PlainProperty for VdLavcFast {
    type Value = bool;

    const NAME: &CStr = c"vd-lavc-fast";
}

impl GetProperty for VdLavcFast {}

impl SetProperty for VdLavcFast {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VdLavcFilmGrain {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "cpu")]
    Cpu,
    #[serde(rename = "gpu")]
    Gpu,
}

impl PlainProperty for VdLavcFilmGrain {
    type Value = Self;

    const NAME: &CStr = c"vd-lavc-film-grain";
}

impl GetProperty for VdLavcFilmGrain {}

impl SetProperty for VdLavcFilmGrain {}

pub struct VdLavcShowAll;

impl PlainProperty for VdLavcShowAll {
    type Value = bool;

    const NAME: &CStr = c"vd-lavc-show-all";
}

impl GetProperty for VdLavcShowAll {}

impl SetProperty for VdLavcShowAll {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VdLavcSkiploopfilter {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "nonref")]
    Nonref,
    #[serde(rename = "bidir")]
    Bidir,
    #[serde(rename = "nonkey")]
    Nonkey,
    #[serde(rename = "all")]
    All,
}

impl PlainProperty for VdLavcSkiploopfilter {
    type Value = Self;

    const NAME: &CStr = c"vd-lavc-skiploopfilter";
}

impl GetProperty for VdLavcSkiploopfilter {}

impl SetProperty for VdLavcSkiploopfilter {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VdLavcSkipidct {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "nonref")]
    Nonref,
    #[serde(rename = "bidir")]
    Bidir,
    #[serde(rename = "nonkey")]
    Nonkey,
    #[serde(rename = "all")]
    All,
}

impl PlainProperty for VdLavcSkipidct {
    type Value = Self;

    const NAME: &CStr = c"vd-lavc-skipidct";
}

impl GetProperty for VdLavcSkipidct {}

impl SetProperty for VdLavcSkipidct {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VdLavcSkipframe {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "nonref")]
    Nonref,
    #[serde(rename = "bidir")]
    Bidir,
    #[serde(rename = "nonkey")]
    Nonkey,
    #[serde(rename = "all")]
    All,
}

impl PlainProperty for VdLavcSkipframe {
    type Value = Self;

    const NAME: &CStr = c"vd-lavc-skipframe";
}

impl GetProperty for VdLavcSkipframe {}

impl SetProperty for VdLavcSkipframe {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VdLavcFramedrop {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "nonref")]
    Nonref,
    #[serde(rename = "bidir")]
    Bidir,
    #[serde(rename = "nonkey")]
    Nonkey,
    #[serde(rename = "all")]
    All,
}

impl PlainProperty for VdLavcFramedrop {
    type Value = Self;

    const NAME: &CStr = c"vd-lavc-framedrop";
}

impl GetProperty for VdLavcFramedrop {}

impl SetProperty for VdLavcFramedrop {}

pub struct VdLavcThreads;

impl PlainProperty for VdLavcThreads {
    type Value = i64;

    const NAME: &CStr = c"vd-lavc-threads";
}

impl GetProperty for VdLavcThreads {}

impl SetProperty for VdLavcThreads {}

pub struct VdLavcBitexact;

impl PlainProperty for VdLavcBitexact {
    type Value = bool;

    const NAME: &CStr = c"vd-lavc-bitexact";
}

impl GetProperty for VdLavcBitexact {}

impl SetProperty for VdLavcBitexact {}

pub struct VdLavcAssumeOldX264;

impl PlainProperty for VdLavcAssumeOldX264 {
    type Value = bool;

    const NAME: &CStr = c"vd-lavc-assume-old-x264";
}

impl GetProperty for VdLavcAssumeOldX264 {}

impl SetProperty for VdLavcAssumeOldX264 {}

pub struct VdLavcCheckHwProfile;

impl PlainProperty for VdLavcCheckHwProfile {
    type Value = bool;

    const NAME: &CStr = c"vd-lavc-check-hw-profile";
}

impl GetProperty for VdLavcCheckHwProfile {}

impl SetProperty for VdLavcCheckHwProfile {}

pub struct VdLavcO;

impl PlainProperty for VdLavcO {
    // type: Key/value list
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"vd-lavc-o";
}

impl GetProperty for VdLavcO {}

impl SetProperty for VdLavcO {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VdLavcDr {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
}

impl PlainProperty for VdLavcDr {
    type Value = Self;

    const NAME: &CStr = c"vd-lavc-dr";
}

impl GetProperty for VdLavcDr {}

impl SetProperty for VdLavcDr {}

pub struct VdApplyCropping;

impl PlainProperty for VdApplyCropping {
    type Value = bool;

    const NAME: &CStr = c"vd-apply-cropping";
}

impl GetProperty for VdApplyCropping {}

impl SetProperty for VdApplyCropping {}

pub struct AdLavcAc3Drc;

impl PlainProperty for AdLavcAc3Drc {
    type Value = f32;

    const NAME: &CStr = c"ad-lavc-ac3drc";
}

impl GetProperty for AdLavcAc3Drc {}

impl SetProperty for AdLavcAc3Drc {}

pub struct AdLavcDownmix;

impl PlainProperty for AdLavcDownmix {
    type Value = bool;

    const NAME: &CStr = c"ad-lavc-downmix";
}

impl GetProperty for AdLavcDownmix {}

impl SetProperty for AdLavcDownmix {}

pub struct AdLavcThreads;

impl PlainProperty for AdLavcThreads {
    type Value = i64;

    const NAME: &CStr = c"ad-lavc-threads";
}

impl GetProperty for AdLavcThreads {}

impl SetProperty for AdLavcThreads {}

pub struct AdLavcO;

impl PlainProperty for AdLavcO {
    // type: Key/value list
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"ad-lavc-o";
}

impl GetProperty for AdLavcO {}

impl SetProperty for AdLavcO {}

pub struct Hwdec;

impl PlainProperty for Hwdec {
    type Value = Vec<CString>;

    const NAME: &CStr = c"hwdec";
}

impl GetProperty for Hwdec {}

impl SetProperty for Hwdec {}

pub struct HwdecCodecs;

impl PlainProperty for HwdecCodecs {
    type Value = CString;

    const NAME: &CStr = c"hwdec-codecs";
}

impl GetProperty for HwdecCodecs {}

impl SetProperty for HwdecCodecs {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HwdecExtraFrames {
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Frames(i64),
}

impl PlainProperty for HwdecExtraFrames {
    type Value = Self;

    const NAME: &CStr = c"hwdec-extra-frames";
}

impl GetProperty for HwdecExtraFrames {}

impl SetProperty for HwdecExtraFrames {}

pub struct HwdecImageFormat;

impl PlainProperty for HwdecImageFormat {
    // type: Image format
    // default_value: Some(String("no"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"hwdec-image-format";
}

impl GetProperty for HwdecImageFormat {}

impl SetProperty for HwdecImageFormat {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HwdecSoftwareFallback {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(untagged)]
    AfterFrames(i64),
}

impl PlainProperty for HwdecSoftwareFallback {
    type Value = Self;

    const NAME: &CStr = c"hwdec-software-fallback";
}

impl GetProperty for HwdecSoftwareFallback {}

impl SetProperty for HwdecSoftwareFallback {}

pub struct HwdecThreads;

impl PlainProperty for HwdecThreads {
    type Value = i64;

    const NAME: &CStr = c"hwdec-threads";
}

impl GetProperty for HwdecThreads {}

impl SetProperty for HwdecThreads {}

pub struct DemuxerLavfProbesize;

impl PlainProperty for DemuxerLavfProbesize {
    type Value = i64;

    const NAME: &CStr = c"demuxer-lavf-probesize";
}

impl GetProperty for DemuxerLavfProbesize {}

impl SetProperty for DemuxerLavfProbesize {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DemuxerLavfProbeInfo {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "nostreams")]
    Nostreams,
}

impl PlainProperty for DemuxerLavfProbeInfo {
    type Value = Self;

    const NAME: &CStr = c"demuxer-lavf-probe-info";
}

impl GetProperty for DemuxerLavfProbeInfo {}

impl SetProperty for DemuxerLavfProbeInfo {}

pub struct DemuxerLavfFormat;

impl PlainProperty for DemuxerLavfFormat {
    type Value = CString;

    const NAME: &CStr = c"demuxer-lavf-format";
}

impl GetProperty for DemuxerLavfFormat {}

impl SetProperty for DemuxerLavfFormat {}

pub struct DemuxerLavfAnalyzeduration;

impl PlainProperty for DemuxerLavfAnalyzeduration {
    type Value = f32;

    const NAME: &CStr = c"demuxer-lavf-analyzeduration";
}

impl GetProperty for DemuxerLavfAnalyzeduration {}

impl SetProperty for DemuxerLavfAnalyzeduration {}

pub struct DemuxerLavfBuffersize;

impl PlainProperty for DemuxerLavfBuffersize {
    type Value = i64;

    const NAME: &CStr = c"demuxer-lavf-buffersize";
}

impl GetProperty for DemuxerLavfBuffersize {}

impl SetProperty for DemuxerLavfBuffersize {}

pub struct DemuxerLavfAllowMimetype;

impl PlainProperty for DemuxerLavfAllowMimetype {
    type Value = bool;

    const NAME: &CStr = c"demuxer-lavf-allow-mimetype";
}

impl GetProperty for DemuxerLavfAllowMimetype {}

impl SetProperty for DemuxerLavfAllowMimetype {}

pub struct DemuxerLavfProbescore;

impl PlainProperty for DemuxerLavfProbescore {
    type Value = i64;

    const NAME: &CStr = c"demuxer-lavf-probescore";
}

impl GetProperty for DemuxerLavfProbescore {}

impl SetProperty for DemuxerLavfProbescore {}

pub struct DemuxerLavfHacks;

impl PlainProperty for DemuxerLavfHacks {
    type Value = bool;

    const NAME: &CStr = c"demuxer-lavf-hacks";
}

impl GetProperty for DemuxerLavfHacks {}

impl SetProperty for DemuxerLavfHacks {}

pub struct DemuxerLavfO;

impl PlainProperty for DemuxerLavfO {
    // type: Key/value list
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"demuxer-lavf-o";
}

impl GetProperty for DemuxerLavfO {}

impl SetProperty for DemuxerLavfO {}

pub struct SubCodepage;

impl PlainProperty for SubCodepage {
    type Value = CString;

    const NAME: &CStr = c"sub-codepage";
}

impl GetProperty for SubCodepage {}

impl SetProperty for SubCodepage {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RtspTransport {
    #[serde(rename = "lavf")]
    Lavf,
    #[serde(rename = "udp")]
    Udp,
    #[serde(rename = "tcp")]
    Tcp,
    #[serde(rename = "http")]
    Http,
    #[serde(rename = "udp_multicast")]
    UdpMulticast,
}

impl PlainProperty for RtspTransport {
    type Value = Self;

    const NAME: &CStr = c"rtsp-transport";
}

impl GetProperty for RtspTransport {}

impl SetProperty for RtspTransport {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DemuxerLavfLinearizeTimestamps {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "yes")]
    Yes,
}

impl PlainProperty for DemuxerLavfLinearizeTimestamps {
    type Value = Self;

    const NAME: &CStr = c"demuxer-lavf-linearize-timestamps";
}

impl GetProperty for DemuxerLavfLinearizeTimestamps {}

impl SetProperty for DemuxerLavfLinearizeTimestamps {}

pub struct DemuxerLavfPropagateOpts;

impl PlainProperty for DemuxerLavfPropagateOpts {
    type Value = bool;

    const NAME: &CStr = c"demuxer-lavf-propagate-opts";
}

impl GetProperty for DemuxerLavfPropagateOpts {}

impl SetProperty for DemuxerLavfPropagateOpts {}

pub struct DemuxerRawaudioChannels;

impl PlainProperty for DemuxerRawaudioChannels {
    // type: Audio channels or channel map
    // default_value: Some(String("stereo"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"demuxer-rawaudio-channels";
}

impl GetProperty for DemuxerRawaudioChannels {}

impl SetProperty for DemuxerRawaudioChannels {}

pub struct DemuxerRawaudioRate;

impl PlainProperty for DemuxerRawaudioRate {
    type Value = i64;

    const NAME: &CStr = c"demuxer-rawaudio-rate";
}

impl GetProperty for DemuxerRawaudioRate {}

impl SetProperty for DemuxerRawaudioRate {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DemuxerRawaudioFormat {
    #[serde(rename = "u8")]
    U8,
    #[serde(rename = "s8")]
    S8,
    #[serde(rename = "u16le")]
    U16Le,
    #[serde(rename = "u16be")]
    U16Be,
    #[serde(rename = "s16le")]
    S16Le,
    #[serde(rename = "s16be")]
    S16Be,
    #[serde(rename = "u24le")]
    U24Le,
    #[serde(rename = "u24be")]
    U24Be,
    #[serde(rename = "s24le")]
    S24Le,
    #[serde(rename = "s24be")]
    S24Be,
    #[serde(rename = "u32le")]
    U32Le,
    #[serde(rename = "u32be")]
    U32Be,
    #[serde(rename = "s32le")]
    S32Le,
    #[serde(rename = "s32be")]
    S32Be,
    #[serde(rename = "floatle")]
    Floatle,
    #[serde(rename = "floatbe")]
    Floatbe,
    #[serde(rename = "doublele")]
    Doublele,
    #[serde(rename = "doublebe")]
    Doublebe,
    #[serde(rename = "u16")]
    U16,
    #[serde(rename = "s16")]
    S16,
    #[serde(rename = "u24")]
    U24,
    #[serde(rename = "s24")]
    S24,
    #[serde(rename = "u32")]
    U32,
    #[serde(rename = "s32")]
    S32,
    #[serde(rename = "float")]
    Float,
    #[serde(rename = "double")]
    Double,
}

impl PlainProperty for DemuxerRawaudioFormat {
    type Value = Self;

    const NAME: &CStr = c"demuxer-rawaudio-format";
}

impl GetProperty for DemuxerRawaudioFormat {}

impl SetProperty for DemuxerRawaudioFormat {}

pub struct DemuxerRawvideoW;

impl PlainProperty for DemuxerRawvideoW {
    type Value = i64;

    const NAME: &CStr = c"demuxer-rawvideo-w";
}

impl GetProperty for DemuxerRawvideoW {}

impl SetProperty for DemuxerRawvideoW {}

pub struct DemuxerRawvideoH;

impl PlainProperty for DemuxerRawvideoH {
    type Value = i64;

    const NAME: &CStr = c"demuxer-rawvideo-h";
}

impl GetProperty for DemuxerRawvideoH {}

impl SetProperty for DemuxerRawvideoH {}

pub struct DemuxerRawvideoFormat;

impl PlainProperty for DemuxerRawvideoFormat {
    // type: FourCC
    // default_value: Some(String("30323449"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"demuxer-rawvideo-format";
}

impl GetProperty for DemuxerRawvideoFormat {}

impl SetProperty for DemuxerRawvideoFormat {}

pub struct DemuxerRawvideoMpFormat;

impl PlainProperty for DemuxerRawvideoMpFormat {
    // type: Image format
    // default_value: Some(String("no"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"demuxer-rawvideo-mp-format";
}

impl GetProperty for DemuxerRawvideoMpFormat {}

impl SetProperty for DemuxerRawvideoMpFormat {}

pub struct DemuxerRawvideoCodec;

impl PlainProperty for DemuxerRawvideoCodec {
    type Value = CString;

    const NAME: &CStr = c"demuxer-rawvideo-codec";
}

impl GetProperty for DemuxerRawvideoCodec {}

impl SetProperty for DemuxerRawvideoCodec {}

pub struct DemuxerRawvideoFps;

impl PlainProperty for DemuxerRawvideoFps {
    type Value = f32;

    const NAME: &CStr = c"demuxer-rawvideo-fps";
}

impl GetProperty for DemuxerRawvideoFps {}

impl SetProperty for DemuxerRawvideoFps {}

pub struct DemuxerRawvideoSize;

impl PlainProperty for DemuxerRawvideoSize {
    type Value = i64;

    const NAME: &CStr = c"demuxer-rawvideo-size";
}

impl GetProperty for DemuxerRawvideoSize {}

impl SetProperty for DemuxerRawvideoSize {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DirectoryMode {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "lazy")]
    Lazy,
    #[serde(rename = "recursive")]
    Recursive,
    #[serde(rename = "ignore")]
    Ignore,
}

impl PlainProperty for DirectoryMode {
    type Value = Self;

    const NAME: &CStr = c"directory-mode";
}

impl GetProperty for DirectoryMode {}

impl SetProperty for DirectoryMode {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DemuxerMkvSubtitlePreroll {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "index")]
    Index,
}

impl PlainProperty for DemuxerMkvSubtitlePreroll {
    type Value = Self;

    const NAME: &CStr = c"demuxer-mkv-subtitle-preroll";
}

impl GetProperty for DemuxerMkvSubtitlePreroll {}

impl SetProperty for DemuxerMkvSubtitlePreroll {}

pub struct DemuxerMkvSubtitlePrerollSecs;

impl PlainProperty for DemuxerMkvSubtitlePrerollSecs {
    type Value = f64;

    const NAME: &CStr = c"demuxer-mkv-subtitle-preroll-secs";
}

impl GetProperty for DemuxerMkvSubtitlePrerollSecs {}

impl SetProperty for DemuxerMkvSubtitlePrerollSecs {}

pub struct DemuxerMkvSubtitlePrerollSecsIndex;

impl PlainProperty for DemuxerMkvSubtitlePrerollSecsIndex {
    type Value = f64;

    const NAME: &CStr = c"demuxer-mkv-subtitle-preroll-secs-index";
}

impl GetProperty for DemuxerMkvSubtitlePrerollSecsIndex {}

impl SetProperty for DemuxerMkvSubtitlePrerollSecsIndex {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DemuxerMkvProbeVideoDuration {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "full")]
    Full,
}

impl PlainProperty for DemuxerMkvProbeVideoDuration {
    type Value = Self;

    const NAME: &CStr = c"demuxer-mkv-probe-video-duration";
}

impl GetProperty for DemuxerMkvProbeVideoDuration {}

impl SetProperty for DemuxerMkvProbeVideoDuration {}

pub struct DemuxerMkvProbeStartTime;

impl PlainProperty for DemuxerMkvProbeStartTime {
    type Value = bool;

    const NAME: &CStr = c"demuxer-mkv-probe-start-time";
}

impl GetProperty for DemuxerMkvProbeStartTime {}

impl SetProperty for DemuxerMkvProbeStartTime {}

pub struct DemuxerMkvCropCompat;

impl PlainProperty for DemuxerMkvCropCompat {
    type Value = bool;

    const NAME: &CStr = c"demuxer-mkv-crop-compat";
}

impl GetProperty for DemuxerMkvCropCompat {}

impl SetProperty for DemuxerMkvCropCompat {}

pub struct SubFps;

impl PlainProperty for SubFps {
    type Value = f32;

    const NAME: &CStr = c"sub-fps";
}

impl GetProperty for SubFps {}

impl SetProperty for SubFps {}

pub struct SubSpeed;

impl PlainProperty for SubSpeed {
    type Value = f32;

    const NAME: &CStr = c"sub-speed";
}

impl GetProperty for SubSpeed {}

impl SetProperty for SubSpeed {}

pub struct SubForcedEventsOnly;

impl PlainProperty for SubForcedEventsOnly {
    type Value = bool;

    const NAME: &CStr = c"sub-forced-events-only";
}

impl GetProperty for SubForcedEventsOnly {}

impl SetProperty for SubForcedEventsOnly {}

pub struct StretchDvdSubs;

impl PlainProperty for StretchDvdSubs {
    type Value = bool;

    const NAME: &CStr = c"stretch-dvd-subs";
}

impl GetProperty for StretchDvdSubs {}

impl SetProperty for StretchDvdSubs {}

pub struct StretchImageSubsToScreen;

impl PlainProperty for StretchImageSubsToScreen {
    type Value = bool;

    const NAME: &CStr = c"stretch-image-subs-to-screen";
}

impl GetProperty for StretchImageSubsToScreen {}

impl SetProperty for StretchImageSubsToScreen {}

pub struct ImageSubsVideoResolution;

impl PlainProperty for ImageSubsVideoResolution {
    type Value = bool;

    const NAME: &CStr = c"image-subs-video-resolution";
}

impl GetProperty for ImageSubsVideoResolution {}

impl SetProperty for ImageSubsVideoResolution {}

pub struct SubFixTiming;

impl PlainProperty for SubFixTiming {
    type Value = bool;

    const NAME: &CStr = c"sub-fix-timing";
}

impl GetProperty for SubFixTiming {}

impl SetProperty for SubFixTiming {}

pub struct SubFixTimingThreshold;

impl PlainProperty for SubFixTimingThreshold {
    type Value = i64;

    const NAME: &CStr = c"sub-fix-timing-threshold";
}

impl GetProperty for SubFixTimingThreshold {}

impl SetProperty for SubFixTimingThreshold {}

pub struct SubFixTimingKeep;

impl PlainProperty for SubFixTimingKeep {
    type Value = i64;

    const NAME: &CStr = c"sub-fix-timing-keep";
}

impl GetProperty for SubFixTimingKeep {}

impl SetProperty for SubFixTimingKeep {}

pub struct SubStretchDurations;

impl PlainProperty for SubStretchDurations {
    type Value = bool;

    const NAME: &CStr = c"sub-stretch-durations";
}

impl GetProperty for SubStretchDurations {}

impl SetProperty for SubStretchDurations {}

pub struct SubGauss;

impl PlainProperty for SubGauss {
    type Value = f32;

    const NAME: &CStr = c"sub-gauss";
}

impl GetProperty for SubGauss {}

impl SetProperty for SubGauss {}

pub struct SubGray;

impl PlainProperty for SubGray {
    type Value = bool;

    const NAME: &CStr = c"sub-gray";
}

impl GetProperty for SubGray {}

impl SetProperty for SubGray {}

pub struct SubAss;

impl PlainProperty for SubAss {
    type Value = bool;

    const NAME: &CStr = c"sub-ass";
}

impl GetProperty for SubAss {}

impl SetProperty for SubAss {}

pub struct SubScaleSigns;

impl PlainProperty for SubScaleSigns {
    type Value = bool;

    const NAME: &CStr = c"sub-scale-signs";
}

impl GetProperty for SubScaleSigns {}

impl SetProperty for SubScaleSigns {}

pub struct SubLineSpacing;

impl PlainProperty for SubLineSpacing {
    type Value = f32;

    const NAME: &CStr = c"sub-line-spacing";
}

impl GetProperty for SubLineSpacing {}

impl SetProperty for SubLineSpacing {}

pub struct SubUseMargins;

impl PlainProperty for SubUseMargins {
    type Value = bool;

    const NAME: &CStr = c"sub-use-margins";
}

impl GetProperty for SubUseMargins {}

impl SetProperty for SubUseMargins {}

pub struct SubAssForceMargins;

impl PlainProperty for SubAssForceMargins {
    type Value = bool;

    const NAME: &CStr = c"sub-ass-force-margins";
}

impl GetProperty for SubAssForceMargins {}

impl SetProperty for SubAssForceMargins {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubAssVsfilterColorCompat {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "basic")]
    Basic,
    #[serde(rename = "full")]
    Full,
    #[serde(rename = "force-601")]
    Force601,
}

impl PlainProperty for SubAssVsfilterColorCompat {
    type Value = Self;

    const NAME: &CStr = c"sub-ass-vsfilter-color-compat";
}

impl GetProperty for SubAssVsfilterColorCompat {}

impl SetProperty for SubAssVsfilterColorCompat {}

pub struct SubVsfilterBidiCompat;

impl PlainProperty for SubVsfilterBidiCompat {
    type Value = bool;

    const NAME: &CStr = c"sub-vsfilter-bidi-compat";
}

impl GetProperty for SubVsfilterBidiCompat {}

impl SetProperty for SubVsfilterBidiCompat {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubAssUseVideoData {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "aspect-ratio")]
    AspectRatio,
    #[serde(rename = "all")]
    All,
}

impl PlainProperty for SubAssUseVideoData {
    type Value = Self;

    const NAME: &CStr = c"sub-ass-use-video-data";
}

impl GetProperty for SubAssUseVideoData {}

impl SetProperty for SubAssUseVideoData {}

pub struct SubAssVideoAspectOverride;

impl PlainProperty for SubAssVideoAspectOverride {
    type Value = f64;

    const NAME: &CStr = c"sub-ass-video-aspect-override";
}

impl GetProperty for SubAssVideoAspectOverride {}

impl SetProperty for SubAssVideoAspectOverride {}

pub struct Embeddedfonts;

impl PlainProperty for Embeddedfonts {
    type Value = bool;

    const NAME: &CStr = c"embeddedfonts";
}

impl GetProperty for Embeddedfonts {}

impl SetProperty for Embeddedfonts {}

pub struct SubAssStyleOverrides;

impl PlainProperty for SubAssStyleOverrides {
    type Value = Vec<CString>;

    const NAME: &CStr = c"sub-ass-style-overrides";
}

impl GetProperty for SubAssStyleOverrides {}

impl SetProperty for SubAssStyleOverrides {}

pub struct SubAssStyles;

impl PlainProperty for SubAssStyles {
    type Value = CString;

    const NAME: &CStr = c"sub-ass-styles";
}

impl GetProperty for SubAssStyles {}

impl SetProperty for SubAssStyles {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubHinting {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "light")]
    Light,
    #[serde(rename = "normal")]
    Normal,
    #[serde(rename = "native")]
    Native,
}

impl PlainProperty for SubHinting {
    type Value = Self;

    const NAME: &CStr = c"sub-hinting";
}

impl GetProperty for SubHinting {}

impl SetProperty for SubHinting {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubShaper {
    #[serde(rename = "simple")]
    Simple,
    #[serde(rename = "complex")]
    Complex,
}

impl PlainProperty for SubShaper {
    type Value = Self;

    const NAME: &CStr = c"sub-shaper";
}

impl GetProperty for SubShaper {}

impl SetProperty for SubShaper {}

pub struct SubAssPruneDelay;

impl PlainProperty for SubAssPruneDelay {
    type Value = f64;

    const NAME: &CStr = c"sub-ass-prune-delay";
}

impl GetProperty for SubAssPruneDelay {}

impl SetProperty for SubAssPruneDelay {}

pub struct SubAssJustify;

impl PlainProperty for SubAssJustify {
    type Value = bool;

    const NAME: &CStr = c"sub-ass-justify";
}

impl GetProperty for SubAssJustify {}

impl SetProperty for SubAssJustify {}

pub struct SubScaleByWindow;

impl PlainProperty for SubScaleByWindow {
    type Value = bool;

    const NAME: &CStr = c"sub-scale-by-window";
}

impl GetProperty for SubScaleByWindow {}

impl SetProperty for SubScaleByWindow {}

pub struct SubScaleWithWindow;

impl PlainProperty for SubScaleWithWindow {
    type Value = bool;

    const NAME: &CStr = c"sub-scale-with-window";
}

impl GetProperty for SubScaleWithWindow {}

impl SetProperty for SubScaleWithWindow {}

pub struct SubAssScaleWithWindow;

impl PlainProperty for SubAssScaleWithWindow {
    type Value = bool;

    const NAME: &CStr = c"sub-ass-scale-with-window";
}

impl GetProperty for SubAssScaleWithWindow {}

impl SetProperty for SubAssScaleWithWindow {}

pub struct SubClearOnSeek;

impl PlainProperty for SubClearOnSeek {
    type Value = bool;

    const NAME: &CStr = c"sub-clear-on-seek";
}

impl GetProperty for SubClearOnSeek {}

impl SetProperty for SubClearOnSeek {}

pub struct TeletextPage;

impl PlainProperty for TeletextPage {
    type Value = i64;

    const NAME: &CStr = c"teletext-page";
}

impl GetProperty for TeletextPage {}

impl SetProperty for TeletextPage {}

pub struct SubPastVideoEnd;

impl PlainProperty for SubPastVideoEnd {
    type Value = bool;

    const NAME: &CStr = c"sub-past-video-end";
}

impl GetProperty for SubPastVideoEnd {}

impl SetProperty for SubPastVideoEnd {}

pub struct SubLavcO;

impl PlainProperty for SubLavcO {
    // type: Key/value list
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"sub-lavc-o";
}

impl GetProperty for SubLavcO {}

impl SetProperty for SubLavcO {}

pub struct SubGlyphLimit;

impl PlainProperty for SubGlyphLimit {
    type Value = i64;

    const NAME: &CStr = c"sub-glyph-limit";
}

impl GetProperty for SubGlyphLimit {}

impl SetProperty for SubGlyphLimit {}

pub struct SubBitmapMaxSize;

impl PlainProperty for SubBitmapMaxSize {
    type Value = i64;

    const NAME: &CStr = c"sub-bitmap-max-size";
}

impl GetProperty for SubBitmapMaxSize {}

impl SetProperty for SubBitmapMaxSize {}

pub struct SubFont;

impl PlainProperty for SubFont {
    type Value = CString;

    const NAME: &CStr = c"sub-font";
}

impl GetProperty for SubFont {}

impl SetProperty for SubFont {}

pub struct SubFontSize;

impl PlainProperty for SubFontSize {
    type Value = f32;

    const NAME: &CStr = c"sub-font-size";
}

impl GetProperty for SubFontSize {}

impl SetProperty for SubFontSize {}

pub struct SubColor;

impl PlainProperty for SubColor {
    type Value = Color;

    const NAME: &CStr = c"sub-color";
}

impl GetProperty for SubColor {}

impl SetProperty for SubColor {}

pub struct SubOutlineColor;

impl PlainProperty for SubOutlineColor {
    type Value = Color;

    const NAME: &CStr = c"sub-outline-color";
}

impl GetProperty for SubOutlineColor {}

impl SetProperty for SubOutlineColor {}

pub struct SubBackColor;

impl PlainProperty for SubBackColor {
    type Value = Color;

    const NAME: &CStr = c"sub-back-color";
}

impl GetProperty for SubBackColor {}

impl SetProperty for SubBackColor {}

pub struct SubOutlineSize;

impl PlainProperty for SubOutlineSize {
    type Value = f32;

    const NAME: &CStr = c"sub-outline-size";
}

impl GetProperty for SubOutlineSize {}

impl SetProperty for SubOutlineSize {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubBorderStyle {
    #[serde(rename = "outline-and-shadow")]
    OutlineAndShadow,
    #[serde(rename = "opaque-box")]
    OpaqueBox,
    #[serde(rename = "background-box")]
    BackgroundBox,
}

impl PlainProperty for SubBorderStyle {
    type Value = Self;

    const NAME: &CStr = c"sub-border-style";
}

impl GetProperty for SubBorderStyle {}

impl SetProperty for SubBorderStyle {}

pub struct SubShadowOffset;

impl PlainProperty for SubShadowOffset {
    type Value = f32;

    const NAME: &CStr = c"sub-shadow-offset";
}

impl GetProperty for SubShadowOffset {}

impl SetProperty for SubShadowOffset {}

pub struct SubSpacing;

impl PlainProperty for SubSpacing {
    type Value = f32;

    const NAME: &CStr = c"sub-spacing";
}

impl GetProperty for SubSpacing {}

impl SetProperty for SubSpacing {}

pub struct SubMarginX;

impl PlainProperty for SubMarginX {
    type Value = i64;

    const NAME: &CStr = c"sub-margin-x";
}

impl GetProperty for SubMarginX {}

impl SetProperty for SubMarginX {}

pub struct SubMarginY;

impl PlainProperty for SubMarginY {
    type Value = i64;

    const NAME: &CStr = c"sub-margin-y";
}

impl GetProperty for SubMarginY {}

impl SetProperty for SubMarginY {}

pub struct SubMarginYOffset;

impl PlainProperty for SubMarginYOffset {
    type Value = i64;

    const NAME: &CStr = c"sub-margin-y-offset";
}

impl GetProperty for SubMarginYOffset {}

impl SetProperty for SubMarginYOffset {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubAlignX {
    #[serde(rename = "left")]
    Left,
    #[serde(rename = "center")]
    Center,
    #[serde(rename = "right")]
    Right,
}

impl PlainProperty for SubAlignX {
    type Value = Self;

    const NAME: &CStr = c"sub-align-x";
}

impl GetProperty for SubAlignX {}

impl SetProperty for SubAlignX {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubAlignY {
    #[serde(rename = "top")]
    Top,
    #[serde(rename = "center")]
    Center,
    #[serde(rename = "bottom")]
    Bottom,
}

impl PlainProperty for SubAlignY {
    type Value = Self;

    const NAME: &CStr = c"sub-align-y";
}

impl GetProperty for SubAlignY {}

impl SetProperty for SubAlignY {}

pub struct SubBlur;

impl PlainProperty for SubBlur {
    type Value = f32;

    const NAME: &CStr = c"sub-blur";
}

impl GetProperty for SubBlur {}

impl SetProperty for SubBlur {}

pub struct SubBold;

impl PlainProperty for SubBold {
    type Value = bool;

    const NAME: &CStr = c"sub-bold";
}

impl GetProperty for SubBold {}

impl SetProperty for SubBold {}

pub struct SubItalic;

impl PlainProperty for SubItalic {
    type Value = bool;

    const NAME: &CStr = c"sub-italic";
}

impl GetProperty for SubItalic {}

impl SetProperty for SubItalic {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubJustify {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "left")]
    Left,
    #[serde(rename = "center")]
    Center,
    #[serde(rename = "right")]
    Right,
}

impl PlainProperty for SubJustify {
    type Value = Self;

    const NAME: &CStr = c"sub-justify";
}

impl GetProperty for SubJustify {}

impl SetProperty for SubJustify {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubFontProvider {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "none")]
    None,
    #[serde(rename = "fontconfig")]
    Fontconfig,
}

impl PlainProperty for SubFontProvider {
    type Value = Self;

    const NAME: &CStr = c"sub-font-provider";
}

impl GetProperty for SubFontProvider {}

impl SetProperty for SubFontProvider {}

pub struct SubFontsDir;

impl PlainProperty for SubFontsDir {
    type Value = CString;

    const NAME: &CStr = c"sub-fonts-dir";
}

impl GetProperty for SubFontsDir {}

impl SetProperty for SubFontsDir {}

pub struct SubDelay;

impl PlainProperty for SubDelay {
    type Value = f64;

    const NAME: &CStr = c"sub-delay";
}

impl GetProperty for SubDelay {}

impl SetProperty for SubDelay {}

pub struct SecondarySubDelay;

impl PlainProperty for SecondarySubDelay {
    type Value = f64;

    const NAME: &CStr = c"secondary-sub-delay";
}

impl GetProperty for SecondarySubDelay {}

impl SetProperty for SecondarySubDelay {}

pub struct SubPos;

impl PlainProperty for SubPos {
    type Value = f32;

    const NAME: &CStr = c"sub-pos";
}

impl GetProperty for SubPos {}

impl SetProperty for SubPos {}

pub struct SecondarySubPos;

impl PlainProperty for SecondarySubPos {
    type Value = f32;

    const NAME: &CStr = c"secondary-sub-pos";
}

impl GetProperty for SecondarySubPos {}

impl SetProperty for SecondarySubPos {}

pub struct SubScale;

impl PlainProperty for SubScale {
    type Value = f32;

    const NAME: &CStr = c"sub-scale";
}

impl GetProperty for SubScale {}

impl SetProperty for SubScale {}

pub struct SecondarySubScale;

impl PlainProperty for SecondarySubScale {
    type Value = f32;

    const NAME: &CStr = c"secondary-sub-scale";
}

impl GetProperty for SecondarySubScale {}

impl SetProperty for SecondarySubScale {}

pub struct SubVisibility;

impl PlainProperty for SubVisibility {
    type Value = bool;

    const NAME: &CStr = c"sub-visibility";
}

impl GetProperty for SubVisibility {}

impl SetProperty for SubVisibility {}

pub struct SecondarySubVisibility;

impl PlainProperty for SecondarySubVisibility {
    type Value = bool;

    const NAME: &CStr = c"secondary-sub-visibility";
}

impl GetProperty for SecondarySubVisibility {}

impl SetProperty for SecondarySubVisibility {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubAssOverride {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "scale")]
    Scale,
    #[serde(rename = "force")]
    Force,
    #[serde(rename = "strip")]
    Strip,
}

impl PlainProperty for SubAssOverride {
    type Value = Self;

    const NAME: &CStr = c"sub-ass-override";
}

impl GetProperty for SubAssOverride {}

impl SetProperty for SubAssOverride {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SecondarySubAssOverride {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "scale")]
    Scale,
    #[serde(rename = "force")]
    Force,
    #[serde(rename = "strip")]
    Strip,
}

impl PlainProperty for SecondarySubAssOverride {
    type Value = Self;

    const NAME: &CStr = c"secondary-sub-ass-override";
}

impl GetProperty for SecondarySubAssOverride {}

impl SetProperty for SecondarySubAssOverride {}

pub struct SubFilterSdh;

impl PlainProperty for SubFilterSdh {
    type Value = bool;

    const NAME: &CStr = c"sub-filter-sdh";
}

impl GetProperty for SubFilterSdh {}

impl SetProperty for SubFilterSdh {}

pub struct SubFilterSdhHarder;

impl PlainProperty for SubFilterSdhHarder {
    type Value = bool;

    const NAME: &CStr = c"sub-filter-sdh-harder";
}

impl GetProperty for SubFilterSdhHarder {}

impl SetProperty for SubFilterSdhHarder {}

pub struct SubFilterSdhEnclosures;

impl PlainProperty for SubFilterSdhEnclosures {
    type Value = Vec<CString>;

    const NAME: &CStr = c"sub-filter-sdh-enclosures";
}

impl GetProperty for SubFilterSdhEnclosures {}

impl SetProperty for SubFilterSdhEnclosures {}

pub struct SubFilterRegexEnable;

impl PlainProperty for SubFilterRegexEnable {
    type Value = bool;

    const NAME: &CStr = c"sub-filter-regex-enable";
}

impl GetProperty for SubFilterRegexEnable {}

impl SetProperty for SubFilterRegexEnable {}

pub struct SubFilterRegexPlain;

impl PlainProperty for SubFilterRegexPlain {
    type Value = bool;

    const NAME: &CStr = c"sub-filter-regex-plain";
}

impl GetProperty for SubFilterRegexPlain {}

impl SetProperty for SubFilterRegexPlain {}

pub struct SubFilterRegex;

impl PlainProperty for SubFilterRegex {
    type Value = Vec<CString>;

    const NAME: &CStr = c"sub-filter-regex";
}

impl GetProperty for SubFilterRegex {}

impl SetProperty for SubFilterRegex {}

pub struct SubFilterJsre;

impl PlainProperty for SubFilterJsre {
    type Value = Vec<CString>;

    const NAME: &CStr = c"sub-filter-jsre";
}

impl GetProperty for SubFilterJsre {}

impl SetProperty for SubFilterJsre {}

pub struct SubFilterRegexWarn;

impl PlainProperty for SubFilterRegexWarn {
    type Value = bool;

    const NAME: &CStr = c"sub-filter-regex-warn";
}

impl GetProperty for SubFilterRegexWarn {}

impl SetProperty for SubFilterRegexWarn {}

pub struct OsdScale;

impl PlainProperty for OsdScale {
    type Value = f32;

    const NAME: &CStr = c"osd-scale";
}

impl GetProperty for OsdScale {}

impl SetProperty for OsdScale {}

pub struct OsdScaleByWindow;

impl PlainProperty for OsdScaleByWindow {
    type Value = bool;

    const NAME: &CStr = c"osd-scale-by-window";
}

impl GetProperty for OsdScaleByWindow {}

impl SetProperty for OsdScaleByWindow {}

pub struct OsdSelectedColor;

impl PlainProperty for OsdSelectedColor {
    type Value = Color;

    const NAME: &CStr = c"osd-selected-color";
}

impl GetProperty for OsdSelectedColor {}

impl SetProperty for OsdSelectedColor {}

pub struct OsdSelectedOutlineColor;

impl PlainProperty for OsdSelectedOutlineColor {
    type Value = Color;

    const NAME: &CStr = c"osd-selected-outline-color";
}

impl GetProperty for OsdSelectedOutlineColor {}

impl SetProperty for OsdSelectedOutlineColor {}

pub struct ForceRgbaOsdRendering;

impl PlainProperty for ForceRgbaOsdRendering {
    type Value = bool;

    const NAME: &CStr = c"force-rgba-osd-rendering";
}

impl GetProperty for ForceRgbaOsdRendering {}

impl SetProperty for ForceRgbaOsdRendering {}

pub struct OsdPruneDelay;

impl PlainProperty for OsdPruneDelay {
    type Value = f64;

    const NAME: &CStr = c"osd-prune-delay";
}

impl GetProperty for OsdPruneDelay {}

impl SetProperty for OsdPruneDelay {}

pub struct OsdGlyphLimit;

impl PlainProperty for OsdGlyphLimit {
    type Value = i64;

    const NAME: &CStr = c"osd-glyph-limit";
}

impl GetProperty for OsdGlyphLimit {}

impl SetProperty for OsdGlyphLimit {}

pub struct OsdBitmapMaxSize;

impl PlainProperty for OsdBitmapMaxSize {
    type Value = i64;

    const NAME: &CStr = c"osd-bitmap-max-size";
}

impl GetProperty for OsdBitmapMaxSize {}

impl SetProperty for OsdBitmapMaxSize {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OsdShaper {
    #[serde(rename = "simple")]
    Simple,
    #[serde(rename = "complex")]
    Complex,
}

impl PlainProperty for OsdShaper {
    type Value = Self;

    const NAME: &CStr = c"osd-shaper";
}

impl GetProperty for OsdShaper {}

impl SetProperty for OsdShaper {}

pub struct OsdFont;

impl PlainProperty for OsdFont {
    type Value = CString;

    const NAME: &CStr = c"osd-font";
}

impl GetProperty for OsdFont {}

impl SetProperty for OsdFont {}

pub struct OsdFontSize;

impl PlainProperty for OsdFontSize {
    type Value = f32;

    const NAME: &CStr = c"osd-font-size";
}

impl GetProperty for OsdFontSize {}

impl SetProperty for OsdFontSize {}

pub struct OsdColor;

impl PlainProperty for OsdColor {
    type Value = Color;

    const NAME: &CStr = c"osd-color";
}

impl GetProperty for OsdColor {}

impl SetProperty for OsdColor {}

pub struct OsdOutlineColor;

impl PlainProperty for OsdOutlineColor {
    type Value = Color;

    const NAME: &CStr = c"osd-outline-color";
}

impl GetProperty for OsdOutlineColor {}

impl SetProperty for OsdOutlineColor {}

pub struct OsdBackColor;

impl PlainProperty for OsdBackColor {
    type Value = Color;

    const NAME: &CStr = c"osd-back-color";
}

impl GetProperty for OsdBackColor {}

impl SetProperty for OsdBackColor {}

pub struct OsdOutlineSize;

impl PlainProperty for OsdOutlineSize {
    type Value = f32;

    const NAME: &CStr = c"osd-outline-size";
}

impl GetProperty for OsdOutlineSize {}

impl SetProperty for OsdOutlineSize {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OsdBorderStyle {
    #[serde(rename = "outline-and-shadow")]
    OutlineAndShadow,
    #[serde(rename = "opaque-box")]
    OpaqueBox,
    #[serde(rename = "background-box")]
    BackgroundBox,
}

impl PlainProperty for OsdBorderStyle {
    type Value = Self;

    const NAME: &CStr = c"osd-border-style";
}

impl GetProperty for OsdBorderStyle {}

impl SetProperty for OsdBorderStyle {}

pub struct OsdShadowOffset;

impl PlainProperty for OsdShadowOffset {
    type Value = f32;

    const NAME: &CStr = c"osd-shadow-offset";
}

impl GetProperty for OsdShadowOffset {}

impl SetProperty for OsdShadowOffset {}

pub struct OsdSpacing;

impl PlainProperty for OsdSpacing {
    type Value = f32;

    const NAME: &CStr = c"osd-spacing";
}

impl GetProperty for OsdSpacing {}

impl SetProperty for OsdSpacing {}

pub struct OsdMarginX;

impl PlainProperty for OsdMarginX {
    type Value = i64;

    const NAME: &CStr = c"osd-margin-x";
}

impl GetProperty for OsdMarginX {}

impl SetProperty for OsdMarginX {}

pub struct OsdMarginY;

impl PlainProperty for OsdMarginY {
    type Value = i64;

    const NAME: &CStr = c"osd-margin-y";
}

impl GetProperty for OsdMarginY {}

impl SetProperty for OsdMarginY {}

pub struct OsdMarginYOffset;

impl PlainProperty for OsdMarginYOffset {
    type Value = i64;

    const NAME: &CStr = c"osd-margin-y-offset";
}

impl GetProperty for OsdMarginYOffset {}

impl SetProperty for OsdMarginYOffset {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OsdAlignX {
    #[serde(rename = "left")]
    Left,
    #[serde(rename = "center")]
    Center,
    #[serde(rename = "right")]
    Right,
}

impl PlainProperty for OsdAlignX {
    type Value = Self;

    const NAME: &CStr = c"osd-align-x";
}

impl GetProperty for OsdAlignX {}

impl SetProperty for OsdAlignX {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OsdAlignY {
    #[serde(rename = "top")]
    Top,
    #[serde(rename = "center")]
    Center,
    #[serde(rename = "bottom")]
    Bottom,
}

impl PlainProperty for OsdAlignY {
    type Value = Self;

    const NAME: &CStr = c"osd-align-y";
}

impl GetProperty for OsdAlignY {}

impl SetProperty for OsdAlignY {}

pub struct OsdBlur;

impl PlainProperty for OsdBlur {
    type Value = f32;

    const NAME: &CStr = c"osd-blur";
}

impl GetProperty for OsdBlur {}

impl SetProperty for OsdBlur {}

pub struct OsdBold;

impl PlainProperty for OsdBold {
    type Value = bool;

    const NAME: &CStr = c"osd-bold";
}

impl GetProperty for OsdBold {}

impl SetProperty for OsdBold {}

pub struct OsdItalic;

impl PlainProperty for OsdItalic {
    type Value = bool;

    const NAME: &CStr = c"osd-italic";
}

impl GetProperty for OsdItalic {}

impl SetProperty for OsdItalic {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OsdJustify {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "left")]
    Left,
    #[serde(rename = "center")]
    Center,
    #[serde(rename = "right")]
    Right,
}

impl PlainProperty for OsdJustify {
    type Value = Self;

    const NAME: &CStr = c"osd-justify";
}

impl GetProperty for OsdJustify {}

impl SetProperty for OsdJustify {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OsdFontProvider {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "none")]
    None,
    #[serde(rename = "fontconfig")]
    Fontconfig,
}

impl PlainProperty for OsdFontProvider {
    type Value = Self;

    const NAME: &CStr = c"osd-font-provider";
}

impl GetProperty for OsdFontProvider {}

impl SetProperty for OsdFontProvider {}

pub struct OsdFontsDir;

impl PlainProperty for OsdFontsDir {
    type Value = CString;

    const NAME: &CStr = c"osd-fonts-dir";
}

impl GetProperty for OsdFontsDir {}

impl SetProperty for OsdFontsDir {}

pub struct OsdBarAlignX;

impl PlainProperty for OsdBarAlignX {
    type Value = f32;

    const NAME: &CStr = c"osd-bar-align-x";
}

impl GetProperty for OsdBarAlignX {}

impl SetProperty for OsdBarAlignX {}

pub struct OsdBarAlignY;

impl PlainProperty for OsdBarAlignY {
    type Value = f32;

    const NAME: &CStr = c"osd-bar-align-y";
}

impl GetProperty for OsdBarAlignY {}

impl SetProperty for OsdBarAlignY {}

pub struct OsdBarW;

impl PlainProperty for OsdBarW {
    type Value = f32;

    const NAME: &CStr = c"osd-bar-w";
}

impl GetProperty for OsdBarW {}

impl SetProperty for OsdBarW {}

pub struct OsdBarH;

impl PlainProperty for OsdBarH {
    type Value = f32;

    const NAME: &CStr = c"osd-bar-h";
}

impl GetProperty for OsdBarH {}

impl SetProperty for OsdBarH {}

pub struct OsdBarOutlineSize;

impl PlainProperty for OsdBarOutlineSize {
    type Value = f32;

    const NAME: &CStr = c"osd-bar-outline-size";
}

impl GetProperty for OsdBarOutlineSize {}

impl SetProperty for OsdBarOutlineSize {}

pub struct OsdBarMarkerScale;

impl PlainProperty for OsdBarMarkerScale {
    type Value = f32;

    const NAME: &CStr = c"osd-bar-marker-scale";
}

impl GetProperty for OsdBarMarkerScale {}

impl SetProperty for OsdBarMarkerScale {}

pub struct OsdBarMarkerMinSize;

impl PlainProperty for OsdBarMarkerMinSize {
    type Value = f32;

    const NAME: &CStr = c"osd-bar-marker-min-size";
}

impl GetProperty for OsdBarMarkerMinSize {}

impl SetProperty for OsdBarMarkerMinSize {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OsdBarMarkerStyle {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "triangle")]
    Triangle,
    #[serde(rename = "line")]
    Line,
}

impl PlainProperty for OsdBarMarkerStyle {
    type Value = Self;

    const NAME: &CStr = c"osd-bar-marker-style";
}

impl GetProperty for OsdBarMarkerStyle {}

impl SetProperty for OsdBarMarkerStyle {}

pub struct Ao;

impl PlainProperty for Ao {
    // type: Object settings list
    // default_value: Some(Array([]))
    // choices: Some(["pipewire", "pulse", "alsa", "openal", "null", "pcm", "lavc"])
    type Value = ();

    const NAME: &CStr = c"ao";
}

impl GetProperty for Ao {}

impl SetProperty for Ao {}

pub struct AudioDevice;

impl PlainProperty for AudioDevice {
    type Value = CString;

    const NAME: &CStr = c"audio-device";
}

impl GetProperty for AudioDevice {}

impl SetProperty for AudioDevice {}

pub struct AudioClientName;

impl PlainProperty for AudioClientName {
    type Value = CString;

    const NAME: &CStr = c"audio-client-name";
}

impl GetProperty for AudioClientName {}

impl SetProperty for AudioClientName {}

pub struct AudioBuffer;

impl PlainProperty for AudioBuffer {
    type Value = f64;

    const NAME: &CStr = c"audio-buffer";
}

impl GetProperty for AudioBuffer {}

impl SetProperty for AudioBuffer {}

pub struct AudioSetMediaRole;

impl PlainProperty for AudioSetMediaRole {
    type Value = bool;

    const NAME: &CStr = c"audio-set-media-role";
}

impl GetProperty for AudioSetMediaRole {}

impl SetProperty for AudioSetMediaRole {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PipewireBuffer {
    #[serde(rename = "native")]
    Native,
    #[serde(untagged)]
    Ms(i64),
}

impl PlainProperty for PipewireBuffer {
    type Value = Self;

    const NAME: &CStr = c"pipewire-buffer";
}

impl GetProperty for PipewireBuffer {}

impl SetProperty for PipewireBuffer {}

pub struct PipewireRemote;

impl PlainProperty for PipewireRemote {
    type Value = CString;

    const NAME: &CStr = c"pipewire-remote";
}

impl GetProperty for PipewireRemote {}

impl SetProperty for PipewireRemote {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PipewireVolumeMode {
    #[serde(rename = "channel")]
    Channel,
    #[serde(rename = "global")]
    Global,
}

impl PlainProperty for PipewireVolumeMode {
    type Value = Self;

    const NAME: &CStr = c"pipewire-volume-mode";
}

impl GetProperty for PipewireVolumeMode {}

impl SetProperty for PipewireVolumeMode {}

pub struct PulseHost;

impl PlainProperty for PulseHost {
    type Value = CString;

    const NAME: &CStr = c"pulse-host";
}

impl GetProperty for PulseHost {}

impl SetProperty for PulseHost {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PulseBuffer {
    #[serde(rename = "native")]
    Native,
    #[serde(untagged)]
    Ms(i64),
}

impl PlainProperty for PulseBuffer {
    type Value = Self;

    const NAME: &CStr = c"pulse-buffer";
}

impl GetProperty for PulseBuffer {}

impl SetProperty for PulseBuffer {}

pub struct PulseLatencyHacks;

impl PlainProperty for PulseLatencyHacks {
    type Value = bool;

    const NAME: &CStr = c"pulse-latency-hacks";
}

impl GetProperty for PulseLatencyHacks {}

impl SetProperty for PulseLatencyHacks {}

pub struct PulseAllowSuspended;

impl PlainProperty for PulseAllowSuspended {
    type Value = bool;

    const NAME: &CStr = c"pulse-allow-suspended";
}

impl GetProperty for PulseAllowSuspended {}

impl SetProperty for PulseAllowSuspended {}

pub struct AlsaResample;

impl PlainProperty for AlsaResample {
    type Value = bool;

    const NAME: &CStr = c"alsa-resample";
}

impl GetProperty for AlsaResample {}

impl SetProperty for AlsaResample {}

pub struct AlsaMixerDevice;

impl PlainProperty for AlsaMixerDevice {
    type Value = CString;

    const NAME: &CStr = c"alsa-mixer-device";
}

impl GetProperty for AlsaMixerDevice {}

impl SetProperty for AlsaMixerDevice {}

pub struct AlsaMixerName;

impl PlainProperty for AlsaMixerName {
    type Value = CString;

    const NAME: &CStr = c"alsa-mixer-name";
}

impl GetProperty for AlsaMixerName {}

impl SetProperty for AlsaMixerName {}

pub struct AlsaMixerIndex;

impl PlainProperty for AlsaMixerIndex {
    type Value = i64;

    const NAME: &CStr = c"alsa-mixer-index";
}

impl GetProperty for AlsaMixerIndex {}

impl SetProperty for AlsaMixerIndex {}

pub struct AlsaNonInterleaved;

impl PlainProperty for AlsaNonInterleaved {
    type Value = bool;

    const NAME: &CStr = c"alsa-non-interleaved";
}

impl GetProperty for AlsaNonInterleaved {}

impl SetProperty for AlsaNonInterleaved {}

pub struct AlsaIgnoreChmap;

impl PlainProperty for AlsaIgnoreChmap {
    type Value = bool;

    const NAME: &CStr = c"alsa-ignore-chmap";
}

impl GetProperty for AlsaIgnoreChmap {}

impl SetProperty for AlsaIgnoreChmap {}

pub struct AlsaBufferTime;

impl PlainProperty for AlsaBufferTime {
    type Value = i64;

    const NAME: &CStr = c"alsa-buffer-time";
}

impl GetProperty for AlsaBufferTime {}

impl SetProperty for AlsaBufferTime {}

pub struct AlsaPeriods;

impl PlainProperty for AlsaPeriods {
    type Value = i64;

    const NAME: &CStr = c"alsa-periods";
}

impl GetProperty for AlsaPeriods {}

impl SetProperty for AlsaPeriods {}

pub struct OpenalNumBuffers;

impl PlainProperty for OpenalNumBuffers {
    type Value = i64;

    const NAME: &CStr = c"openal-num-buffers";
}

impl GetProperty for OpenalNumBuffers {}

impl SetProperty for OpenalNumBuffers {}

pub struct OpenalNumSamples;

impl PlainProperty for OpenalNumSamples {
    type Value = i64;

    const NAME: &CStr = c"openal-num-samples";
}

impl GetProperty for OpenalNumSamples {}

impl SetProperty for OpenalNumSamples {}

pub struct OpenalDirectChannels;

impl PlainProperty for OpenalDirectChannels {
    type Value = bool;

    const NAME: &CStr = c"openal-direct-channels";
}

impl GetProperty for OpenalDirectChannels {}

impl SetProperty for OpenalDirectChannels {}

pub struct AoNullUntimed;

impl PlainProperty for AoNullUntimed {
    type Value = bool;

    const NAME: &CStr = c"ao-null-untimed";
}

impl GetProperty for AoNullUntimed {}

impl SetProperty for AoNullUntimed {}

pub struct AoNullBuffer;

impl PlainProperty for AoNullBuffer {
    type Value = f32;

    const NAME: &CStr = c"ao-null-buffer";
}

impl GetProperty for AoNullBuffer {}

impl SetProperty for AoNullBuffer {}

pub struct AoNullOutburst;

impl PlainProperty for AoNullOutburst {
    type Value = i64;

    const NAME: &CStr = c"ao-null-outburst";
}

impl GetProperty for AoNullOutburst {}

impl SetProperty for AoNullOutburst {}

pub struct AoNullSpeed;

impl PlainProperty for AoNullSpeed {
    type Value = f32;

    const NAME: &CStr = c"ao-null-speed";
}

impl GetProperty for AoNullSpeed {}

impl SetProperty for AoNullSpeed {}

pub struct AoNullLatency;

impl PlainProperty for AoNullLatency {
    type Value = f32;

    const NAME: &CStr = c"ao-null-latency";
}

impl GetProperty for AoNullLatency {}

impl SetProperty for AoNullLatency {}

pub struct AoNullBrokenEof;

impl PlainProperty for AoNullBrokenEof {
    type Value = bool;

    const NAME: &CStr = c"ao-null-broken-eof";
}

impl GetProperty for AoNullBrokenEof {}

impl SetProperty for AoNullBrokenEof {}

pub struct AoNullBrokenDelay;

impl PlainProperty for AoNullBrokenDelay {
    type Value = bool;

    const NAME: &CStr = c"ao-null-broken-delay";
}

impl GetProperty for AoNullBrokenDelay {}

impl SetProperty for AoNullBrokenDelay {}

pub struct AoNullChannelLayouts;

impl PlainProperty for AoNullChannelLayouts {
    // type: Audio channels or channel map
    // default_value: Some(String(""))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"ao-null-channel-layouts";
}

impl GetProperty for AoNullChannelLayouts {}

impl SetProperty for AoNullChannelLayouts {}

pub struct AoNullFormat;

impl PlainProperty for AoNullFormat {
    // type: Audio format
    // default_value: Some(String("no"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"ao-null-format";
}

impl GetProperty for AoNullFormat {}

impl SetProperty for AoNullFormat {}

pub struct AoPcmFile;

impl PlainProperty for AoPcmFile {
    type Value = CString;

    const NAME: &CStr = c"ao-pcm-file";
}

impl GetProperty for AoPcmFile {}

impl SetProperty for AoPcmFile {}

pub struct AoPcmWaveheader;

impl PlainProperty for AoPcmWaveheader {
    type Value = bool;

    const NAME: &CStr = c"ao-pcm-waveheader";
}

impl GetProperty for AoPcmWaveheader {}

impl SetProperty for AoPcmWaveheader {}

pub struct AoPcmAppend;

impl PlainProperty for AoPcmAppend {
    type Value = bool;

    const NAME: &CStr = c"ao-pcm-append";
}

impl GetProperty for AoPcmAppend {}

impl SetProperty for AoPcmAppend {}

pub struct Brightness;

impl PlainProperty for Brightness {
    type Value = f32;

    const NAME: &CStr = c"brightness";
}

impl GetProperty for Brightness {}

impl SetProperty for Brightness {}

pub struct Saturation;

impl PlainProperty for Saturation {
    type Value = f32;

    const NAME: &CStr = c"saturation";
}

impl GetProperty for Saturation {}

impl SetProperty for Saturation {}

pub struct Contrast;

impl PlainProperty for Contrast {
    type Value = f32;

    const NAME: &CStr = c"contrast";
}

impl GetProperty for Contrast {}

impl SetProperty for Contrast {}

pub struct Hue;

impl PlainProperty for Hue {
    type Value = f32;

    const NAME: &CStr = c"hue";
}

impl GetProperty for Hue {}

impl SetProperty for Hue {}

pub struct Gamma;

impl PlainProperty for Gamma {
    type Value = f32;

    const NAME: &CStr = c"gamma";
}

impl GetProperty for Gamma {}

impl SetProperty for Gamma {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VideoOutputLevels {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "limited")]
    Limited,
    #[serde(rename = "full")]
    Full,
}

impl PlainProperty for VideoOutputLevels {
    type Value = Self;

    const NAME: &CStr = c"video-output-levels";
}

impl GetProperty for VideoOutputLevels {}

impl SetProperty for VideoOutputLevels {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScreenshotFormat {
    #[serde(rename = "jpg")]
    Jpg,
    #[serde(rename = "png")]
    Png,
    #[serde(rename = "webp")]
    Webp,
    #[serde(rename = "jxl")]
    Jxl,
    #[serde(rename = "avif")]
    Avif,
}

impl PlainProperty for ScreenshotFormat {
    type Value = Self;

    const NAME: &CStr = c"screenshot-format";
}

impl GetProperty for ScreenshotFormat {}

impl SetProperty for ScreenshotFormat {}

pub struct ScreenshotJpegQuality;

impl PlainProperty for ScreenshotJpegQuality {
    type Value = i64;

    const NAME: &CStr = c"screenshot-jpeg-quality";
}

impl GetProperty for ScreenshotJpegQuality {}

impl SetProperty for ScreenshotJpegQuality {}

pub struct ScreenshotJpegSourceChroma;

impl PlainProperty for ScreenshotJpegSourceChroma {
    type Value = bool;

    const NAME: &CStr = c"screenshot-jpeg-source-chroma";
}

impl GetProperty for ScreenshotJpegSourceChroma {}

impl SetProperty for ScreenshotJpegSourceChroma {}

pub struct ScreenshotPngCompression;

impl PlainProperty for ScreenshotPngCompression {
    type Value = i64;

    const NAME: &CStr = c"screenshot-png-compression";
}

impl GetProperty for ScreenshotPngCompression {}

impl SetProperty for ScreenshotPngCompression {}

pub struct ScreenshotPngFilter;

impl PlainProperty for ScreenshotPngFilter {
    type Value = i64;

    const NAME: &CStr = c"screenshot-png-filter";
}

impl GetProperty for ScreenshotPngFilter {}

impl SetProperty for ScreenshotPngFilter {}

pub struct ScreenshotWebpLossless;

impl PlainProperty for ScreenshotWebpLossless {
    type Value = bool;

    const NAME: &CStr = c"screenshot-webp-lossless";
}

impl GetProperty for ScreenshotWebpLossless {}

impl SetProperty for ScreenshotWebpLossless {}

pub struct ScreenshotWebpQuality;

impl PlainProperty for ScreenshotWebpQuality {
    type Value = i64;

    const NAME: &CStr = c"screenshot-webp-quality";
}

impl GetProperty for ScreenshotWebpQuality {}

impl SetProperty for ScreenshotWebpQuality {}

pub struct ScreenshotWebpCompression;

impl PlainProperty for ScreenshotWebpCompression {
    type Value = i64;

    const NAME: &CStr = c"screenshot-webp-compression";
}

impl GetProperty for ScreenshotWebpCompression {}

impl SetProperty for ScreenshotWebpCompression {}

pub struct ScreenshotJxlDistance;

impl PlainProperty for ScreenshotJxlDistance {
    type Value = f64;

    const NAME: &CStr = c"screenshot-jxl-distance";
}

impl GetProperty for ScreenshotJxlDistance {}

impl SetProperty for ScreenshotJxlDistance {}

pub struct ScreenshotJxlEffort;

impl PlainProperty for ScreenshotJxlEffort {
    type Value = i64;

    const NAME: &CStr = c"screenshot-jxl-effort";
}

impl GetProperty for ScreenshotJxlEffort {}

impl SetProperty for ScreenshotJxlEffort {}

pub struct ScreenshotAvifEncoder;

impl PlainProperty for ScreenshotAvifEncoder {
    type Value = CString;

    const NAME: &CStr = c"screenshot-avif-encoder";
}

impl GetProperty for ScreenshotAvifEncoder {}

impl SetProperty for ScreenshotAvifEncoder {}

pub struct ScreenshotAvifOpts;

impl PlainProperty for ScreenshotAvifOpts {
    // type: Key/value list
    // default_value: Some(Map([("usage", String("allintra")), ("crf", String("0")), ("cpu-used", String("8"))]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"screenshot-avif-opts";
}

impl GetProperty for ScreenshotAvifOpts {}

impl SetProperty for ScreenshotAvifOpts {}

pub struct ScreenshotAvifPixfmt;

impl PlainProperty for ScreenshotAvifPixfmt {
    type Value = CString;

    const NAME: &CStr = c"screenshot-avif-pixfmt";
}

impl GetProperty for ScreenshotAvifPixfmt {}

impl SetProperty for ScreenshotAvifPixfmt {}

pub struct ScreenshotHighBitDepth;

impl PlainProperty for ScreenshotHighBitDepth {
    type Value = bool;

    const NAME: &CStr = c"screenshot-high-bit-depth";
}

impl GetProperty for ScreenshotHighBitDepth {}

impl SetProperty for ScreenshotHighBitDepth {}

pub struct ScreenshotTagColorspace;

impl PlainProperty for ScreenshotTagColorspace {
    type Value = bool;

    const NAME: &CStr = c"screenshot-tag-colorspace";
}

impl GetProperty for ScreenshotTagColorspace {}

impl SetProperty for ScreenshotTagColorspace {}

pub struct AudioResampleFilterSize;

impl PlainProperty for AudioResampleFilterSize {
    type Value = i64;

    const NAME: &CStr = c"audio-resample-filter-size";
}

impl GetProperty for AudioResampleFilterSize {}

impl SetProperty for AudioResampleFilterSize {}

pub struct AudioResamplePhaseShift;

impl PlainProperty for AudioResamplePhaseShift {
    type Value = i64;

    const NAME: &CStr = c"audio-resample-phase-shift";
}

impl GetProperty for AudioResamplePhaseShift {}

impl SetProperty for AudioResamplePhaseShift {}

pub struct AudioResampleLinear;

impl PlainProperty for AudioResampleLinear {
    type Value = bool;

    const NAME: &CStr = c"audio-resample-linear";
}

impl GetProperty for AudioResampleLinear {}

impl SetProperty for AudioResampleLinear {}

pub struct AudioResampleCutoff;

impl PlainProperty for AudioResampleCutoff {
    type Value = f64;

    const NAME: &CStr = c"audio-resample-cutoff";
}

impl GetProperty for AudioResampleCutoff {}

impl SetProperty for AudioResampleCutoff {}

pub struct AudioNormalizeDownmix;

impl PlainProperty for AudioNormalizeDownmix {
    type Value = bool;

    const NAME: &CStr = c"audio-normalize-downmix";
}

impl GetProperty for AudioNormalizeDownmix {}

impl SetProperty for AudioNormalizeDownmix {}

pub struct AudioResampleMaxOutputSize;

impl PlainProperty for AudioResampleMaxOutputSize {
    type Value = f64;

    const NAME: &CStr = c"audio-resample-max-output-size";
}

impl GetProperty for AudioResampleMaxOutputSize {}

impl SetProperty for AudioResampleMaxOutputSize {}

pub struct AudioSwresampleO;

impl PlainProperty for AudioSwresampleO {
    // type: Key/value list
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"audio-swresample-o";
}

impl GetProperty for AudioSwresampleO {}

impl SetProperty for AudioSwresampleO {}

pub struct InputConf;

impl PlainProperty for InputConf {
    type Value = CString;

    const NAME: &CStr = c"input-conf";
}

impl GetProperty for InputConf {}

impl SetProperty for InputConf {}

pub struct InputArDelay;

impl PlainProperty for InputArDelay {
    type Value = i64;

    const NAME: &CStr = c"input-ar-delay";
}

impl GetProperty for InputArDelay {}

impl SetProperty for InputArDelay {}

pub struct InputArRate;

impl PlainProperty for InputArRate {
    type Value = i64;

    const NAME: &CStr = c"input-ar-rate";
}

impl GetProperty for InputArRate {}

impl SetProperty for InputArRate {}

pub struct InputDefaultBindings;

impl PlainProperty for InputDefaultBindings {
    type Value = bool;

    const NAME: &CStr = c"input-default-bindings";
}

impl GetProperty for InputDefaultBindings {}

impl SetProperty for InputDefaultBindings {}

pub struct InputBuiltinBindings;

impl PlainProperty for InputBuiltinBindings {
    type Value = bool;

    const NAME: &CStr = c"input-builtin-bindings";
}

impl GetProperty for InputBuiltinBindings {}

impl SetProperty for InputBuiltinBindings {}

pub struct InputBuiltinDragging;

impl PlainProperty for InputBuiltinDragging {
    type Value = bool;

    const NAME: &CStr = c"input-builtin-dragging";
}

impl GetProperty for InputBuiltinDragging {}

impl SetProperty for InputBuiltinDragging {}

pub struct InputTest;

impl PlainProperty for InputTest {
    type Value = bool;

    const NAME: &CStr = c"input-test";
}

impl GetProperty for InputTest {}

impl SetProperty for InputTest {}

pub struct InputDoubleclickTime;

impl PlainProperty for InputDoubleclickTime {
    type Value = i64;

    const NAME: &CStr = c"input-doubleclick-time";
}

impl GetProperty for InputDoubleclickTime {}

impl SetProperty for InputDoubleclickTime {}

pub struct InputRightAltGr;

impl PlainProperty for InputRightAltGr {
    type Value = bool;

    const NAME: &CStr = c"input-right-alt-gr";
}

impl GetProperty for InputRightAltGr {}

impl SetProperty for InputRightAltGr {}

pub struct InputKeyFifoSize;

impl PlainProperty for InputKeyFifoSize {
    type Value = i64;

    const NAME: &CStr = c"input-key-fifo-size";
}

impl GetProperty for InputKeyFifoSize {}

impl SetProperty for InputKeyFifoSize {}

pub struct InputCursor;

impl PlainProperty for InputCursor {
    type Value = bool;

    const NAME: &CStr = c"input-cursor";
}

impl GetProperty for InputCursor {}

impl SetProperty for InputCursor {}

pub struct InputVoKeyboard;

impl PlainProperty for InputVoKeyboard {
    type Value = bool;

    const NAME: &CStr = c"input-vo-keyboard";
}

impl GetProperty for InputVoKeyboard {}

impl SetProperty for InputVoKeyboard {}

pub struct InputMediaKeys;

impl PlainProperty for InputMediaKeys {
    type Value = bool;

    const NAME: &CStr = c"input-media-keys";
}

impl GetProperty for InputMediaKeys {}

impl SetProperty for InputMediaKeys {}

pub struct InputPreprocessWheel;

impl PlainProperty for InputPreprocessWheel {
    type Value = bool;

    const NAME: &CStr = c"input-preprocess-wheel";
}

impl GetProperty for InputPreprocessWheel {}

impl SetProperty for InputPreprocessWheel {}

pub struct InputTouchEmulateMouse;

impl PlainProperty for InputTouchEmulateMouse {
    type Value = bool;

    const NAME: &CStr = c"input-touch-emulate-mouse";
}

impl GetProperty for InputTouchEmulateMouse {}

impl SetProperty for InputTouchEmulateMouse {}

pub struct InputTabletEmulateMouse;

impl PlainProperty for InputTabletEmulateMouse {
    type Value = bool;

    const NAME: &CStr = c"input-tablet-emulate-mouse";
}

impl GetProperty for InputTabletEmulateMouse {}

impl SetProperty for InputTabletEmulateMouse {}

pub struct InputDraggingDeadzone;

impl PlainProperty for InputDraggingDeadzone {
    type Value = i64;

    const NAME: &CStr = c"input-dragging-deadzone";
}

impl GetProperty for InputDraggingDeadzone {}

impl SetProperty for InputDraggingDeadzone {}

pub struct WindowDragging;

impl PlainProperty for WindowDragging {
    type Value = bool;

    const NAME: &CStr = c"window-dragging";
}

impl GetProperty for WindowDragging {}

impl SetProperty for WindowDragging {}

pub struct ClipboardMonitor;

impl PlainProperty for ClipboardMonitor {
    type Value = bool;

    const NAME: &CStr = c"clipboard-monitor";
}

impl GetProperty for ClipboardMonitor {}

impl SetProperty for ClipboardMonitor {}

pub struct ClipboardXwayland;

impl PlainProperty for ClipboardXwayland {
    type Value = bool;

    const NAME: &CStr = c"clipboard-xwayland";
}

impl GetProperty for ClipboardXwayland {}

impl SetProperty for ClipboardXwayland {}

pub struct ClipboardBackends;

impl PlainProperty for ClipboardBackends {
    // type: Object settings list
    // default_value: Some(Array([Map([("name", String("win32")), ("enabled", Flag(true)), ("params", Map([]))]), Map([("name", String("mac")), ("enabled", Flag(true)), ("params", Map([]))]), Map([("name", String("wayland")), ("enabled", Flag(true)), ("params", Map([]))]), Map([("name", String("x11")), ("enabled", Flag(true)), ("params", Map([]))]), Map([("name", String("vo")), ("enabled", Flag(true)), ("params", Map([]))])]))
    // choices: Some(["wayland", "x11", "vo"])
    type Value = ();

    const NAME: &CStr = c"clipboard-backends";
}

impl GetProperty for ClipboardBackends {}

impl SetProperty for ClipboardBackends {}

pub struct CurlEnabled;

impl PlainProperty for CurlEnabled {
    type Value = bool;

    const NAME: &CStr = c"curl-enabled";
}

impl GetProperty for CurlEnabled {}

impl SetProperty for CurlEnabled {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CurlHttpVersion {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "1.0")]
    V1_0,
    #[serde(rename = "1.1")]
    V1_1,
    #[serde(rename = "2")]
    V2,
    #[serde(rename = "2tls")]
    V2Tls,
    #[serde(rename = "2-prior-knowledge")]
    V2PriorKnowledge,
    #[serde(rename = "3")]
    V3,
    #[serde(rename = "3only")]
    V3Only,
}

impl PlainProperty for CurlHttpVersion {
    type Value = Self;

    const NAME: &CStr = c"curl-http-version";
}

impl GetProperty for CurlHttpVersion {}

impl SetProperty for CurlHttpVersion {}

pub struct CurlMaxRedirects;

impl PlainProperty for CurlMaxRedirects {
    type Value = i64;

    const NAME: &CStr = c"curl-max-redirects";
}

impl GetProperty for CurlMaxRedirects {}

impl SetProperty for CurlMaxRedirects {}

pub struct CurlMaxRetries;

impl PlainProperty for CurlMaxRetries {
    type Value = i64;

    const NAME: &CStr = c"curl-max-retries";
}

impl GetProperty for CurlMaxRetries {}

impl SetProperty for CurlMaxRetries {}

pub struct CurlConnectTimeout;

impl PlainProperty for CurlConnectTimeout {
    type Value = f64;

    const NAME: &CStr = c"curl-connect-timeout";
}

impl GetProperty for CurlConnectTimeout {}

impl SetProperty for CurlConnectTimeout {}

pub struct CurlBufferSize;

impl PlainProperty for CurlBufferSize {
    type Value = i64;

    const NAME: &CStr = c"curl-buffer-size";
}

impl GetProperty for CurlBufferSize {}

impl SetProperty for CurlBufferSize {}

pub struct CurlMaxRequestSize;

impl PlainProperty for CurlMaxRequestSize {
    type Value = i64;

    const NAME: &CStr = c"curl-max-request-size";
}

impl GetProperty for CurlMaxRequestSize {}

impl SetProperty for CurlMaxRequestSize {}

pub struct Vo;

impl PlainProperty for Vo {
    // type: Object settings list
    // default_value: Some(Array([]))
    // choices: Some(["gpu-next", "gpu", "vdpau", "dmabuf-wayland", "wlshm", "vaapi", "x11", "libmpv", "null", "image", "tct", "caca", "drm", "kitty", "lavc"])
    type Value = ();

    const NAME: &CStr = c"vo";
}

impl GetProperty for Vo {}

impl SetProperty for Vo {}

pub struct TaskbarProgress;

impl PlainProperty for TaskbarProgress {
    type Value = bool;

    const NAME: &CStr = c"taskbar-progress";
}

impl GetProperty for TaskbarProgress {}

impl SetProperty for TaskbarProgress {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DragAndDrop {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "replace")]
    Replace,
    #[serde(rename = "append")]
    Append,
    #[serde(rename = "insert-next")]
    InsertNext,
}

impl PlainProperty for DragAndDrop {
    type Value = Self;

    const NAME: &CStr = c"drag-and-drop";
}

impl GetProperty for DragAndDrop {}

impl SetProperty for DragAndDrop {}

pub struct SnapWindow;

impl PlainProperty for SnapWindow {
    type Value = bool;

    const NAME: &CStr = c"snap-window";
}

impl GetProperty for SnapWindow {}

impl SetProperty for SnapWindow {}

pub struct Ontop;

impl PlainProperty for Ontop {
    type Value = bool;

    const NAME: &CStr = c"ontop";
}

impl GetProperty for Ontop {}

impl SetProperty for Ontop {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OntopLevel {
    #[serde(rename = "window")]
    Window,
    #[serde(rename = "system")]
    System,
    #[serde(rename = "desktop")]
    Desktop,
    #[serde(untagged)]
    Level(i64),
}

impl PlainProperty for OntopLevel {
    type Value = Self;

    const NAME: &CStr = c"ontop-level";
}

impl GetProperty for OntopLevel {}

impl SetProperty for OntopLevel {}

pub struct Border;

impl PlainProperty for Border {
    type Value = bool;

    const NAME: &CStr = c"border";
}

impl GetProperty for Border {}

impl SetProperty for Border {}

pub struct TitleBar;

impl PlainProperty for TitleBar {
    type Value = bool;

    const NAME: &CStr = c"title-bar";
}

impl GetProperty for TitleBar {}

impl SetProperty for TitleBar {}

pub struct OnAllWorkspaces;

impl PlainProperty for OnAllWorkspaces {
    type Value = bool;

    const NAME: &CStr = c"on-all-workspaces";
}

impl GetProperty for OnAllWorkspaces {}

impl SetProperty for OnAllWorkspaces {}

pub struct Geometry;

impl PlainProperty for Geometry {
    // type: Window geometry
    // default_value: Some(String(""))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"geometry";
}

impl GetProperty for Geometry {}

impl SetProperty for Geometry {}

pub struct Autofit;

impl PlainProperty for Autofit {
    // type: Window size
    // default_value: Some(String(""))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"autofit";
}

impl GetProperty for Autofit {}

impl SetProperty for Autofit {}

pub struct AutofitLarger;

impl PlainProperty for AutofitLarger {
    // type: Window size
    // default_value: Some(String(""))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"autofit-larger";
}

impl GetProperty for AutofitLarger {}

impl SetProperty for AutofitLarger {}

pub struct AutofitSmaller;

impl PlainProperty for AutofitSmaller {
    // type: Window size
    // default_value: Some(String(""))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"autofit-smaller";
}

impl GetProperty for AutofitSmaller {}

impl SetProperty for AutofitSmaller {}

pub struct AutoWindowResize;

impl PlainProperty for AutoWindowResize {
    type Value = bool;

    const NAME: &CStr = c"auto-window-resize";
}

impl GetProperty for AutoWindowResize {}

impl SetProperty for AutoWindowResize {}

pub struct WindowScale;

impl PlainProperty for WindowScale {
    type Value = f64;

    const NAME: &CStr = c"window-scale";
}

impl GetProperty for WindowScale {}

impl SetProperty for WindowScale {}

pub struct WindowMinimized;

impl PlainProperty for WindowMinimized {
    type Value = bool;

    const NAME: &CStr = c"window-minimized";
}

impl GetProperty for WindowMinimized {}

impl SetProperty for WindowMinimized {}

pub struct WindowMaximized;

impl PlainProperty for WindowMaximized {
    type Value = bool;

    const NAME: &CStr = c"window-maximized";
}

impl GetProperty for WindowMaximized {}

impl SetProperty for WindowMaximized {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FocusOn {
    #[serde(rename = "never")]
    Never,
    #[serde(rename = "open")]
    Open,
    #[serde(rename = "all")]
    All,
}

impl PlainProperty for FocusOn {
    type Value = Self;

    const NAME: &CStr = c"focus-on";
}

impl GetProperty for FocusOn {}

impl SetProperty for FocusOn {}

pub struct ForceRender;

impl PlainProperty for ForceRender {
    type Value = bool;

    const NAME: &CStr = c"force-render";
}

impl GetProperty for ForceRender {}

impl SetProperty for ForceRender {}

pub struct ForceWindowPosition;

impl PlainProperty for ForceWindowPosition {
    type Value = bool;

    const NAME: &CStr = c"force-window-position";
}

impl GetProperty for ForceWindowPosition {}

impl SetProperty for ForceWindowPosition {}

pub struct X11Name;

impl PlainProperty for X11Name {
    type Value = CString;

    const NAME: &CStr = c"x11-name";
}

impl GetProperty for X11Name {}

impl SetProperty for X11Name {}

pub struct WaylandAppId;

impl PlainProperty for WaylandAppId {
    type Value = CString;

    const NAME: &CStr = c"wayland-app-id";
}

impl GetProperty for WaylandAppId {}

impl SetProperty for WaylandAppId {}

pub struct Monitoraspect;

impl PlainProperty for Monitoraspect {
    type Value = f32;

    const NAME: &CStr = c"monitoraspect";
}

impl GetProperty for Monitoraspect {}

impl SetProperty for Monitoraspect {}

pub struct Monitorpixelaspect;

impl PlainProperty for Monitorpixelaspect {
    type Value = f32;

    const NAME: &CStr = c"monitorpixelaspect";
}

impl GetProperty for Monitorpixelaspect {}

impl SetProperty for Monitorpixelaspect {}

pub struct Fullscreen;

impl PlainProperty for Fullscreen {
    type Value = bool;

    const NAME: &CStr = c"fullscreen";
}

impl GetProperty for Fullscreen {}

impl SetProperty for Fullscreen {}

pub struct InputCursorPassthrough;

impl PlainProperty for InputCursorPassthrough {
    type Value = bool;

    const NAME: &CStr = c"input-cursor-passthrough";
}

impl GetProperty for InputCursorPassthrough {}

impl SetProperty for InputCursorPassthrough {}

pub struct NativeKeyrepeat;

impl PlainProperty for NativeKeyrepeat {
    type Value = bool;

    const NAME: &CStr = c"native-keyrepeat";
}

impl GetProperty for NativeKeyrepeat {}

impl SetProperty for NativeKeyrepeat {}

pub struct InputIme;

impl PlainProperty for InputIme {
    type Value = bool;

    const NAME: &CStr = c"input-ime";
}

impl GetProperty for InputIme {}

impl SetProperty for InputIme {}

pub struct Panscan;

impl PlainProperty for Panscan {
    type Value = f32;

    const NAME: &CStr = c"panscan";
}

impl GetProperty for Panscan {}

impl SetProperty for Panscan {}

pub struct VideoZoom;

impl PlainProperty for VideoZoom {
    type Value = f32;

    const NAME: &CStr = c"video-zoom";
}

impl GetProperty for VideoZoom {}

impl SetProperty for VideoZoom {}

pub struct VideoPanX;

impl PlainProperty for VideoPanX {
    type Value = f32;

    const NAME: &CStr = c"video-pan-x";
}

impl GetProperty for VideoPanX {}

impl SetProperty for VideoPanX {}

pub struct VideoPanY;

impl PlainProperty for VideoPanY {
    type Value = f32;

    const NAME: &CStr = c"video-pan-y";
}

impl GetProperty for VideoPanY {}

impl SetProperty for VideoPanY {}

pub struct VideoAlignX;

impl PlainProperty for VideoAlignX {
    type Value = f32;

    const NAME: &CStr = c"video-align-x";
}

impl GetProperty for VideoAlignX {}

impl SetProperty for VideoAlignX {}

pub struct VideoAlignY;

impl PlainProperty for VideoAlignY {
    type Value = f32;

    const NAME: &CStr = c"video-align-y";
}

impl GetProperty for VideoAlignY {}

impl SetProperty for VideoAlignY {}

pub struct VideoScaleX;

impl PlainProperty for VideoScaleX {
    type Value = f32;

    const NAME: &CStr = c"video-scale-x";
}

impl GetProperty for VideoScaleX {}

impl SetProperty for VideoScaleX {}

pub struct VideoScaleY;

impl PlainProperty for VideoScaleY {
    type Value = f32;

    const NAME: &CStr = c"video-scale-y";
}

impl GetProperty for VideoScaleY {}

impl SetProperty for VideoScaleY {}

pub struct VideoMarginRatioLeft;

impl PlainProperty for VideoMarginRatioLeft {
    type Value = f32;

    const NAME: &CStr = c"video-margin-ratio-left";
}

impl GetProperty for VideoMarginRatioLeft {}

impl SetProperty for VideoMarginRatioLeft {}

pub struct VideoMarginRatioRight;

impl PlainProperty for VideoMarginRatioRight {
    type Value = f32;

    const NAME: &CStr = c"video-margin-ratio-right";
}

impl GetProperty for VideoMarginRatioRight {}

impl SetProperty for VideoMarginRatioRight {}

pub struct VideoMarginRatioTop;

impl PlainProperty for VideoMarginRatioTop {
    type Value = f32;

    const NAME: &CStr = c"video-margin-ratio-top";
}

impl GetProperty for VideoMarginRatioTop {}

impl SetProperty for VideoMarginRatioTop {}

pub struct VideoMarginRatioBottom;

impl PlainProperty for VideoMarginRatioBottom {
    type Value = f32;

    const NAME: &CStr = c"video-margin-ratio-bottom";
}

impl GetProperty for VideoMarginRatioBottom {}

impl SetProperty for VideoMarginRatioBottom {}

pub struct VideoCrop;

impl PlainProperty for VideoCrop {
    // type: Video rect
    // default_value: Some(String(""))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"video-crop";
}

impl GetProperty for VideoCrop {}

impl SetProperty for VideoCrop {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VideoUnscaled {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "downscale-big")]
    DownscaleBig,
}

impl PlainProperty for VideoUnscaled {
    type Value = Self;

    const NAME: &CStr = c"video-unscaled";
}

impl GetProperty for VideoUnscaled {}

impl SetProperty for VideoUnscaled {}

pub struct VideoRecenter;

impl PlainProperty for VideoRecenter {
    type Value = bool;

    const NAME: &CStr = c"video-recenter";
}

impl GetProperty for VideoRecenter {}

impl SetProperty for VideoRecenter {}

pub struct Wid;

impl PlainProperty for Wid {
    type Value = i64;

    const NAME: &CStr = c"wid";
}

impl GetProperty for Wid {}

impl SetProperty for Wid {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Screen {
    #[serde(rename = "default")]
    Default,
    #[serde(untagged)]
    Index(i64),
}

impl PlainProperty for Screen {
    type Value = Self;

    const NAME: &CStr = c"screen";
}

impl GetProperty for Screen {}

impl SetProperty for Screen {}

pub struct ScreenName;

impl PlainProperty for ScreenName {
    type Value = CString;

    const NAME: &CStr = c"screen-name";
}

impl GetProperty for ScreenName {}

impl SetProperty for ScreenName {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FsScreen {
    #[serde(rename = "all")]
    All,
    #[serde(rename = "current")]
    Current,
    #[serde(untagged)]
    Index(i64),
}

impl PlainProperty for FsScreen {
    type Value = Self;

    const NAME: &CStr = c"fs-screen";
}

impl GetProperty for FsScreen {}

impl SetProperty for FsScreen {}

pub struct FsScreenName;

impl PlainProperty for FsScreenName {
    type Value = CString;

    const NAME: &CStr = c"fs-screen-name";
}

impl GetProperty for FsScreenName {}

impl SetProperty for FsScreenName {}

pub struct Keepaspect;

impl PlainProperty for Keepaspect {
    type Value = bool;

    const NAME: &CStr = c"keepaspect";
}

impl GetProperty for Keepaspect {}

impl SetProperty for Keepaspect {}

pub struct KeepaspectWindow;

impl PlainProperty for KeepaspectWindow {
    type Value = bool;

    const NAME: &CStr = c"keepaspect-window";
}

impl GetProperty for KeepaspectWindow {}

impl SetProperty for KeepaspectWindow {}

pub struct HidpiWindowScale;

impl PlainProperty for HidpiWindowScale {
    type Value = bool;

    const NAME: &CStr = c"hidpi-window-scale";
}

impl GetProperty for HidpiWindowScale {}

impl SetProperty for HidpiWindowScale {}

pub struct NativeFs;

impl PlainProperty for NativeFs {
    type Value = bool;

    const NAME: &CStr = c"native-fs";
}

impl GetProperty for NativeFs {}

impl SetProperty for NativeFs {}

pub struct NativeTouch;

impl PlainProperty for NativeTouch {
    type Value = bool;

    const NAME: &CStr = c"native-touch";
}

impl GetProperty for NativeTouch {}

impl SetProperty for NativeTouch {}

pub struct ShowInTaskbar;

impl PlainProperty for ShowInTaskbar {
    type Value = bool;

    const NAME: &CStr = c"show-in-taskbar";
}

impl GetProperty for ShowInTaskbar {}

impl SetProperty for ShowInTaskbar {}

pub struct DisplayFpsOverride;

impl PlainProperty for DisplayFpsOverride {
    type Value = f64;

    const NAME: &CStr = c"display-fps-override";
}

impl GetProperty for DisplayFpsOverride {}

impl SetProperty for DisplayFpsOverride {}

pub struct VideoTimingOffset;

impl PlainProperty for VideoTimingOffset {
    type Value = f64;

    const NAME: &CStr = c"video-timing-offset";
}

impl GetProperty for VideoTimingOffset {}

impl SetProperty for VideoTimingOffset {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VideoSync {
    #[serde(rename = "audio")]
    Audio,
    #[serde(rename = "display-resample")]
    DisplayResample,
    #[serde(rename = "display-resample-vdrop")]
    DisplayResampleVdrop,
    #[serde(rename = "display-resample-desync")]
    DisplayResampleDesync,
    #[serde(rename = "display-tempo")]
    DisplayTempo,
    #[serde(rename = "display-adrop")]
    DisplayAdrop,
    #[serde(rename = "display-vdrop")]
    DisplayVdrop,
    #[serde(rename = "display-desync")]
    DisplayDesync,
    #[serde(rename = "desync")]
    Desync,
}

impl PlainProperty for VideoSync {
    type Value = Self;

    const NAME: &CStr = c"video-sync";
}

impl GetProperty for VideoSync {}

impl SetProperty for VideoSync {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum X11Netwm {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
}

impl PlainProperty for X11Netwm {
    type Value = Self;

    const NAME: &CStr = c"x11-netwm";
}

impl GetProperty for X11Netwm {}

impl SetProperty for X11Netwm {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum X11BypassCompositor {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "fs-only")]
    FsOnly,
    #[serde(rename = "never")]
    Never,
}

impl PlainProperty for X11BypassCompositor {
    type Value = Self;

    const NAME: &CStr = c"x11-bypass-compositor";
}

impl GetProperty for X11BypassCompositor {}

impl SetProperty for X11BypassCompositor {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum X11Present {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "yes")]
    Yes,
}

impl PlainProperty for X11Present {
    type Value = Self;

    const NAME: &CStr = c"x11-present";
}

impl GetProperty for X11Present {}

impl SetProperty for X11Present {}

pub struct X11WidTitle;

impl PlainProperty for X11WidTitle {
    type Value = bool;

    const NAME: &CStr = c"x11-wid-title";
}

impl GetProperty for X11WidTitle {}

impl SetProperty for X11WidTitle {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WaylandConfigureBounds {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
}

impl PlainProperty for WaylandConfigureBounds {
    type Value = Self;

    const NAME: &CStr = c"wayland-configure-bounds";
}

impl GetProperty for WaylandConfigureBounds {}

impl SetProperty for WaylandConfigureBounds {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WaylandContentType {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "none")]
    None,
    #[serde(rename = "photo")]
    Photo,
    #[serde(rename = "video")]
    Video,
    #[serde(rename = "game")]
    Game,
}

impl PlainProperty for WaylandContentType {
    type Value = Self;

    const NAME: &CStr = c"wayland-content-type";
}

impl GetProperty for WaylandContentType {}

impl SetProperty for WaylandContentType {}

pub struct WaylandDisableVsync;

impl PlainProperty for WaylandDisableVsync {
    type Value = bool;

    const NAME: &CStr = c"wayland-disable-vsync";
}

impl GetProperty for WaylandDisableVsync {}

impl SetProperty for WaylandDisableVsync {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WaylandInternalVsync {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "yes")]
    Yes,
}

impl PlainProperty for WaylandInternalVsync {
    type Value = Self;

    const NAME: &CStr = c"wayland-internal-vsync";
}

impl GetProperty for WaylandInternalVsync {}

impl SetProperty for WaylandInternalVsync {}

pub struct WaylandEdgePixelsPointer;

impl PlainProperty for WaylandEdgePixelsPointer {
    type Value = i64;

    const NAME: &CStr = c"wayland-edge-pixels-pointer";
}

impl GetProperty for WaylandEdgePixelsPointer {}

impl SetProperty for WaylandEdgePixelsPointer {}

pub struct WaylandEdgePixelsTouch;

impl PlainProperty for WaylandEdgePixelsTouch {
    type Value = i64;

    const NAME: &CStr = c"wayland-edge-pixels-touch";
}

impl GetProperty for WaylandEdgePixelsTouch {}

impl SetProperty for WaylandEdgePixelsTouch {}

pub struct WaylandPresent;

impl PlainProperty for WaylandPresent {
    type Value = bool;

    const NAME: &CStr = c"wayland-present";
}

impl GetProperty for WaylandPresent {}

impl SetProperty for WaylandPresent {}

pub struct WaylandSession;

impl PlainProperty for WaylandSession {
    type Value = CString;

    const NAME: &CStr = c"wayland-session";
}

impl GetProperty for WaylandSession {}

impl SetProperty for WaylandSession {}

pub struct SwapchainDepth;

impl PlainProperty for SwapchainDepth {
    type Value = i64;

    const NAME: &CStr = c"swapchain-depth";
}

impl GetProperty for SwapchainDepth {}

impl SetProperty for SwapchainDepth {}

pub struct VoVdpauChromaDeint;

impl PlainProperty for VoVdpauChromaDeint {
    type Value = bool;

    const NAME: &CStr = c"vo-vdpau-chroma-deint";
}

impl GetProperty for VoVdpauChromaDeint {}

impl SetProperty for VoVdpauChromaDeint {}

pub struct VoVdpauPullup;

impl PlainProperty for VoVdpauPullup {
    type Value = bool;

    const NAME: &CStr = c"vo-vdpau-pullup";
}

impl GetProperty for VoVdpauPullup {}

impl SetProperty for VoVdpauPullup {}

pub struct VoVdpauDenoise;

impl PlainProperty for VoVdpauDenoise {
    type Value = f32;

    const NAME: &CStr = c"vo-vdpau-denoise";
}

impl GetProperty for VoVdpauDenoise {}

impl SetProperty for VoVdpauDenoise {}

pub struct VoVdpauSharpen;

impl PlainProperty for VoVdpauSharpen {
    type Value = f32;

    const NAME: &CStr = c"vo-vdpau-sharpen";
}

impl GetProperty for VoVdpauSharpen {}

impl SetProperty for VoVdpauSharpen {}

pub struct VoVdpauHqscaling;

impl PlainProperty for VoVdpauHqscaling {
    type Value = i64;

    const NAME: &CStr = c"vo-vdpau-hqscaling";
}

impl GetProperty for VoVdpauHqscaling {}

impl SetProperty for VoVdpauHqscaling {}

pub struct VoVdpauFps;

impl PlainProperty for VoVdpauFps {
    type Value = f64;

    const NAME: &CStr = c"vo-vdpau-fps";
}

impl GetProperty for VoVdpauFps {}

impl SetProperty for VoVdpauFps {}

pub struct VoVdpauCompositeDetect;

impl PlainProperty for VoVdpauCompositeDetect {
    type Value = bool;

    const NAME: &CStr = c"vo-vdpau-composite-detect";
}

impl GetProperty for VoVdpauCompositeDetect {}

impl SetProperty for VoVdpauCompositeDetect {}

pub struct VoVdpauQueuetimeWindowed;

impl PlainProperty for VoVdpauQueuetimeWindowed {
    type Value = i64;

    const NAME: &CStr = c"vo-vdpau-queuetime-windowed";
}

impl GetProperty for VoVdpauQueuetimeWindowed {}

impl SetProperty for VoVdpauQueuetimeWindowed {}

pub struct VoVdpauQueuetimeFs;

impl PlainProperty for VoVdpauQueuetimeFs {
    type Value = i64;

    const NAME: &CStr = c"vo-vdpau-queuetime-fs";
}

impl GetProperty for VoVdpauQueuetimeFs {}

impl SetProperty for VoVdpauQueuetimeFs {}

pub struct VoVdpauOutputSurfaces;

impl PlainProperty for VoVdpauOutputSurfaces {
    type Value = i64;

    const NAME: &CStr = c"vo-vdpau-output-surfaces";
}

impl GetProperty for VoVdpauOutputSurfaces {}

impl SetProperty for VoVdpauOutputSurfaces {}

pub struct VoVdpauColorkey;

impl PlainProperty for VoVdpauColorkey {
    type Value = Color;

    const NAME: &CStr = c"vo-vdpau-colorkey";
}

impl GetProperty for VoVdpauColorkey {}

impl SetProperty for VoVdpauColorkey {}

pub struct VoVdpauForceYuv;

impl PlainProperty for VoVdpauForceYuv {
    type Value = bool;

    const NAME: &CStr = c"vo-vdpau-force-yuv";
}

impl GetProperty for VoVdpauForceYuv {}

impl SetProperty for VoVdpauForceYuv {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VoVaapiScaling {
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "fast")]
    Fast,
    #[serde(rename = "hq")]
    Hq,
    #[serde(rename = "nla")]
    Nla,
}

impl PlainProperty for VoVaapiScaling {
    type Value = Self;

    const NAME: &CStr = c"vo-vaapi-scaling";
}

impl GetProperty for VoVaapiScaling {}

impl SetProperty for VoVaapiScaling {}

pub struct VoVaapiScaledOsd;

impl PlainProperty for VoVaapiScaledOsd {
    type Value = bool;

    const NAME: &CStr = c"vo-vaapi-scaled-osd";
}

impl GetProperty for VoVaapiScaledOsd {}

impl SetProperty for VoVaapiScaledOsd {}

pub struct VoNullFps;

impl PlainProperty for VoNullFps {
    type Value = f64;

    const NAME: &CStr = c"vo-null-fps";
}

impl GetProperty for VoNullFps {}

impl SetProperty for VoNullFps {}

pub struct VoImageOutdir;

impl PlainProperty for VoImageOutdir {
    type Value = CString;

    const NAME: &CStr = c"vo-image-outdir";
}

impl GetProperty for VoImageOutdir {}

impl SetProperty for VoImageOutdir {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VoImageFormat {
    #[serde(rename = "jpg")]
    Jpg,
    #[serde(rename = "png")]
    Png,
    #[serde(rename = "webp")]
    Webp,
    #[serde(rename = "jxl")]
    Jxl,
    #[serde(rename = "avif")]
    Avif,
}

impl PlainProperty for VoImageFormat {
    type Value = Self;

    const NAME: &CStr = c"vo-image-format";
}

impl GetProperty for VoImageFormat {}

impl SetProperty for VoImageFormat {}

pub struct VoImageJpegQuality;

impl PlainProperty for VoImageJpegQuality {
    type Value = i64;

    const NAME: &CStr = c"vo-image-jpeg-quality";
}

impl GetProperty for VoImageJpegQuality {}

impl SetProperty for VoImageJpegQuality {}

pub struct VoImageJpegSourceChroma;

impl PlainProperty for VoImageJpegSourceChroma {
    type Value = bool;

    const NAME: &CStr = c"vo-image-jpeg-source-chroma";
}

impl GetProperty for VoImageJpegSourceChroma {}

impl SetProperty for VoImageJpegSourceChroma {}

pub struct VoImagePngCompression;

impl PlainProperty for VoImagePngCompression {
    type Value = i64;

    const NAME: &CStr = c"vo-image-png-compression";
}

impl GetProperty for VoImagePngCompression {}

impl SetProperty for VoImagePngCompression {}

pub struct VoImagePngFilter;

impl PlainProperty for VoImagePngFilter {
    type Value = i64;

    const NAME: &CStr = c"vo-image-png-filter";
}

impl GetProperty for VoImagePngFilter {}

impl SetProperty for VoImagePngFilter {}

pub struct VoImageWebpLossless;

impl PlainProperty for VoImageWebpLossless {
    type Value = bool;

    const NAME: &CStr = c"vo-image-webp-lossless";
}

impl GetProperty for VoImageWebpLossless {}

impl SetProperty for VoImageWebpLossless {}

pub struct VoImageWebpQuality;

impl PlainProperty for VoImageWebpQuality {
    type Value = i64;

    const NAME: &CStr = c"vo-image-webp-quality";
}

impl GetProperty for VoImageWebpQuality {}

impl SetProperty for VoImageWebpQuality {}

pub struct VoImageWebpCompression;

impl PlainProperty for VoImageWebpCompression {
    type Value = i64;

    const NAME: &CStr = c"vo-image-webp-compression";
}

impl GetProperty for VoImageWebpCompression {}

impl SetProperty for VoImageWebpCompression {}

pub struct VoImageJxlDistance;

impl PlainProperty for VoImageJxlDistance {
    type Value = f64;

    const NAME: &CStr = c"vo-image-jxl-distance";
}

impl GetProperty for VoImageJxlDistance {}

impl SetProperty for VoImageJxlDistance {}

pub struct VoImageJxlEffort;

impl PlainProperty for VoImageJxlEffort {
    type Value = i64;

    const NAME: &CStr = c"vo-image-jxl-effort";
}

impl GetProperty for VoImageJxlEffort {}

impl SetProperty for VoImageJxlEffort {}

pub struct VoImageAvifEncoder;

impl PlainProperty for VoImageAvifEncoder {
    type Value = CString;

    const NAME: &CStr = c"vo-image-avif-encoder";
}

impl GetProperty for VoImageAvifEncoder {}

impl SetProperty for VoImageAvifEncoder {}

pub struct VoImageAvifOpts;

impl PlainProperty for VoImageAvifOpts {
    // type: Key/value list
    // default_value: Some(Map([("usage", String("allintra")), ("crf", String("0")), ("cpu-used", String("8"))]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"vo-image-avif-opts";
}

impl GetProperty for VoImageAvifOpts {}

impl SetProperty for VoImageAvifOpts {}

pub struct VoImageAvifPixfmt;

impl PlainProperty for VoImageAvifPixfmt {
    type Value = CString;

    const NAME: &CStr = c"vo-image-avif-pixfmt";
}

impl GetProperty for VoImageAvifPixfmt {}

impl SetProperty for VoImageAvifPixfmt {}

pub struct VoImageHighBitDepth;

impl PlainProperty for VoImageHighBitDepth {
    type Value = bool;

    const NAME: &CStr = c"vo-image-high-bit-depth";
}

impl GetProperty for VoImageHighBitDepth {}

impl SetProperty for VoImageHighBitDepth {}

pub struct VoImageTagColorspace;

impl PlainProperty for VoImageTagColorspace {
    type Value = bool;

    const NAME: &CStr = c"vo-image-tag-colorspace";
}

impl GetProperty for VoImageTagColorspace {}

impl SetProperty for VoImageTagColorspace {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VoTctAlgo {
    #[serde(rename = "plain")]
    Plain,
    #[serde(rename = "half-blocks")]
    HalfBlocks,
}

impl PlainProperty for VoTctAlgo {
    type Value = Self;

    const NAME: &CStr = c"vo-tct-algo";
}

impl GetProperty for VoTctAlgo {}

impl SetProperty for VoTctAlgo {}

pub struct VoTctWidth;

impl PlainProperty for VoTctWidth {
    type Value = i64;

    const NAME: &CStr = c"vo-tct-width";
}

impl GetProperty for VoTctWidth {}

impl SetProperty for VoTctWidth {}

pub struct VoTctHeight;

impl PlainProperty for VoTctHeight {
    type Value = i64;

    const NAME: &CStr = c"vo-tct-height";
}

impl GetProperty for VoTctHeight {}

impl SetProperty for VoTctHeight {}

pub struct VoTct256;

impl PlainProperty for VoTct256 {
    type Value = bool;

    const NAME: &CStr = c"vo-tct-256";
}

impl GetProperty for VoTct256 {}

impl SetProperty for VoTct256 {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VoTctBuffering {
    #[serde(rename = "pixel")]
    Pixel,
    #[serde(rename = "line")]
    Line,
    #[serde(rename = "frame")]
    Frame,
}

impl PlainProperty for VoTctBuffering {
    type Value = Self;

    const NAME: &CStr = c"vo-tct-buffering";
}

impl GetProperty for VoTctBuffering {}

impl SetProperty for VoTctBuffering {}

pub struct VoKittyWidth;

impl PlainProperty for VoKittyWidth {
    type Value = i64;

    const NAME: &CStr = c"vo-kitty-width";
}

impl GetProperty for VoKittyWidth {}

impl SetProperty for VoKittyWidth {}

pub struct VoKittyHeight;

impl PlainProperty for VoKittyHeight {
    type Value = i64;

    const NAME: &CStr = c"vo-kitty-height";
}

impl GetProperty for VoKittyHeight {}

impl SetProperty for VoKittyHeight {}

pub struct VoKittyTop;

impl PlainProperty for VoKittyTop {
    type Value = i64;

    const NAME: &CStr = c"vo-kitty-top";
}

impl GetProperty for VoKittyTop {}

impl SetProperty for VoKittyTop {}

pub struct VoKittyLeft;

impl PlainProperty for VoKittyLeft {
    type Value = i64;

    const NAME: &CStr = c"vo-kitty-left";
}

impl GetProperty for VoKittyLeft {}

impl SetProperty for VoKittyLeft {}

pub struct VoKittyRows;

impl PlainProperty for VoKittyRows {
    type Value = i64;

    const NAME: &CStr = c"vo-kitty-rows";
}

impl GetProperty for VoKittyRows {}

impl SetProperty for VoKittyRows {}

pub struct VoKittyCols;

impl PlainProperty for VoKittyCols {
    type Value = i64;

    const NAME: &CStr = c"vo-kitty-cols";
}

impl GetProperty for VoKittyCols {}

impl SetProperty for VoKittyCols {}

pub struct VoKittyConfigClear;

impl PlainProperty for VoKittyConfigClear {
    type Value = bool;

    const NAME: &CStr = c"vo-kitty-config-clear";
}

impl GetProperty for VoKittyConfigClear {}

impl SetProperty for VoKittyConfigClear {}

pub struct VoKittyAltScreen;

impl PlainProperty for VoKittyAltScreen {
    type Value = bool;

    const NAME: &CStr = c"vo-kitty-alt-screen";
}

impl GetProperty for VoKittyAltScreen {}

impl SetProperty for VoKittyAltScreen {}

pub struct VoKittyUseShm;

impl PlainProperty for VoKittyUseShm {
    type Value = bool;

    const NAME: &CStr = c"vo-kitty-use-shm";
}

impl GetProperty for VoKittyUseShm {}

impl SetProperty for VoKittyUseShm {}

pub struct VoKittyAutoMultiplexerPassthrough;

impl PlainProperty for VoKittyAutoMultiplexerPassthrough {
    type Value = bool;

    const NAME: &CStr = c"vo-kitty-auto-multiplexer-passthrough";
}

impl GetProperty for VoKittyAutoMultiplexerPassthrough {}

impl SetProperty for VoKittyAutoMultiplexerPassthrough {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cache {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "yes")]
    Yes,
}

impl PlainProperty for Cache {
    type Value = Self;

    const NAME: &CStr = c"cache";
}

impl GetProperty for Cache {}

impl SetProperty for Cache {}

pub struct CacheOnDisk;

impl PlainProperty for CacheOnDisk {
    type Value = bool;

    const NAME: &CStr = c"cache-on-disk";
}

impl GetProperty for CacheOnDisk {}

impl SetProperty for CacheOnDisk {}

pub struct DemuxerReadaheadSecs;

impl PlainProperty for DemuxerReadaheadSecs {
    type Value = f64;

    const NAME: &CStr = c"demuxer-readahead-secs";
}

impl GetProperty for DemuxerReadaheadSecs {}

impl SetProperty for DemuxerReadaheadSecs {}

pub struct DemuxerHysteresisSecs;

impl PlainProperty for DemuxerHysteresisSecs {
    type Value = f64;

    const NAME: &CStr = c"demuxer-hysteresis-secs";
}

impl GetProperty for DemuxerHysteresisSecs {}

impl SetProperty for DemuxerHysteresisSecs {}

pub struct DemuxerHysteresisBytes;

impl PlainProperty for DemuxerHysteresisBytes {
    type Value = i64;

    const NAME: &CStr = c"demuxer-hysteresis-bytes";
}

impl GetProperty for DemuxerHysteresisBytes {}

impl SetProperty for DemuxerHysteresisBytes {}

pub struct DemuxerMaxBytes;

impl PlainProperty for DemuxerMaxBytes {
    type Value = i64;

    const NAME: &CStr = c"demuxer-max-bytes";
}

impl GetProperty for DemuxerMaxBytes {}

impl SetProperty for DemuxerMaxBytes {}

pub struct DemuxerMaxBackBytes;

impl PlainProperty for DemuxerMaxBackBytes {
    type Value = i64;

    const NAME: &CStr = c"demuxer-max-back-bytes";
}

impl GetProperty for DemuxerMaxBackBytes {}

impl SetProperty for DemuxerMaxBackBytes {}

pub struct DemuxerDonateBuffer;

impl PlainProperty for DemuxerDonateBuffer {
    type Value = bool;

    const NAME: &CStr = c"demuxer-donate-buffer";
}

impl GetProperty for DemuxerDonateBuffer {}

impl SetProperty for DemuxerDonateBuffer {}

pub struct ForceSeekable;

impl PlainProperty for ForceSeekable {
    type Value = bool;

    const NAME: &CStr = c"force-seekable";
}

impl GetProperty for ForceSeekable {}

impl SetProperty for ForceSeekable {}

pub struct CacheSecs;

impl PlainProperty for CacheSecs {
    type Value = f64;

    const NAME: &CStr = c"cache-secs";
}

impl GetProperty for CacheSecs {}

impl SetProperty for CacheSecs {}

pub struct AccessReferences;

impl PlainProperty for AccessReferences {
    type Value = bool;

    const NAME: &CStr = c"access-references";
}

impl GetProperty for AccessReferences {}

impl SetProperty for AccessReferences {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DemuxerSeekableCache {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
}

impl PlainProperty for DemuxerSeekableCache {
    type Value = Self;

    const NAME: &CStr = c"demuxer-seekable-cache";
}

impl GetProperty for DemuxerSeekableCache {}

impl SetProperty for DemuxerSeekableCache {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Index {
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "recreate")]
    Recreate,
}

impl PlainProperty for Index {
    type Value = Self;

    const NAME: &CStr = c"index";
}

impl GetProperty for Index {}

impl SetProperty for Index {}

pub struct MfFps;

impl PlainProperty for MfFps {
    type Value = f64;

    const NAME: &CStr = c"mf-fps";
}

impl GetProperty for MfFps {}

impl SetProperty for MfFps {}

pub struct MfType;

impl PlainProperty for MfType {
    type Value = CString;

    const NAME: &CStr = c"mf-type";
}

impl GetProperty for MfType {}

impl SetProperty for MfType {}

pub struct SubCreateCcTrack;

impl PlainProperty for SubCreateCcTrack {
    type Value = bool;

    const NAME: &CStr = c"sub-create-cc-track";
}

impl GetProperty for SubCreateCcTrack {}

impl SetProperty for SubCreateCcTrack {}

pub struct StreamRecord;

impl PlainProperty for StreamRecord {
    type Value = CString;

    const NAME: &CStr = c"stream-record";
}

impl GetProperty for StreamRecord {}

impl SetProperty for StreamRecord {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VideoBackwardOverlap {
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Keyframes(i64),
}

impl PlainProperty for VideoBackwardOverlap {
    type Value = Self;

    const NAME: &CStr = c"video-backward-overlap";
}

impl GetProperty for VideoBackwardOverlap {}

impl SetProperty for VideoBackwardOverlap {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AudioBackwardOverlap {
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Keyframes(i64),
}

impl PlainProperty for AudioBackwardOverlap {
    type Value = Self;

    const NAME: &CStr = c"audio-backward-overlap";
}

impl GetProperty for AudioBackwardOverlap {}

impl SetProperty for AudioBackwardOverlap {}

pub struct VideoBackwardBatch;

impl PlainProperty for VideoBackwardBatch {
    type Value = i64;

    const NAME: &CStr = c"video-backward-batch";
}

impl GetProperty for VideoBackwardBatch {}

impl SetProperty for VideoBackwardBatch {}

pub struct AudioBackwardBatch;

impl PlainProperty for AudioBackwardBatch {
    type Value = i64;

    const NAME: &CStr = c"audio-backward-batch";
}

impl GetProperty for AudioBackwardBatch {}

impl SetProperty for AudioBackwardBatch {}

pub struct DemuxerBackwardPlaybackStep;

impl PlainProperty for DemuxerBackwardPlaybackStep {
    type Value = f64;

    const NAME: &CStr = c"demuxer-backward-playback-step";
}

impl GetProperty for DemuxerBackwardPlaybackStep {}

impl SetProperty for DemuxerBackwardPlaybackStep {}

pub struct MetadataCodepage;

impl PlainProperty for MetadataCodepage {
    type Value = CString;

    const NAME: &CStr = c"metadata-codepage";
}

impl GetProperty for MetadataCodepage {}

impl SetProperty for MetadataCodepage {}

pub struct DirectoryFilterTypes;

impl PlainProperty for DirectoryFilterTypes {
    type Value = Vec<CString>;

    const NAME: &CStr = c"directory-filter-types";
}

impl GetProperty for DirectoryFilterTypes {}

impl SetProperty for DirectoryFilterTypes {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AutocreatePlaylist {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "filter")]
    Filter,
    #[serde(rename = "same")]
    Same,
}

impl PlainProperty for AutocreatePlaylist {
    type Value = Self;

    const NAME: &CStr = c"autocreate-playlist";
}

impl GetProperty for AutocreatePlaylist {}

impl SetProperty for AutocreatePlaylist {}

pub struct RarListAllVolumes;

impl PlainProperty for RarListAllVolumes {
    type Value = bool;

    const NAME: &CStr = c"rar-list-all-volumes";
}

impl GetProperty for RarListAllVolumes {}

impl SetProperty for RarListAllVolumes {}

pub struct DemuxerCacheDir;

impl PlainProperty for DemuxerCacheDir {
    type Value = CString;

    const NAME: &CStr = c"demuxer-cache-dir";
}

impl GetProperty for DemuxerCacheDir {}

impl SetProperty for DemuxerCacheDir {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DemuxerCacheUnlinkFiles {
    #[serde(rename = "immediate")]
    Immediate,
    #[serde(rename = "whendone")]
    Whendone,
    #[serde(rename = "no")]
    No,
}

impl PlainProperty for DemuxerCacheUnlinkFiles {
    type Value = Self;

    const NAME: &CStr = c"demuxer-cache-unlink-files";
}

impl GetProperty for DemuxerCacheUnlinkFiles {}

impl SetProperty for DemuxerCacheUnlinkFiles {}

pub struct StreamBufferSize;

impl PlainProperty for StreamBufferSize {
    type Value = i64;

    const NAME: &CStr = c"stream-buffer-size";
}

impl GetProperty for StreamBufferSize {}

impl SetProperty for StreamBufferSize {}

pub struct LoadUnsafePlaylists;

impl PlainProperty for LoadUnsafePlaylists {
    type Value = bool;

    const NAME: &CStr = c"load-unsafe-playlists";
}

impl GetProperty for LoadUnsafePlaylists {}

impl SetProperty for LoadUnsafePlaylists {}

pub struct GpuContext;

impl PlainProperty for GpuContext {
    // type: Object settings list
    // default_value: Some(Array([]))
    // choices: Some(["auto", "waylandvk", "x11vk", "wayland", "x11egl", "drm", "displayvk"])
    type Value = ();

    const NAME: &CStr = c"gpu-context";
}

impl GetProperty for GpuContext {}

impl SetProperty for GpuContext {}

pub struct GpuApi;

impl PlainProperty for GpuApi {
    // type: Object settings list
    // default_value: Some(Array([]))
    // choices: Some(["auto", "vulkan", "opengl", "vulkan"])
    type Value = ();

    const NAME: &CStr = c"gpu-api";
}

impl GetProperty for GpuApi {}

impl SetProperty for GpuApi {}

pub struct GpuDebug;

impl PlainProperty for GpuDebug {
    type Value = bool;

    const NAME: &CStr = c"gpu-debug";
}

impl GetProperty for GpuDebug {}

impl SetProperty for GpuDebug {}

pub struct GpuSw;

impl PlainProperty for GpuSw {
    type Value = bool;

    const NAME: &CStr = c"gpu-sw";
}

impl GetProperty for GpuSw {}

impl SetProperty for GpuSw {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GpuDumbMode {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "no")]
    No,
}

impl PlainProperty for GpuDumbMode {
    type Value = Self;

    const NAME: &CStr = c"gpu-dumb-mode";
}

impl GetProperty for GpuDumbMode {}

impl SetProperty for GpuDumbMode {}

pub struct GammaFactor;

impl PlainProperty for GammaFactor {
    type Value = f32;

    const NAME: &CStr = c"gamma-factor";
}

impl GetProperty for GammaFactor {}

impl SetProperty for GammaFactor {}

pub struct GammaAuto;

impl PlainProperty for GammaAuto {
    type Value = bool;

    const NAME: &CStr = c"gamma-auto";
}

impl GetProperty for GammaAuto {}

impl SetProperty for GammaAuto {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetPrim {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "bt.601-525")]
    Bt601525,
    #[serde(rename = "bt.601-625")]
    Bt601625,
    #[serde(rename = "bt.709")]
    Bt709,
    #[serde(rename = "bt.2020")]
    Bt2020,
    #[serde(rename = "bt.470m")]
    Bt470M,
    #[serde(rename = "apple")]
    Apple,
    #[serde(rename = "adobe")]
    Adobe,
    #[serde(rename = "prophoto")]
    Prophoto,
    #[serde(rename = "cie1931")]
    Cie1931,
    #[serde(rename = "dci-p3")]
    DciP3,
    #[serde(rename = "display-p3")]
    DisplayP3,
    #[serde(rename = "v-gamut")]
    VGamut,
    #[serde(rename = "s-gamut")]
    SGamut,
    #[serde(rename = "ebu3213")]
    Ebu3213,
    #[serde(rename = "film-c")]
    FilmC,
    #[serde(rename = "aces-ap0")]
    AcesAp0,
    #[serde(rename = "aces-ap1")]
    AcesAp1,
}

impl PlainProperty for TargetPrim {
    type Value = Self;

    const NAME: &CStr = c"target-prim";
}

impl GetProperty for TargetPrim {}

impl SetProperty for TargetPrim {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetTrc {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "bt.1886")]
    Bt1886,
    #[serde(rename = "srgb")]
    Srgb,
    #[serde(rename = "linear")]
    Linear,
    #[serde(rename = "gamma1.8")]
    Gamma1_8,
    #[serde(rename = "gamma2.0")]
    Gamma2_0,
    #[serde(rename = "gamma2.2")]
    Gamma2_2,
    #[serde(rename = "gamma2.4")]
    Gamma2_4,
    #[serde(rename = "gamma2.6")]
    Gamma2_6,
    #[serde(rename = "gamma2.8")]
    Gamma2_8,
    #[serde(rename = "prophoto")]
    Prophoto,
    #[serde(rename = "pq")]
    Pq,
    #[serde(rename = "hlg")]
    Hlg,
    #[serde(rename = "v-log")]
    VLog,
    #[serde(rename = "s-log1")]
    SLog1,
    #[serde(rename = "s-log2")]
    SLog2,
    #[serde(rename = "st428")]
    St428,
    #[serde(rename = "scrgb")]
    Scrgb,
}

impl PlainProperty for TargetTrc {
    type Value = Self;

    const NAME: &CStr = c"target-trc";
}

impl GetProperty for TargetTrc {}

impl SetProperty for TargetTrc {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetPeak {
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Nits(i64),
}

impl PlainProperty for TargetPeak {
    type Value = Self;

    const NAME: &CStr = c"target-peak";
}

impl GetProperty for TargetPeak {}

impl SetProperty for TargetPeak {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HdrReferenceWhite {
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Nits(i64),
}

impl PlainProperty for HdrReferenceWhite {
    type Value = Self;

    const NAME: &CStr = c"hdr-reference-white";
}

impl GetProperty for HdrReferenceWhite {}

impl SetProperty for HdrReferenceWhite {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SdrAdjustGamma {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "no")]
    No,
}

impl PlainProperty for SdrAdjustGamma {
    type Value = Self;

    const NAME: &CStr = c"sdr-adjust-gamma";
}

impl GetProperty for SdrAdjustGamma {}

impl SetProperty for SdrAdjustGamma {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TreatSrgbAsPower22 {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "input")]
    Input,
    #[serde(rename = "output")]
    Output,
    #[serde(rename = "both")]
    Both,
    #[serde(rename = "auto")]
    Auto,
}

impl PlainProperty for TreatSrgbAsPower22 {
    type Value = Self;

    const NAME: &CStr = c"treat-srgb-as-power22";
}

impl GetProperty for TreatSrgbAsPower22 {}

impl SetProperty for TreatSrgbAsPower22 {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetContrast {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "inf")]
    Inf,
    #[serde(untagged)]
    Ratio(i64),
}

impl PlainProperty for TargetContrast {
    type Value = Self;

    const NAME: &CStr = c"target-contrast";
}

impl GetProperty for TargetContrast {}

impl SetProperty for TargetContrast {}

pub struct TargetGamut;

impl PlainProperty for TargetGamut {
    type Value = CString;

    const NAME: &CStr = c"target-gamut";
}

impl GetProperty for TargetGamut {}

impl SetProperty for TargetGamut {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToneMapping {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "clip")]
    Clip,
    #[serde(rename = "mobius")]
    Mobius,
    #[serde(rename = "reinhard")]
    Reinhard,
    #[serde(rename = "hable")]
    Hable,
    #[serde(rename = "gamma")]
    Gamma,
    #[serde(rename = "linear")]
    Linear,
    #[serde(rename = "spline")]
    Spline,
    #[serde(rename = "bt.2390")]
    Bt2390,
    #[serde(rename = "bt.2446a")]
    Bt2446A,
    #[serde(rename = "st2094-40")]
    St209440,
    #[serde(rename = "st2094-10")]
    St209410,
}

impl PlainProperty for ToneMapping {
    type Value = Self;

    const NAME: &CStr = c"tone-mapping";
}

impl GetProperty for ToneMapping {}

impl SetProperty for ToneMapping {}

pub struct ToneMappingParam;

impl PlainProperty for ToneMappingParam {
    type Value = DefaultOr<f32>;

    const NAME: &CStr = c"tone-mapping-param";
}

impl GetProperty for ToneMappingParam {}

impl SetProperty for ToneMappingParam {}

pub struct InverseToneMapping;

impl PlainProperty for InverseToneMapping {
    type Value = bool;

    const NAME: &CStr = c"inverse-tone-mapping";
}

impl GetProperty for InverseToneMapping {}

impl SetProperty for InverseToneMapping {}

pub struct ToneMappingMaxBoost;

impl PlainProperty for ToneMappingMaxBoost {
    type Value = f32;

    const NAME: &CStr = c"tone-mapping-max-boost";
}

impl GetProperty for ToneMappingMaxBoost {}

impl SetProperty for ToneMappingMaxBoost {}

pub struct ToneMappingVisualize;

impl PlainProperty for ToneMappingVisualize {
    type Value = bool;

    const NAME: &CStr = c"tone-mapping-visualize";
}

impl GetProperty for ToneMappingVisualize {}

impl SetProperty for ToneMappingVisualize {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GamutMappingMode {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "clip")]
    Clip,
    #[serde(rename = "perceptual")]
    Perceptual,
    #[serde(rename = "relative")]
    Relative,
    #[serde(rename = "saturation")]
    Saturation,
    #[serde(rename = "absolute")]
    Absolute,
    #[serde(rename = "desaturate")]
    Desaturate,
    #[serde(rename = "darken")]
    Darken,
    #[serde(rename = "warn")]
    Warn,
    #[serde(rename = "linear")]
    Linear,
}

impl PlainProperty for GamutMappingMode {
    type Value = Self;

    const NAME: &CStr = c"gamut-mapping-mode";
}

impl GetProperty for GamutMappingMode {}

impl SetProperty for GamutMappingMode {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HdrComputePeak {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "no")]
    No,
}

impl PlainProperty for HdrComputePeak {
    type Value = Self;

    const NAME: &CStr = c"hdr-compute-peak";
}

impl GetProperty for HdrComputePeak {}

impl SetProperty for HdrComputePeak {}

pub struct HdrPeakPercentile;

impl PlainProperty for HdrPeakPercentile {
    type Value = f32;

    const NAME: &CStr = c"hdr-peak-percentile";
}

impl GetProperty for HdrPeakPercentile {}

impl SetProperty for HdrPeakPercentile {}

pub struct HdrPeakDecayRate;

impl PlainProperty for HdrPeakDecayRate {
    type Value = f32;

    const NAME: &CStr = c"hdr-peak-decay-rate";
}

impl GetProperty for HdrPeakDecayRate {}

impl SetProperty for HdrPeakDecayRate {}

pub struct HdrSceneThresholdLow;

impl PlainProperty for HdrSceneThresholdLow {
    type Value = f32;

    const NAME: &CStr = c"hdr-scene-threshold-low";
}

impl GetProperty for HdrSceneThresholdLow {}

impl SetProperty for HdrSceneThresholdLow {}

pub struct HdrSceneThresholdHigh;

impl PlainProperty for HdrSceneThresholdHigh {
    type Value = f32;

    const NAME: &CStr = c"hdr-scene-threshold-high";
}

impl GetProperty for HdrSceneThresholdHigh {}

impl SetProperty for HdrSceneThresholdHigh {}

pub struct HdrContrastRecovery;

impl PlainProperty for HdrContrastRecovery {
    type Value = f32;

    const NAME: &CStr = c"hdr-contrast-recovery";
}

impl GetProperty for HdrContrastRecovery {}

impl SetProperty for HdrContrastRecovery {}

pub struct HdrContrastSmoothness;

impl PlainProperty for HdrContrastSmoothness {
    type Value = f32;

    const NAME: &CStr = c"hdr-contrast-smoothness";
}

impl GetProperty for HdrContrastSmoothness {}

impl SetProperty for HdrContrastSmoothness {}

pub struct HdrMasteringClip;

impl PlainProperty for HdrMasteringClip {
    type Value = f32;

    const NAME: &CStr = c"hdr-mastering-clip";
}

impl GetProperty for HdrMasteringClip {}

impl SetProperty for HdrMasteringClip {}

pub struct HdrFilmStrength;

impl PlainProperty for HdrFilmStrength {
    type Value = f32;

    const NAME: &CStr = c"hdr-film-strength";
}

impl GetProperty for HdrFilmStrength {}

impl SetProperty for HdrFilmStrength {}

pub struct OpenglPbo;

impl PlainProperty for OpenglPbo {
    type Value = bool;

    const NAME: &CStr = c"opengl-pbo";
}

impl GetProperty for OpenglPbo {}

impl SetProperty for OpenglPbo {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Scale {
    #[serde(rename = "bilinear")]
    Bilinear,
    #[serde(rename = "bicubic_fast")]
    BicubicFast,
    #[serde(rename = "oversample")]
    Oversample,
    #[serde(rename = "spline16")]
    Spline16,
    #[serde(rename = "spline36")]
    Spline36,
    #[serde(rename = "spline64")]
    Spline64,
    #[serde(rename = "sinc")]
    Sinc,
    #[serde(rename = "lanczos")]
    Lanczos,
    #[serde(rename = "ginseng")]
    Ginseng,
    #[serde(rename = "bicubic")]
    Bicubic,
    #[serde(rename = "hermite")]
    Hermite,
    #[serde(rename = "catmull_rom")]
    CatmullRom,
    #[serde(rename = "mitchell")]
    Mitchell,
    #[serde(rename = "robidoux")]
    Robidoux,
    #[serde(rename = "robidouxsharp")]
    Robidouxsharp,
    #[serde(rename = "box")]
    Box,
    #[serde(rename = "nearest")]
    Nearest,
    #[serde(rename = "triangle")]
    Triangle,
    #[serde(rename = "gaussian")]
    Gaussian,
    #[serde(rename = "jinc")]
    Jinc,
    #[serde(rename = "ewa_lanczos")]
    EwaLanczos,
    #[serde(rename = "ewa_hanning")]
    EwaHanning,
    #[serde(rename = "ewa_ginseng")]
    EwaGinseng,
    #[serde(rename = "ewa_lanczossharp")]
    EwaLanczossharp,
    #[serde(rename = "ewa_lanczos4sharpest")]
    EwaLanczos4Sharpest,
    #[serde(rename = "ewa_lanczossoft")]
    EwaLanczossoft,
    #[serde(rename = "haasnsoft")]
    Haasnsoft,
    #[serde(rename = "ewa_robidoux")]
    EwaRobidoux,
    #[serde(rename = "ewa_robidouxsharp")]
    EwaRobidouxsharp,
    #[serde(rename = "bartlett")]
    Bartlett,
    #[serde(rename = "cosine")]
    Cosine,
    #[serde(rename = "hanning")]
    Hanning,
    #[serde(rename = "tukey")]
    Tukey,
    #[serde(rename = "hamming")]
    Hamming,
    #[serde(rename = "quadric")]
    Quadric,
    #[serde(rename = "welch")]
    Welch,
    #[serde(rename = "kaiser")]
    Kaiser,
    #[serde(rename = "blackman")]
    Blackman,
    #[serde(rename = "sphinx")]
    Sphinx,
}

impl PlainProperty for Scale {
    type Value = Self;

    const NAME: &CStr = c"scale";
}

impl GetProperty for Scale {}

impl SetProperty for Scale {}

pub struct ScaleParam1;

impl PlainProperty for ScaleParam1 {
    type Value = DefaultOr<f32>;

    const NAME: &CStr = c"scale-param1";
}

impl GetProperty for ScaleParam1 {}

impl SetProperty for ScaleParam1 {}

pub struct ScaleParam2;

impl PlainProperty for ScaleParam2 {
    type Value = DefaultOr<f32>;

    const NAME: &CStr = c"scale-param2";
}

impl GetProperty for ScaleParam2 {}

impl SetProperty for ScaleParam2 {}

pub struct ScaleBlur;

impl PlainProperty for ScaleBlur {
    type Value = f32;

    const NAME: &CStr = c"scale-blur";
}

impl GetProperty for ScaleBlur {}

impl SetProperty for ScaleBlur {}

pub struct ScaleTaper;

impl PlainProperty for ScaleTaper {
    type Value = f32;

    const NAME: &CStr = c"scale-taper";
}

impl GetProperty for ScaleTaper {}

impl SetProperty for ScaleTaper {}

pub struct ScaleWparam;

impl PlainProperty for ScaleWparam {
    type Value = DefaultOr<f32>;

    const NAME: &CStr = c"scale-wparam";
}

impl GetProperty for ScaleWparam {}

impl SetProperty for ScaleWparam {}

pub struct ScaleWtaper;

impl PlainProperty for ScaleWtaper {
    type Value = f32;

    const NAME: &CStr = c"scale-wtaper";
}

impl GetProperty for ScaleWtaper {}

impl SetProperty for ScaleWtaper {}

pub struct ScaleClamp;

impl PlainProperty for ScaleClamp {
    type Value = f32;

    const NAME: &CStr = c"scale-clamp";
}

impl GetProperty for ScaleClamp {}

impl SetProperty for ScaleClamp {}

pub struct ScaleRadius;

impl PlainProperty for ScaleRadius {
    type Value = f32;

    const NAME: &CStr = c"scale-radius";
}

impl GetProperty for ScaleRadius {}

impl SetProperty for ScaleRadius {}

pub struct ScaleAntiring;

impl PlainProperty for ScaleAntiring {
    type Value = f32;

    const NAME: &CStr = c"scale-antiring";
}

impl GetProperty for ScaleAntiring {}

impl SetProperty for ScaleAntiring {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScaleWindow {
    #[serde(rename = "")]
    None,
    #[serde(rename = "bartlett")]
    Bartlett,
    #[serde(rename = "cosine")]
    Cosine,
    #[serde(rename = "hanning")]
    Hanning,
    #[serde(rename = "tukey")]
    Tukey,
    #[serde(rename = "hamming")]
    Hamming,
    #[serde(rename = "quadric")]
    Quadric,
    #[serde(rename = "welch")]
    Welch,
    #[serde(rename = "kaiser")]
    Kaiser,
    #[serde(rename = "blackman")]
    Blackman,
    #[serde(rename = "sphinx")]
    Sphinx,
    #[serde(rename = "jinc")]
    Jinc,
}

impl PlainProperty for ScaleWindow {
    type Value = Self;

    const NAME: &CStr = c"scale-window";
}

impl GetProperty for ScaleWindow {}

impl SetProperty for ScaleWindow {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dscale {
    #[serde(rename = "")]
    None,
    #[serde(rename = "bilinear")]
    Bilinear,
    #[serde(rename = "bicubic_fast")]
    BicubicFast,
    #[serde(rename = "oversample")]
    Oversample,
    #[serde(rename = "spline16")]
    Spline16,
    #[serde(rename = "spline36")]
    Spline36,
    #[serde(rename = "spline64")]
    Spline64,
    #[serde(rename = "sinc")]
    Sinc,
    #[serde(rename = "lanczos")]
    Lanczos,
    #[serde(rename = "ginseng")]
    Ginseng,
    #[serde(rename = "bicubic")]
    Bicubic,
    #[serde(rename = "hermite")]
    Hermite,
    #[serde(rename = "catmull_rom")]
    CatmullRom,
    #[serde(rename = "mitchell")]
    Mitchell,
    #[serde(rename = "robidoux")]
    Robidoux,
    #[serde(rename = "robidouxsharp")]
    Robidouxsharp,
    #[serde(rename = "box")]
    Box,
    #[serde(rename = "nearest")]
    Nearest,
    #[serde(rename = "triangle")]
    Triangle,
    #[serde(rename = "gaussian")]
    Gaussian,
    #[serde(rename = "jinc")]
    Jinc,
    #[serde(rename = "ewa_lanczos")]
    EwaLanczos,
    #[serde(rename = "ewa_hanning")]
    EwaHanning,
    #[serde(rename = "ewa_ginseng")]
    EwaGinseng,
    #[serde(rename = "ewa_lanczossharp")]
    EwaLanczossharp,
    #[serde(rename = "ewa_lanczos4sharpest")]
    EwaLanczos4Sharpest,
    #[serde(rename = "ewa_lanczossoft")]
    EwaLanczossoft,
    #[serde(rename = "haasnsoft")]
    Haasnsoft,
    #[serde(rename = "ewa_robidoux")]
    EwaRobidoux,
    #[serde(rename = "ewa_robidouxsharp")]
    EwaRobidouxsharp,
    #[serde(rename = "bartlett")]
    Bartlett,
    #[serde(rename = "cosine")]
    Cosine,
    #[serde(rename = "hanning")]
    Hanning,
    #[serde(rename = "tukey")]
    Tukey,
    #[serde(rename = "hamming")]
    Hamming,
    #[serde(rename = "quadric")]
    Quadric,
    #[serde(rename = "welch")]
    Welch,
    #[serde(rename = "kaiser")]
    Kaiser,
    #[serde(rename = "blackman")]
    Blackman,
    #[serde(rename = "sphinx")]
    Sphinx,
}

impl PlainProperty for Dscale {
    type Value = Self;

    const NAME: &CStr = c"dscale";
}

impl GetProperty for Dscale {}

impl SetProperty for Dscale {}

pub struct DscaleParam1;

impl PlainProperty for DscaleParam1 {
    type Value = DefaultOr<f32>;

    const NAME: &CStr = c"dscale-param1";
}

impl GetProperty for DscaleParam1 {}

impl SetProperty for DscaleParam1 {}

pub struct DscaleParam2;

impl PlainProperty for DscaleParam2 {
    type Value = DefaultOr<f32>;

    const NAME: &CStr = c"dscale-param2";
}

impl GetProperty for DscaleParam2 {}

impl SetProperty for DscaleParam2 {}

pub struct DscaleBlur;

impl PlainProperty for DscaleBlur {
    type Value = f32;

    const NAME: &CStr = c"dscale-blur";
}

impl GetProperty for DscaleBlur {}

impl SetProperty for DscaleBlur {}

pub struct DscaleTaper;

impl PlainProperty for DscaleTaper {
    type Value = f32;

    const NAME: &CStr = c"dscale-taper";
}

impl GetProperty for DscaleTaper {}

impl SetProperty for DscaleTaper {}

pub struct DscaleWparam;

impl PlainProperty for DscaleWparam {
    type Value = DefaultOr<f32>;

    const NAME: &CStr = c"dscale-wparam";
}

impl GetProperty for DscaleWparam {}

impl SetProperty for DscaleWparam {}

pub struct DscaleWtaper;

impl PlainProperty for DscaleWtaper {
    type Value = f32;

    const NAME: &CStr = c"dscale-wtaper";
}

impl GetProperty for DscaleWtaper {}

impl SetProperty for DscaleWtaper {}

pub struct DscaleClamp;

impl PlainProperty for DscaleClamp {
    type Value = f32;

    const NAME: &CStr = c"dscale-clamp";
}

impl GetProperty for DscaleClamp {}

impl SetProperty for DscaleClamp {}

pub struct DscaleRadius;

impl PlainProperty for DscaleRadius {
    type Value = f32;

    const NAME: &CStr = c"dscale-radius";
}

impl GetProperty for DscaleRadius {}

impl SetProperty for DscaleRadius {}

pub struct DscaleAntiring;

impl PlainProperty for DscaleAntiring {
    type Value = f32;

    const NAME: &CStr = c"dscale-antiring";
}

impl GetProperty for DscaleAntiring {}

impl SetProperty for DscaleAntiring {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DscaleWindow {
    #[serde(rename = "")]
    None,
    #[serde(rename = "bartlett")]
    Bartlett,
    #[serde(rename = "cosine")]
    Cosine,
    #[serde(rename = "hanning")]
    Hanning,
    #[serde(rename = "tukey")]
    Tukey,
    #[serde(rename = "hamming")]
    Hamming,
    #[serde(rename = "quadric")]
    Quadric,
    #[serde(rename = "welch")]
    Welch,
    #[serde(rename = "kaiser")]
    Kaiser,
    #[serde(rename = "blackman")]
    Blackman,
    #[serde(rename = "sphinx")]
    Sphinx,
    #[serde(rename = "jinc")]
    Jinc,
}

impl PlainProperty for DscaleWindow {
    type Value = Self;

    const NAME: &CStr = c"dscale-window";
}

impl GetProperty for DscaleWindow {}

impl SetProperty for DscaleWindow {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cscale {
    #[serde(rename = "")]
    None,
    #[serde(rename = "bilinear")]
    Bilinear,
    #[serde(rename = "bicubic_fast")]
    BicubicFast,
    #[serde(rename = "oversample")]
    Oversample,
    #[serde(rename = "spline16")]
    Spline16,
    #[serde(rename = "spline36")]
    Spline36,
    #[serde(rename = "spline64")]
    Spline64,
    #[serde(rename = "sinc")]
    Sinc,
    #[serde(rename = "lanczos")]
    Lanczos,
    #[serde(rename = "ginseng")]
    Ginseng,
    #[serde(rename = "bicubic")]
    Bicubic,
    #[serde(rename = "hermite")]
    Hermite,
    #[serde(rename = "catmull_rom")]
    CatmullRom,
    #[serde(rename = "mitchell")]
    Mitchell,
    #[serde(rename = "robidoux")]
    Robidoux,
    #[serde(rename = "robidouxsharp")]
    Robidouxsharp,
    #[serde(rename = "box")]
    Box,
    #[serde(rename = "nearest")]
    Nearest,
    #[serde(rename = "triangle")]
    Triangle,
    #[serde(rename = "gaussian")]
    Gaussian,
    #[serde(rename = "jinc")]
    Jinc,
    #[serde(rename = "ewa_lanczos")]
    EwaLanczos,
    #[serde(rename = "ewa_hanning")]
    EwaHanning,
    #[serde(rename = "ewa_ginseng")]
    EwaGinseng,
    #[serde(rename = "ewa_lanczossharp")]
    EwaLanczossharp,
    #[serde(rename = "ewa_lanczos4sharpest")]
    EwaLanczos4Sharpest,
    #[serde(rename = "ewa_lanczossoft")]
    EwaLanczossoft,
    #[serde(rename = "haasnsoft")]
    Haasnsoft,
    #[serde(rename = "ewa_robidoux")]
    EwaRobidoux,
    #[serde(rename = "ewa_robidouxsharp")]
    EwaRobidouxsharp,
    #[serde(rename = "bartlett")]
    Bartlett,
    #[serde(rename = "cosine")]
    Cosine,
    #[serde(rename = "hanning")]
    Hanning,
    #[serde(rename = "tukey")]
    Tukey,
    #[serde(rename = "hamming")]
    Hamming,
    #[serde(rename = "quadric")]
    Quadric,
    #[serde(rename = "welch")]
    Welch,
    #[serde(rename = "kaiser")]
    Kaiser,
    #[serde(rename = "blackman")]
    Blackman,
    #[serde(rename = "sphinx")]
    Sphinx,
}

impl PlainProperty for Cscale {
    type Value = Self;

    const NAME: &CStr = c"cscale";
}

impl GetProperty for Cscale {}

impl SetProperty for Cscale {}

pub struct CscaleParam1;

impl PlainProperty for CscaleParam1 {
    type Value = DefaultOr<f32>;

    const NAME: &CStr = c"cscale-param1";
}

impl GetProperty for CscaleParam1 {}

impl SetProperty for CscaleParam1 {}

pub struct CscaleParam2;

impl PlainProperty for CscaleParam2 {
    type Value = DefaultOr<f32>;

    const NAME: &CStr = c"cscale-param2";
}

impl GetProperty for CscaleParam2 {}

impl SetProperty for CscaleParam2 {}

pub struct CscaleBlur;

impl PlainProperty for CscaleBlur {
    type Value = f32;

    const NAME: &CStr = c"cscale-blur";
}

impl GetProperty for CscaleBlur {}

impl SetProperty for CscaleBlur {}

pub struct CscaleTaper;

impl PlainProperty for CscaleTaper {
    type Value = f32;

    const NAME: &CStr = c"cscale-taper";
}

impl GetProperty for CscaleTaper {}

impl SetProperty for CscaleTaper {}

pub struct CscaleWparam;

impl PlainProperty for CscaleWparam {
    type Value = DefaultOr<f32>;

    const NAME: &CStr = c"cscale-wparam";
}

impl GetProperty for CscaleWparam {}

impl SetProperty for CscaleWparam {}

pub struct CscaleWtaper;

impl PlainProperty for CscaleWtaper {
    type Value = f32;

    const NAME: &CStr = c"cscale-wtaper";
}

impl GetProperty for CscaleWtaper {}

impl SetProperty for CscaleWtaper {}

pub struct CscaleClamp;

impl PlainProperty for CscaleClamp {
    type Value = f32;

    const NAME: &CStr = c"cscale-clamp";
}

impl GetProperty for CscaleClamp {}

impl SetProperty for CscaleClamp {}

pub struct CscaleRadius;

impl PlainProperty for CscaleRadius {
    type Value = f32;

    const NAME: &CStr = c"cscale-radius";
}

impl GetProperty for CscaleRadius {}

impl SetProperty for CscaleRadius {}

pub struct CscaleAntiring;

impl PlainProperty for CscaleAntiring {
    type Value = f32;

    const NAME: &CStr = c"cscale-antiring";
}

impl GetProperty for CscaleAntiring {}

impl SetProperty for CscaleAntiring {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CscaleWindow {
    #[serde(rename = "")]
    None,
    #[serde(rename = "bartlett")]
    Bartlett,
    #[serde(rename = "cosine")]
    Cosine,
    #[serde(rename = "hanning")]
    Hanning,
    #[serde(rename = "tukey")]
    Tukey,
    #[serde(rename = "hamming")]
    Hamming,
    #[serde(rename = "quadric")]
    Quadric,
    #[serde(rename = "welch")]
    Welch,
    #[serde(rename = "kaiser")]
    Kaiser,
    #[serde(rename = "blackman")]
    Blackman,
    #[serde(rename = "sphinx")]
    Sphinx,
    #[serde(rename = "jinc")]
    Jinc,
}

impl PlainProperty for CscaleWindow {
    type Value = Self;

    const NAME: &CStr = c"cscale-window";
}

impl GetProperty for CscaleWindow {}

impl SetProperty for CscaleWindow {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tscale {
    #[serde(rename = "oversample")]
    Oversample,
    #[serde(rename = "linear")]
    Linear,
    #[serde(rename = "spline16")]
    Spline16,
    #[serde(rename = "spline36")]
    Spline36,
    #[serde(rename = "spline64")]
    Spline64,
    #[serde(rename = "sinc")]
    Sinc,
    #[serde(rename = "lanczos")]
    Lanczos,
    #[serde(rename = "ginseng")]
    Ginseng,
    #[serde(rename = "bicubic")]
    Bicubic,
    #[serde(rename = "hermite")]
    Hermite,
    #[serde(rename = "catmull_rom")]
    CatmullRom,
    #[serde(rename = "mitchell")]
    Mitchell,
    #[serde(rename = "robidoux")]
    Robidoux,
    #[serde(rename = "robidouxsharp")]
    Robidouxsharp,
    #[serde(rename = "box")]
    Box,
    #[serde(rename = "nearest")]
    Nearest,
    #[serde(rename = "triangle")]
    Triangle,
    #[serde(rename = "gaussian")]
    Gaussian,
    #[serde(rename = "bartlett")]
    Bartlett,
    #[serde(rename = "cosine")]
    Cosine,
    #[serde(rename = "hanning")]
    Hanning,
    #[serde(rename = "tukey")]
    Tukey,
    #[serde(rename = "hamming")]
    Hamming,
    #[serde(rename = "quadric")]
    Quadric,
    #[serde(rename = "welch")]
    Welch,
    #[serde(rename = "kaiser")]
    Kaiser,
    #[serde(rename = "blackman")]
    Blackman,
    #[serde(rename = "sphinx")]
    Sphinx,
    #[serde(rename = "jinc")]
    Jinc,
}

impl PlainProperty for Tscale {
    type Value = Self;

    const NAME: &CStr = c"tscale";
}

impl GetProperty for Tscale {}

impl SetProperty for Tscale {}

pub struct TscaleParam1;

impl PlainProperty for TscaleParam1 {
    type Value = DefaultOr<f32>;

    const NAME: &CStr = c"tscale-param1";
}

impl GetProperty for TscaleParam1 {}

impl SetProperty for TscaleParam1 {}

pub struct TscaleParam2;

impl PlainProperty for TscaleParam2 {
    type Value = DefaultOr<f32>;

    const NAME: &CStr = c"tscale-param2";
}

impl GetProperty for TscaleParam2 {}

impl SetProperty for TscaleParam2 {}

pub struct TscaleBlur;

impl PlainProperty for TscaleBlur {
    type Value = f32;

    const NAME: &CStr = c"tscale-blur";
}

impl GetProperty for TscaleBlur {}

impl SetProperty for TscaleBlur {}

pub struct TscaleTaper;

impl PlainProperty for TscaleTaper {
    type Value = f32;

    const NAME: &CStr = c"tscale-taper";
}

impl GetProperty for TscaleTaper {}

impl SetProperty for TscaleTaper {}

pub struct TscaleWparam;

impl PlainProperty for TscaleWparam {
    type Value = DefaultOr<f32>;

    const NAME: &CStr = c"tscale-wparam";
}

impl GetProperty for TscaleWparam {}

impl SetProperty for TscaleWparam {}

pub struct TscaleWtaper;

impl PlainProperty for TscaleWtaper {
    type Value = f32;

    const NAME: &CStr = c"tscale-wtaper";
}

impl GetProperty for TscaleWtaper {}

impl SetProperty for TscaleWtaper {}

pub struct TscaleClamp;

impl PlainProperty for TscaleClamp {
    type Value = f32;

    const NAME: &CStr = c"tscale-clamp";
}

impl GetProperty for TscaleClamp {}

impl SetProperty for TscaleClamp {}

pub struct TscaleRadius;

impl PlainProperty for TscaleRadius {
    type Value = f32;

    const NAME: &CStr = c"tscale-radius";
}

impl GetProperty for TscaleRadius {}

impl SetProperty for TscaleRadius {}

pub struct TscaleAntiring;

impl PlainProperty for TscaleAntiring {
    type Value = f32;

    const NAME: &CStr = c"tscale-antiring";
}

impl GetProperty for TscaleAntiring {}

impl SetProperty for TscaleAntiring {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TscaleWindow {
    #[serde(rename = "")]
    None,
    #[serde(rename = "bartlett")]
    Bartlett,
    #[serde(rename = "cosine")]
    Cosine,
    #[serde(rename = "hanning")]
    Hanning,
    #[serde(rename = "tukey")]
    Tukey,
    #[serde(rename = "hamming")]
    Hamming,
    #[serde(rename = "quadric")]
    Quadric,
    #[serde(rename = "welch")]
    Welch,
    #[serde(rename = "kaiser")]
    Kaiser,
    #[serde(rename = "blackman")]
    Blackman,
    #[serde(rename = "sphinx")]
    Sphinx,
    #[serde(rename = "jinc")]
    Jinc,
}

impl PlainProperty for TscaleWindow {
    type Value = Self;

    const NAME: &CStr = c"tscale-window";
}

impl GetProperty for TscaleWindow {}

impl SetProperty for TscaleWindow {}

pub struct ScalerResizesOnly;

impl PlainProperty for ScalerResizesOnly {
    type Value = bool;

    const NAME: &CStr = c"scaler-resizes-only";
}

impl GetProperty for ScalerResizesOnly {}

impl SetProperty for ScalerResizesOnly {}

pub struct CorrectDownscaling;

impl PlainProperty for CorrectDownscaling {
    type Value = bool;

    const NAME: &CStr = c"correct-downscaling";
}

impl GetProperty for CorrectDownscaling {}

impl SetProperty for CorrectDownscaling {}

pub struct LinearDownscaling;

impl PlainProperty for LinearDownscaling {
    type Value = bool;

    const NAME: &CStr = c"linear-downscaling";
}

impl GetProperty for LinearDownscaling {}

impl SetProperty for LinearDownscaling {}

pub struct LinearUpscaling;

impl PlainProperty for LinearUpscaling {
    type Value = bool;

    const NAME: &CStr = c"linear-upscaling";
}

impl GetProperty for LinearUpscaling {}

impl SetProperty for LinearUpscaling {}

pub struct SigmoidUpscaling;

impl PlainProperty for SigmoidUpscaling {
    type Value = bool;

    const NAME: &CStr = c"sigmoid-upscaling";
}

impl GetProperty for SigmoidUpscaling {}

impl SetProperty for SigmoidUpscaling {}

pub struct SigmoidCenter;

impl PlainProperty for SigmoidCenter {
    type Value = f32;

    const NAME: &CStr = c"sigmoid-center";
}

impl GetProperty for SigmoidCenter {}

impl SetProperty for SigmoidCenter {}

pub struct SigmoidSlope;

impl PlainProperty for SigmoidSlope {
    type Value = f32;

    const NAME: &CStr = c"sigmoid-slope";
}

impl GetProperty for SigmoidSlope {}

impl SetProperty for SigmoidSlope {}

pub struct FboFormat;

impl PlainProperty for FboFormat {
    type Value = CString;

    const NAME: &CStr = c"fbo-format";
}

impl GetProperty for FboFormat {}

impl SetProperty for FboFormat {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DitherDepth {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Bits(i64),
}

impl PlainProperty for DitherDepth {
    type Value = Self;

    const NAME: &CStr = c"dither-depth";
}

impl GetProperty for DitherDepth {}

impl SetProperty for DitherDepth {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dither {
    #[serde(rename = "fruit")]
    Fruit,
    #[serde(rename = "ordered")]
    Ordered,
    #[serde(rename = "error-diffusion")]
    ErrorDiffusion,
    #[serde(rename = "no")]
    No,
}

impl PlainProperty for Dither {
    type Value = Self;

    const NAME: &CStr = c"dither";
}

impl GetProperty for Dither {}

impl SetProperty for Dither {}

pub struct DitherSizeFruit;

impl PlainProperty for DitherSizeFruit {
    type Value = i64;

    const NAME: &CStr = c"dither-size-fruit";
}

impl GetProperty for DitherSizeFruit {}

impl SetProperty for DitherSizeFruit {}

pub struct TemporalDither;

impl PlainProperty for TemporalDither {
    type Value = bool;

    const NAME: &CStr = c"temporal-dither";
}

impl GetProperty for TemporalDither {}

impl SetProperty for TemporalDither {}

pub struct TemporalDitherPeriod;

impl PlainProperty for TemporalDitherPeriod {
    type Value = i64;

    const NAME: &CStr = c"temporal-dither-period";
}

impl GetProperty for TemporalDitherPeriod {}

impl SetProperty for TemporalDitherPeriod {}

pub struct ErrorDiffusion;

impl PlainProperty for ErrorDiffusion {
    type Value = CString;

    const NAME: &CStr = c"error-diffusion";
}

impl GetProperty for ErrorDiffusion {}

impl SetProperty for ErrorDiffusion {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Background {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "color")]
    Color,
    #[serde(rename = "tiles")]
    Tiles,
}

impl PlainProperty for Background {
    type Value = Self;

    const NAME: &CStr = c"background";
}

impl GetProperty for Background {}

impl SetProperty for Background {}

pub struct OpenglRectangleTextures;

impl PlainProperty for OpenglRectangleTextures {
    type Value = bool;

    const NAME: &CStr = c"opengl-rectangle-textures";
}

impl GetProperty for OpenglRectangleTextures {}

impl SetProperty for OpenglRectangleTextures {}

pub struct BackgroundColor;

impl PlainProperty for BackgroundColor {
    type Value = Color;

    const NAME: &CStr = c"background-color";
}

impl GetProperty for BackgroundColor {}

impl SetProperty for BackgroundColor {}

pub struct BackgroundTileColor0;

impl PlainProperty for BackgroundTileColor0 {
    type Value = Color;

    const NAME: &CStr = c"background-tile-color-0";
}

impl GetProperty for BackgroundTileColor0 {}

impl SetProperty for BackgroundTileColor0 {}

pub struct BackgroundTileColor1;

impl PlainProperty for BackgroundTileColor1 {
    type Value = Color;

    const NAME: &CStr = c"background-tile-color-1";
}

impl GetProperty for BackgroundTileColor1 {}

impl SetProperty for BackgroundTileColor1 {}

pub struct BackgroundTileSize;

impl PlainProperty for BackgroundTileSize {
    type Value = i64;

    const NAME: &CStr = c"background-tile-size";
}

impl GetProperty for BackgroundTileSize {}

impl SetProperty for BackgroundTileSize {}

pub struct Interpolation;

impl PlainProperty for Interpolation {
    type Value = bool;

    const NAME: &CStr = c"interpolation";
}

impl GetProperty for Interpolation {}

impl SetProperty for Interpolation {}

pub struct InterpolationThreshold;

impl PlainProperty for InterpolationThreshold {
    type Value = f32;

    const NAME: &CStr = c"interpolation-threshold";
}

impl GetProperty for InterpolationThreshold {}

impl SetProperty for InterpolationThreshold {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlendSubtitles {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "video")]
    Video,
}

impl PlainProperty for BlendSubtitles {
    type Value = Self;

    const NAME: &CStr = c"blend-subtitles";
}

impl GetProperty for BlendSubtitles {}

impl SetProperty for BlendSubtitles {}

pub struct GlslShaders;

impl PlainProperty for GlslShaders {
    type Value = Vec<CString>;

    const NAME: &CStr = c"glsl-shaders";
}

impl GetProperty for GlslShaders {}

impl SetProperty for GlslShaders {}

pub struct GlslShaderOpts;

impl PlainProperty for GlslShaderOpts {
    // type: Key/value list
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"glsl-shader-opts";
}

impl GetProperty for GlslShaderOpts {}

impl SetProperty for GlslShaderOpts {}

pub struct Deband;

impl PlainProperty for Deband {
    type Value = bool;

    const NAME: &CStr = c"deband";
}

impl GetProperty for Deband {}

impl SetProperty for Deband {}

pub struct Sharpen;

impl PlainProperty for Sharpen {
    type Value = f32;

    const NAME: &CStr = c"sharpen";
}

impl GetProperty for Sharpen {}

impl SetProperty for Sharpen {}

pub struct GpuTexPadX;

impl PlainProperty for GpuTexPadX {
    type Value = i64;

    const NAME: &CStr = c"gpu-tex-pad-x";
}

impl GetProperty for GpuTexPadX {}

impl SetProperty for GpuTexPadX {}

pub struct GpuTexPadY;

impl PlainProperty for GpuTexPadY {
    type Value = i64;

    const NAME: &CStr = c"gpu-tex-pad-y";
}

impl GetProperty for GpuTexPadY {}

impl SetProperty for GpuTexPadY {}

pub struct GpuShaderCache;

impl PlainProperty for GpuShaderCache {
    type Value = bool;

    const NAME: &CStr = c"gpu-shader-cache";
}

impl GetProperty for GpuShaderCache {}

impl SetProperty for GpuShaderCache {}

pub struct GpuShaderCacheDir;

impl PlainProperty for GpuShaderCacheDir {
    type Value = CString;

    const NAME: &CStr = c"gpu-shader-cache-dir";
}

impl GetProperty for GpuShaderCacheDir {}

impl SetProperty for GpuShaderCacheDir {}

pub struct GpuHwdecInterop;

impl PlainProperty for GpuHwdecInterop {
    type Value = CString;

    const NAME: &CStr = c"gpu-hwdec-interop";
}

impl GetProperty for GpuHwdecInterop {}

impl SetProperty for GpuHwdecInterop {}

pub struct DebandIterations;

impl PlainProperty for DebandIterations {
    type Value = i64;

    const NAME: &CStr = c"deband-iterations";
}

impl GetProperty for DebandIterations {}

impl SetProperty for DebandIterations {}

pub struct DebandThreshold;

impl PlainProperty for DebandThreshold {
    type Value = f32;

    const NAME: &CStr = c"deband-threshold";
}

impl GetProperty for DebandThreshold {}

impl SetProperty for DebandThreshold {}

pub struct DebandRange;

impl PlainProperty for DebandRange {
    type Value = f32;

    const NAME: &CStr = c"deband-range";
}

impl GetProperty for DebandRange {}

impl SetProperty for DebandRange {}

pub struct DebandGrain;

impl PlainProperty for DebandGrain {
    type Value = f32;

    const NAME: &CStr = c"deband-grain";
}

impl GetProperty for DebandGrain {}

impl SetProperty for DebandGrain {}

pub struct UseEmbeddedIccProfile;

impl PlainProperty for UseEmbeddedIccProfile {
    type Value = bool;

    const NAME: &CStr = c"use-embedded-icc-profile";
}

impl GetProperty for UseEmbeddedIccProfile {}

impl SetProperty for UseEmbeddedIccProfile {}

pub struct IccProfile;

impl PlainProperty for IccProfile {
    type Value = CString;

    const NAME: &CStr = c"icc-profile";
}

impl GetProperty for IccProfile {}

impl SetProperty for IccProfile {}

pub struct IccProfileAuto;

impl PlainProperty for IccProfileAuto {
    type Value = bool;

    const NAME: &CStr = c"icc-profile-auto";
}

impl GetProperty for IccProfileAuto {}

impl SetProperty for IccProfileAuto {}

pub struct IccCache;

impl PlainProperty for IccCache {
    type Value = bool;

    const NAME: &CStr = c"icc-cache";
}

impl GetProperty for IccCache {}

impl SetProperty for IccCache {}

pub struct IccCacheDir;

impl PlainProperty for IccCacheDir {
    type Value = CString;

    const NAME: &CStr = c"icc-cache-dir";
}

impl GetProperty for IccCacheDir {}

impl SetProperty for IccCacheDir {}

pub struct IccIntent;

impl PlainProperty for IccIntent {
    type Value = i64;

    const NAME: &CStr = c"icc-intent";
}

impl GetProperty for IccIntent {}

impl SetProperty for IccIntent {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IccForceContrast {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "inf")]
    Inf,
    #[serde(untagged)]
    Ratio(i64),
}

impl PlainProperty for IccForceContrast {
    type Value = Self;

    const NAME: &CStr = c"icc-force-contrast";
}

impl GetProperty for IccForceContrast {}

impl SetProperty for IccForceContrast {}

pub struct Icc3DlutSize;

impl PlainProperty for Icc3DlutSize {
    type Value = CString;

    const NAME: &CStr = c"icc-3dlut-size";
}

impl GetProperty for Icc3DlutSize {}

impl SetProperty for Icc3DlutSize {}

pub struct IccUseLuma;

impl PlainProperty for IccUseLuma {
    type Value = bool;

    const NAME: &CStr = c"icc-use-luma";
}

impl GetProperty for IccUseLuma {}

impl SetProperty for IccUseLuma {}

pub struct ToneMappingKneeAdaptation;

impl PlainProperty for ToneMappingKneeAdaptation {
    type Value = f32;

    const NAME: &CStr = c"tone-mapping-knee-adaptation";
}

impl GetProperty for ToneMappingKneeAdaptation {}

impl SetProperty for ToneMappingKneeAdaptation {}

pub struct ToneMappingKneeMinimum;

impl PlainProperty for ToneMappingKneeMinimum {
    type Value = f32;

    const NAME: &CStr = c"tone-mapping-knee-minimum";
}

impl GetProperty for ToneMappingKneeMinimum {}

impl SetProperty for ToneMappingKneeMinimum {}

pub struct ToneMappingKneeMaximum;

impl PlainProperty for ToneMappingKneeMaximum {
    type Value = f32;

    const NAME: &CStr = c"tone-mapping-knee-maximum";
}

impl GetProperty for ToneMappingKneeMaximum {}

impl SetProperty for ToneMappingKneeMaximum {}

pub struct ToneMappingKneeDefault;

impl PlainProperty for ToneMappingKneeDefault {
    type Value = f32;

    const NAME: &CStr = c"tone-mapping-knee-default";
}

impl GetProperty for ToneMappingKneeDefault {}

impl SetProperty for ToneMappingKneeDefault {}

pub struct ToneMappingKneeOffset;

impl PlainProperty for ToneMappingKneeOffset {
    type Value = f32;

    const NAME: &CStr = c"tone-mapping-knee-offset";
}

impl GetProperty for ToneMappingKneeOffset {}

impl SetProperty for ToneMappingKneeOffset {}

pub struct ToneMappingSlopeTuning;

impl PlainProperty for ToneMappingSlopeTuning {
    type Value = f32;

    const NAME: &CStr = c"tone-mapping-slope-tuning";
}

impl GetProperty for ToneMappingSlopeTuning {}

impl SetProperty for ToneMappingSlopeTuning {}

pub struct ToneMappingSlopeOffset;

impl PlainProperty for ToneMappingSlopeOffset {
    type Value = f32;

    const NAME: &CStr = c"tone-mapping-slope-offset";
}

impl GetProperty for ToneMappingSlopeOffset {}

impl SetProperty for ToneMappingSlopeOffset {}

pub struct ToneMappingSplineContrast;

impl PlainProperty for ToneMappingSplineContrast {
    type Value = f32;

    const NAME: &CStr = c"tone-mapping-spline-contrast";
}

impl GetProperty for ToneMappingSplineContrast {}

impl SetProperty for ToneMappingSplineContrast {}

pub struct ToneMappingReinhardContrast;

impl PlainProperty for ToneMappingReinhardContrast {
    type Value = f32;

    const NAME: &CStr = c"tone-mapping-reinhard-contrast";
}

impl GetProperty for ToneMappingReinhardContrast {}

impl SetProperty for ToneMappingReinhardContrast {}

pub struct ToneMappingLinearKnee;

impl PlainProperty for ToneMappingLinearKnee {
    type Value = f32;

    const NAME: &CStr = c"tone-mapping-linear-knee";
}

impl GetProperty for ToneMappingLinearKnee {}

impl SetProperty for ToneMappingLinearKnee {}

pub struct ToneMappingExposure;

impl PlainProperty for ToneMappingExposure {
    type Value = f32;

    const NAME: &CStr = c"tone-mapping-exposure";
}

impl GetProperty for ToneMappingExposure {}

impl SetProperty for ToneMappingExposure {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubHdrPeak {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "sdr")]
    Sdr,
    #[serde(untagged)]
    Nits(i64),
}

impl PlainProperty for SubHdrPeak {
    type Value = Self;

    const NAME: &CStr = c"sub-hdr-peak";
}

impl GetProperty for SubHdrPeak {}

impl SetProperty for SubHdrPeak {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImageSubsHdrPeak {
    #[serde(rename = "sdr")]
    Sdr,
    #[serde(rename = "video")]
    Video,
    #[serde(rename = "video-static")]
    VideoStatic,
    #[serde(rename = "video-dynamic")]
    VideoDynamic,
    #[serde(untagged)]
    Nits(i64),
}

impl PlainProperty for ImageSubsHdrPeak {
    type Value = Self;

    const NAME: &CStr = c"image-subs-hdr-peak";
}

impl GetProperty for ImageSubsHdrPeak {}

impl SetProperty for ImageSubsHdrPeak {}

pub struct AllowDelayedPeakDetect;

impl PlainProperty for AllowDelayedPeakDetect {
    type Value = bool;

    const NAME: &CStr = c"allow-delayed-peak-detect";
}

impl GetProperty for AllowDelayedPeakDetect {}

impl SetProperty for AllowDelayedPeakDetect {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BorderBackground {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "color")]
    Color,
    #[serde(rename = "tiles")]
    Tiles,
    #[serde(rename = "blur")]
    Blur,
}

impl PlainProperty for BorderBackground {
    type Value = Self;

    const NAME: &CStr = c"border-background";
}

impl GetProperty for BorderBackground {}

impl SetProperty for BorderBackground {}

pub struct BackgroundBlurRadius;

impl PlainProperty for BackgroundBlurRadius {
    type Value = f32;

    const NAME: &CStr = c"background-blur-radius";
}

impl GetProperty for BackgroundBlurRadius {}

impl SetProperty for BackgroundBlurRadius {}

pub struct CornerRounding;

impl PlainProperty for CornerRounding {
    type Value = f32;

    const NAME: &CStr = c"corner-rounding";
}

impl GetProperty for CornerRounding {}

impl SetProperty for CornerRounding {}

pub struct InterpolationPreserve;

impl PlainProperty for InterpolationPreserve {
    type Value = bool;

    const NAME: &CStr = c"interpolation-preserve";
}

impl GetProperty for InterpolationPreserve {}

impl SetProperty for InterpolationPreserve {}

pub struct Lut;

impl PlainProperty for Lut {
    type Value = CString;

    const NAME: &CStr = c"lut";
}

impl GetProperty for Lut {}

impl SetProperty for Lut {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LutType {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "native")]
    Native,
    #[serde(rename = "normalized")]
    Normalized,
    #[serde(rename = "conversion")]
    Conversion,
}

impl PlainProperty for LutType {
    type Value = Self;

    const NAME: &CStr = c"lut-type";
}

impl GetProperty for LutType {}

impl SetProperty for LutType {}

pub struct ImageLut;

impl PlainProperty for ImageLut {
    type Value = CString;

    const NAME: &CStr = c"image-lut";
}

impl GetProperty for ImageLut {}

impl SetProperty for ImageLut {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImageLutType {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "native")]
    Native,
    #[serde(rename = "normalized")]
    Normalized,
    #[serde(rename = "conversion")]
    Conversion,
}

impl PlainProperty for ImageLutType {
    type Value = Self;

    const NAME: &CStr = c"image-lut-type";
}

impl GetProperty for ImageLutType {}

impl SetProperty for ImageLutType {}

pub struct TargetLut;

impl PlainProperty for TargetLut {
    type Value = CString;

    const NAME: &CStr = c"target-lut";
}

impl GetProperty for TargetLut {}

impl SetProperty for TargetLut {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetColorspaceHint {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
}

impl PlainProperty for TargetColorspaceHint {
    type Value = Self;

    const NAME: &CStr = c"target-colorspace-hint";
}

impl GetProperty for TargetColorspaceHint {}

impl SetProperty for TargetColorspaceHint {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetColorspaceHintMode {
    #[serde(rename = "target")]
    Target,
    #[serde(rename = "source")]
    Source,
    #[serde(rename = "source-dynamic")]
    SourceDynamic,
}

impl PlainProperty for TargetColorspaceHintMode {
    type Value = Self;

    const NAME: &CStr = c"target-colorspace-hint-mode";
}

impl GetProperty for TargetColorspaceHintMode {}

impl SetProperty for TargetColorspaceHintMode {}

pub struct TargetColorspaceHintStrict;

impl PlainProperty for TargetColorspaceHintStrict {
    type Value = bool;

    const NAME: &CStr = c"target-colorspace-hint-strict";
}

impl GetProperty for TargetColorspaceHintStrict {}

impl SetProperty for TargetColorspaceHintStrict {}

pub struct LibplaceboOpts;

impl PlainProperty for LibplaceboOpts {
    // type: Key/value list
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"libplacebo-opts";
}

impl GetProperty for LibplaceboOpts {}

impl SetProperty for LibplaceboOpts {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpirvCompiler {
    #[serde(rename = "auto")]
    Auto,
}

impl PlainProperty for SpirvCompiler {
    type Value = Self;

    const NAME: &CStr = c"spirv-compiler";
}

impl GetProperty for SpirvCompiler {}

impl SetProperty for SpirvCompiler {}

pub struct OpenglGlfinish;

impl PlainProperty for OpenglGlfinish {
    type Value = bool;

    const NAME: &CStr = c"opengl-glfinish";
}

impl GetProperty for OpenglGlfinish {}

impl SetProperty for OpenglGlfinish {}

pub struct OpenglWaitvsync;

impl PlainProperty for OpenglWaitvsync {
    type Value = bool;

    const NAME: &CStr = c"opengl-waitvsync";
}

impl GetProperty for OpenglWaitvsync {}

impl SetProperty for OpenglWaitvsync {}

pub struct OpenglSwapinterval;

impl PlainProperty for OpenglSwapinterval {
    type Value = i64;

    const NAME: &CStr = c"opengl-swapinterval";
}

impl GetProperty for OpenglSwapinterval {}

impl SetProperty for OpenglSwapinterval {}

pub struct OpenglCheckPatternA;

impl PlainProperty for OpenglCheckPatternA {
    type Value = i64;

    const NAME: &CStr = c"opengl-check-pattern-a";
}

impl GetProperty for OpenglCheckPatternA {}

impl SetProperty for OpenglCheckPatternA {}

pub struct OpenglCheckPatternB;

impl PlainProperty for OpenglCheckPatternB {
    type Value = i64;

    const NAME: &CStr = c"opengl-check-pattern-b";
}

impl GetProperty for OpenglCheckPatternB {}

impl SetProperty for OpenglCheckPatternB {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OpenglEs {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "no")]
    No,
}

impl PlainProperty for OpenglEs {
    type Value = Self;

    const NAME: &CStr = c"opengl-es";
}

impl GetProperty for OpenglEs {}

impl SetProperty for OpenglEs {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OpenglEarlyFlush {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "auto")]
    Auto,
}

impl PlainProperty for OpenglEarlyFlush {
    type Value = Self;

    const NAME: &CStr = c"opengl-early-flush";
}

impl GetProperty for OpenglEarlyFlush {}

impl SetProperty for OpenglEarlyFlush {}

pub struct EglConfigId;

impl PlainProperty for EglConfigId {
    type Value = i64;

    const NAME: &CStr = c"egl-config-id";
}

impl GetProperty for EglConfigId {}

impl SetProperty for EglConfigId {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EglOutputFormat {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "rgb8")]
    Rgb8,
    #[serde(rename = "rgba8")]
    Rgba8,
    #[serde(rename = "rgb10")]
    Rgb10,
    #[serde(rename = "rgb10_a2")]
    Rgb10A2,
    #[serde(rename = "rgb16")]
    Rgb16,
    #[serde(rename = "rgba16")]
    Rgba16,
    #[serde(rename = "rgb16f")]
    Rgb16F,
    #[serde(rename = "rgba16f")]
    Rgba16F,
    #[serde(rename = "rgb32f")]
    Rgb32F,
    #[serde(rename = "rgba32f")]
    Rgba32F,
}

impl PlainProperty for EglOutputFormat {
    type Value = Self;

    const NAME: &CStr = c"egl-output-format";
}

impl GetProperty for EglOutputFormat {}

impl SetProperty for EglOutputFormat {}

pub struct VulkanDevice;

impl PlainProperty for VulkanDevice {
    type Value = CString;

    const NAME: &CStr = c"vulkan-device";
}

impl GetProperty for VulkanDevice {}

impl SetProperty for VulkanDevice {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VulkanSwapMode {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "fifo")]
    Fifo,
    #[serde(rename = "fifo-relaxed")]
    FifoRelaxed,
    #[serde(rename = "mailbox")]
    Mailbox,
    #[serde(rename = "immediate")]
    Immediate,
}

impl PlainProperty for VulkanSwapMode {
    type Value = Self;

    const NAME: &CStr = c"vulkan-swap-mode";
}

impl GetProperty for VulkanSwapMode {}

impl SetProperty for VulkanSwapMode {}

pub struct VulkanQueueCount;

impl PlainProperty for VulkanQueueCount {
    type Value = i64;

    const NAME: &CStr = c"vulkan-queue-count";
}

impl GetProperty for VulkanQueueCount {}

impl SetProperty for VulkanQueueCount {}

pub struct VulkanAsyncTransfer;

impl PlainProperty for VulkanAsyncTransfer {
    type Value = bool;

    const NAME: &CStr = c"vulkan-async-transfer";
}

impl GetProperty for VulkanAsyncTransfer {}

impl SetProperty for VulkanAsyncTransfer {}

pub struct VulkanAsyncCompute;

impl PlainProperty for VulkanAsyncCompute {
    type Value = bool;

    const NAME: &CStr = c"vulkan-async-compute";
}

impl GetProperty for VulkanAsyncCompute {}

impl SetProperty for VulkanAsyncCompute {}

pub struct VulkanDisplayDisplay;

impl PlainProperty for VulkanDisplayDisplay {
    type Value = i64;

    const NAME: &CStr = c"vulkan-display-display";
}

impl GetProperty for VulkanDisplayDisplay {}

impl SetProperty for VulkanDisplayDisplay {}

pub struct VulkanDisplayMode;

impl PlainProperty for VulkanDisplayMode {
    type Value = i64;

    const NAME: &CStr = c"vulkan-display-mode";
}

impl GetProperty for VulkanDisplayMode {}

impl SetProperty for VulkanDisplayMode {}

pub struct VulkanDisplayPlane;

impl PlainProperty for VulkanDisplayPlane {
    type Value = i64;

    const NAME: &CStr = c"vulkan-display-plane";
}

impl GetProperty for VulkanDisplayPlane {}

impl SetProperty for VulkanDisplayPlane {}

pub struct DrmDevice;

impl PlainProperty for DrmDevice {
    type Value = CString;

    const NAME: &CStr = c"drm-device";
}

impl GetProperty for DrmDevice {}

impl SetProperty for DrmDevice {}

pub struct DrmConnector;

impl PlainProperty for DrmConnector {
    type Value = CString;

    const NAME: &CStr = c"drm-connector";
}

impl GetProperty for DrmConnector {}

impl SetProperty for DrmConnector {}

pub struct DrmMode;

impl PlainProperty for DrmMode {
    type Value = CString;

    const NAME: &CStr = c"drm-mode";
}

impl GetProperty for DrmMode {}

impl SetProperty for DrmMode {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DrmDrawPlane {
    #[serde(rename = "primary")]
    Primary,
    #[serde(rename = "overlay")]
    Overlay,
    #[serde(untagged)]
    Index(i64),
}

impl PlainProperty for DrmDrawPlane {
    type Value = Self;

    const NAME: &CStr = c"drm-draw-plane";
}

impl GetProperty for DrmDrawPlane {}

impl SetProperty for DrmDrawPlane {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DrmDrmprimeVideoPlane {
    #[serde(rename = "primary")]
    Primary,
    #[serde(rename = "overlay")]
    Overlay,
    #[serde(untagged)]
    Index(i64),
}

impl PlainProperty for DrmDrmprimeVideoPlane {
    type Value = Self;

    const NAME: &CStr = c"drm-drmprime-video-plane";
}

impl GetProperty for DrmDrmprimeVideoPlane {}

impl SetProperty for DrmDrmprimeVideoPlane {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DrmFormat {
    #[serde(rename = "xrgb8888")]
    Xrgb8888,
    #[serde(rename = "xrgb2101010")]
    Xrgb2101010,
    #[serde(rename = "xbgr8888")]
    Xbgr8888,
    #[serde(rename = "xbgr2101010")]
    Xbgr2101010,
    #[serde(rename = "rgb565")]
    Rgb565,
    #[serde(rename = "yuyv")]
    Yuyv,
}

impl PlainProperty for DrmFormat {
    type Value = Self;

    const NAME: &CStr = c"drm-format";
}

impl GetProperty for DrmFormat {}

impl SetProperty for DrmFormat {}

pub struct DrmDrawSurfaceSize;

impl PlainProperty for DrmDrawSurfaceSize {
    // type: Window size
    // default_value: Some(String(""))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"drm-draw-surface-size";
}

impl GetProperty for DrmDrawSurfaceSize {}

impl SetProperty for DrmDrawSurfaceSize {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DrmVrrEnabled {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "auto")]
    Auto,
}

impl PlainProperty for DrmVrrEnabled {
    type Value = Self;

    const NAME: &CStr = c"drm-vrr-enabled";
}

impl GetProperty for DrmVrrEnabled {}

impl SetProperty for DrmVrrEnabled {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CudaDecodeDevice {
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Device(i64),
}

impl PlainProperty for CudaDecodeDevice {
    type Value = Self;

    const NAME: &CStr = c"cuda-decode-device";
}

impl GetProperty for CudaDecodeDevice {}

impl SetProperty for CudaDecodeDevice {}

pub struct VaapiDevice;

impl PlainProperty for VaapiDevice {
    type Value = CString;

    const NAME: &CStr = c"vaapi-device";
}

impl GetProperty for VaapiDevice {}

impl SetProperty for VaapiDevice {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SwsScaler {
    #[serde(rename = "fast-bilinear")]
    FastBilinear,
    #[serde(rename = "bilinear")]
    Bilinear,
    #[serde(rename = "bicubic")]
    Bicubic,
    #[serde(rename = "x")]
    X,
    #[serde(rename = "point")]
    Point,
    #[serde(rename = "area")]
    Area,
    #[serde(rename = "bicublin")]
    Bicublin,
    #[serde(rename = "gauss")]
    Gauss,
    #[serde(rename = "sinc")]
    Sinc,
    #[serde(rename = "lanczos")]
    Lanczos,
    #[serde(rename = "spline")]
    Spline,
}

impl PlainProperty for SwsScaler {
    type Value = Self;

    const NAME: &CStr = c"sws-scaler";
}

impl GetProperty for SwsScaler {}

impl SetProperty for SwsScaler {}

pub struct SwsLgb;

impl PlainProperty for SwsLgb {
    type Value = f32;

    const NAME: &CStr = c"sws-lgb";
}

impl GetProperty for SwsLgb {}

impl SetProperty for SwsLgb {}

pub struct SwsCgb;

impl PlainProperty for SwsCgb {
    type Value = f32;

    const NAME: &CStr = c"sws-cgb";
}

impl GetProperty for SwsCgb {}

impl SetProperty for SwsCgb {}

pub struct SwsCvs;

impl PlainProperty for SwsCvs {
    type Value = i64;

    const NAME: &CStr = c"sws-cvs";
}

impl GetProperty for SwsCvs {}

impl SetProperty for SwsCvs {}

pub struct SwsChs;

impl PlainProperty for SwsChs {
    type Value = i64;

    const NAME: &CStr = c"sws-chs";
}

impl GetProperty for SwsChs {}

impl SetProperty for SwsChs {}

pub struct SwsLs;

impl PlainProperty for SwsLs {
    type Value = f32;

    const NAME: &CStr = c"sws-ls";
}

impl GetProperty for SwsLs {}

impl SetProperty for SwsLs {}

pub struct SwsCs;

impl PlainProperty for SwsCs {
    type Value = f32;

    const NAME: &CStr = c"sws-cs";
}

impl GetProperty for SwsCs {}

impl SetProperty for SwsCs {}

pub struct SwsFast;

impl PlainProperty for SwsFast {
    type Value = bool;

    const NAME: &CStr = c"sws-fast";
}

impl GetProperty for SwsFast {}

impl SetProperty for SwsFast {}

pub struct SwsBitexact;

impl PlainProperty for SwsBitexact {
    type Value = bool;

    const NAME: &CStr = c"sws-bitexact";
}

impl GetProperty for SwsBitexact {}

impl SetProperty for SwsBitexact {}

pub struct SwsAllowZimg;

impl PlainProperty for SwsAllowZimg {
    type Value = bool;

    const NAME: &CStr = c"sws-allow-zimg";
}

impl GetProperty for SwsAllowZimg {}

impl SetProperty for SwsAllowZimg {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ZimgScaler {
    #[serde(rename = "point")]
    Point,
    #[serde(rename = "bilinear")]
    Bilinear,
    #[serde(rename = "bicubic")]
    Bicubic,
    #[serde(rename = "spline16")]
    Spline16,
    #[serde(rename = "spline36")]
    Spline36,
    #[serde(rename = "lanczos")]
    Lanczos,
}

impl PlainProperty for ZimgScaler {
    type Value = Self;

    const NAME: &CStr = c"zimg-scaler";
}

impl GetProperty for ZimgScaler {}

impl SetProperty for ZimgScaler {}

pub struct ZimgScalerParamA;

impl PlainProperty for ZimgScalerParamA {
    type Value = DefaultOr<f64>;

    const NAME: &CStr = c"zimg-scaler-param-a";
}

impl GetProperty for ZimgScalerParamA {}

impl SetProperty for ZimgScalerParamA {}

pub struct ZimgScalerParamB;

impl PlainProperty for ZimgScalerParamB {
    type Value = DefaultOr<f64>;

    const NAME: &CStr = c"zimg-scaler-param-b";
}

impl GetProperty for ZimgScalerParamB {}

impl SetProperty for ZimgScalerParamB {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ZimgScalerChroma {
    #[serde(rename = "point")]
    Point,
    #[serde(rename = "bilinear")]
    Bilinear,
    #[serde(rename = "bicubic")]
    Bicubic,
    #[serde(rename = "spline16")]
    Spline16,
    #[serde(rename = "spline36")]
    Spline36,
    #[serde(rename = "lanczos")]
    Lanczos,
}

impl PlainProperty for ZimgScalerChroma {
    type Value = Self;

    const NAME: &CStr = c"zimg-scaler-chroma";
}

impl GetProperty for ZimgScalerChroma {}

impl SetProperty for ZimgScalerChroma {}

pub struct ZimgScalerChromaParamA;

impl PlainProperty for ZimgScalerChromaParamA {
    type Value = DefaultOr<f64>;

    const NAME: &CStr = c"zimg-scaler-chroma-param-a";
}

impl GetProperty for ZimgScalerChromaParamA {}

impl SetProperty for ZimgScalerChromaParamA {}

pub struct ZimgScalerChromaParamB;

impl PlainProperty for ZimgScalerChromaParamB {
    type Value = DefaultOr<f64>;

    const NAME: &CStr = c"zimg-scaler-chroma-param-b";
}

impl GetProperty for ZimgScalerChromaParamB {}

impl SetProperty for ZimgScalerChromaParamB {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ZimgDither {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "ordered")]
    Ordered,
    #[serde(rename = "random")]
    Random,
    #[serde(rename = "error-diffusion")]
    ErrorDiffusion,
}

impl PlainProperty for ZimgDither {
    type Value = Self;

    const NAME: &CStr = c"zimg-dither";
}

impl GetProperty for ZimgDither {}

impl SetProperty for ZimgDither {}

pub struct ZimgFast;

impl PlainProperty for ZimgFast {
    type Value = bool;

    const NAME: &CStr = c"zimg-fast";
}

impl GetProperty for ZimgFast {}

impl SetProperty for ZimgFast {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ZimgThreads {
    #[serde(rename = "auto")]
    Auto,
    #[serde(untagged)]
    Threads(i64),
}

impl PlainProperty for ZimgThreads {
    type Value = Self;

    const NAME: &CStr = c"zimg-threads";
}

impl GetProperty for ZimgThreads {}

impl SetProperty for ZimgThreads {}

pub struct O;

impl PlainProperty for O {
    type Value = CString;

    const NAME: &CStr = c"o";
}

impl GetProperty for O {}

impl SetProperty for O {}

pub struct Of;

impl PlainProperty for Of {
    type Value = CString;

    const NAME: &CStr = c"of";
}

impl GetProperty for Of {}

impl SetProperty for Of {}

pub struct Ofopts;

impl PlainProperty for Ofopts {
    // type: Key/value list
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"ofopts";
}

impl GetProperty for Ofopts {}

impl SetProperty for Ofopts {}

pub struct Ovc;

impl PlainProperty for Ovc {
    type Value = CString;

    const NAME: &CStr = c"ovc";
}

impl GetProperty for Ovc {}

impl SetProperty for Ovc {}

pub struct Ovcopts;

impl PlainProperty for Ovcopts {
    // type: Key/value list
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"ovcopts";
}

impl GetProperty for Ovcopts {}

impl SetProperty for Ovcopts {}

pub struct Oac;

impl PlainProperty for Oac {
    type Value = CString;

    const NAME: &CStr = c"oac";
}

impl GetProperty for Oac {}

impl SetProperty for Oac {}

pub struct Oacopts;

impl PlainProperty for Oacopts {
    // type: Key/value list
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"oacopts";
}

impl GetProperty for Oacopts {}

impl SetProperty for Oacopts {}

pub struct Orawts;

impl PlainProperty for Orawts {
    type Value = bool;

    const NAME: &CStr = c"orawts";
}

impl GetProperty for Orawts {}

impl SetProperty for Orawts {}

pub struct OcopyMetadata;

impl PlainProperty for OcopyMetadata {
    type Value = bool;

    const NAME: &CStr = c"ocopy-metadata";
}

impl GetProperty for OcopyMetadata {}

impl SetProperty for OcopyMetadata {}

pub struct OsetMetadata;

impl PlainProperty for OsetMetadata {
    // type: Key/value list
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"oset-metadata";
}

impl GetProperty for OsetMetadata {}

impl SetProperty for OsetMetadata {}

pub struct OremoveMetadata;

impl PlainProperty for OremoveMetadata {
    type Value = Vec<CString>;

    const NAME: &CStr = c"oremove-metadata";
}

impl GetProperty for OremoveMetadata {}

impl SetProperty for OremoveMetadata {}

