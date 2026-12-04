use std::ffi::{CStr, CString};

use crate::property::{Color, GetProperty, Property, SetProperty};

pub struct Playlist;

impl Property for Playlist {
    type Value = CString;

    const NAME: &CStr = c"playlist";
}

pub struct Include;

impl Property for Include {
    type Value = CString;

    const NAME: &CStr = c"include";
}

pub struct Profile;

impl Property for Profile {
    // type: String list
    // default_value: None
    // choices: None
    type Value = ();

    const NAME: &CStr = c"profile";
}

pub enum PlayerOperationMode {
  // cplayer
  Cplayer,
  // pseudo-gui
  PseudoGui,
}

impl Property for PlayerOperationMode {
  type Value = Self;

    const NAME: &CStr = c"player-operation-mode";
}

impl GetProperty for PlayerOperationMode {}

pub struct Shuffle;

impl Property for Shuffle {
    type Value = bool;

    const NAME: &CStr = c"shuffle";
}

impl GetProperty for Shuffle {}

pub struct Quiet;

impl Property for Quiet {
    type Value = bool;

    const NAME: &CStr = c"quiet";
}

impl GetProperty for Quiet {}

pub struct ReallyQuiet;

impl Property for ReallyQuiet {
    type Value = bool;

    const NAME: &CStr = c"really-quiet";
}

impl GetProperty for ReallyQuiet {}

pub struct Terminal;

impl Property for Terminal {
    type Value = bool;

    const NAME: &CStr = c"terminal";
}

impl GetProperty for Terminal {}

pub struct MsgLevel;

impl Property for MsgLevel {
    // type: Output verbosity levels
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"msg-level";
}

impl GetProperty for MsgLevel {}

pub struct DumpStats;

impl Property for DumpStats {
    type Value = CString;

    const NAME: &CStr = c"dump-stats";
}

impl GetProperty for DumpStats {}

pub struct MsgColor;

impl Property for MsgColor {
    type Value = bool;

    const NAME: &CStr = c"msg-color";
}

impl GetProperty for MsgColor {}

pub struct LogFile;

impl Property for LogFile {
    type Value = CString;

    const NAME: &CStr = c"log-file";
}

impl GetProperty for LogFile {}

pub struct MsgModule;

impl Property for MsgModule {
    type Value = bool;

    const NAME: &CStr = c"msg-module";
}

impl GetProperty for MsgModule {}

pub struct MsgTime;

impl Property for MsgTime {
    type Value = bool;

    const NAME: &CStr = c"msg-time";
}

impl GetProperty for MsgTime {}

pub struct MediaControls;

impl Property for MediaControls {
    type Value = bool;

    const NAME: &CStr = c"media-controls";
}

impl GetProperty for MediaControls {}

pub struct Config;

impl Property for Config {
    type Value = bool;

    const NAME: &CStr = c"config";
}

impl GetProperty for Config {}

pub struct ConfigDir;

impl Property for ConfigDir {
    type Value = CString;

    const NAME: &CStr = c"config-dir";
}

impl GetProperty for ConfigDir {}

pub struct ResetOnNextFile;

impl Property for ResetOnNextFile {
    // type: String list
    // default_value: Some(Array([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"reset-on-next-file";
}

impl GetProperty for ResetOnNextFile {}

pub struct Scripts;

impl Property for Scripts {
    // type: String list
    // default_value: Some(Array([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"scripts";
}

impl GetProperty for Scripts {}

pub struct ScriptOpts;

impl Property for ScriptOpts {
    // type: Key/value list
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"script-opts";
}

impl GetProperty for ScriptOpts {}

pub struct LoadScripts;

impl Property for LoadScripts {
    type Value = bool;

    const NAME: &CStr = c"load-scripts";
}

impl GetProperty for LoadScripts {}

pub struct JsMemoryReport;

impl Property for JsMemoryReport {
    type Value = bool;

    const NAME: &CStr = c"js-memory-report";
}

impl GetProperty for JsMemoryReport {}

pub struct Osc;

impl Property for Osc {
    type Value = bool;

    const NAME: &CStr = c"osc";
}

impl GetProperty for Osc {}

pub struct Ytdl;

impl Property for Ytdl {
    type Value = bool;

    const NAME: &CStr = c"ytdl";
}

impl GetProperty for Ytdl {}

pub struct YtdlFormat;

impl Property for YtdlFormat {
    type Value = CString;

    const NAME: &CStr = c"ytdl-format";
}

impl GetProperty for YtdlFormat {}

pub struct YtdlRawOptions;

impl Property for YtdlRawOptions {
    // type: Key/value list
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"ytdl-raw-options";
}

impl GetProperty for YtdlRawOptions {}

pub struct LoadStatsOverlay;

impl Property for LoadStatsOverlay {
    type Value = bool;

    const NAME: &CStr = c"load-stats-overlay";
}

impl GetProperty for LoadStatsOverlay {}

pub struct LoadConsole;

impl Property for LoadConsole {
    type Value = bool;

    const NAME: &CStr = c"load-console";
}

impl GetProperty for LoadConsole {}

pub enum LoadAutoProfiles {
  // no
  No,
  // yes
  Yes,
  // auto
  Auto,
}

impl Property for LoadAutoProfiles {
  type Value = Self;

    const NAME: &CStr = c"load-auto-profiles";
}

impl GetProperty for LoadAutoProfiles {}

pub struct LoadSelect;

impl Property for LoadSelect {
    type Value = bool;

    const NAME: &CStr = c"load-select";
}

impl GetProperty for LoadSelect {}

pub struct LoadPositioning;

impl Property for LoadPositioning {
    type Value = bool;

    const NAME: &CStr = c"load-positioning";
}

impl GetProperty for LoadPositioning {}

pub struct LoadCommands;

impl Property for LoadCommands {
    type Value = bool;

    const NAME: &CStr = c"load-commands";
}

impl GetProperty for LoadCommands {}

pub struct LoadContextMenu;

impl Property for LoadContextMenu {
    type Value = bool;

    const NAME: &CStr = c"load-context-menu";
}

impl GetProperty for LoadContextMenu {}

pub enum Edition {
  // auto
  Auto,
}

impl Property for Edition {
  type Value = Self;

    const NAME: &CStr = c"edition";
}

impl GetProperty for Edition {}

pub struct FlattenEditions;

impl Property for FlattenEditions {
    type Value = bool;

    const NAME: &CStr = c"flatten-editions";
}

impl GetProperty for FlattenEditions {}

pub struct DiscMenu;

impl Property for DiscMenu {
    type Value = bool;

    const NAME: &CStr = c"disc-menu";
}

impl GetProperty for DiscMenu {}

pub struct ShowDependentTracks;

impl Property for ShowDependentTracks {
    type Value = bool;

    const NAME: &CStr = c"show-dependent-tracks";
}

impl GetProperty for ShowDependentTracks {}

pub enum Frames {
  // all
  All,
}

impl Property for Frames {
  type Value = Self;

    const NAME: &CStr = c"frames";
}

impl GetProperty for Frames {}

pub struct Start;

impl Property for Start {
    // type: Relative time or percent position
    // default_value: Some(String("none"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"start";
}

impl GetProperty for Start {}

pub struct End;

impl Property for End {
    // type: Relative time or percent position
    // default_value: Some(String("none"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"end";
}

impl GetProperty for End {}

pub struct Length;

impl Property for Length {
    // type: Relative time or percent position
    // default_value: Some(String("none"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"length";
}

impl GetProperty for Length {}

pub enum PlayDirection {
  // forward
  Forward,
  // backward
  Backward,
}

impl Property for PlayDirection {
  type Value = Self;

    const NAME: &CStr = c"play-direction";
}

impl GetProperty for PlayDirection {}

pub struct RebaseStartTime;

impl Property for RebaseStartTime {
    type Value = bool;

    const NAME: &CStr = c"rebase-start-time";
}

impl GetProperty for RebaseStartTime {}

pub struct AbLoopA;

impl Property for AbLoopA {
    // type: Time
    // default_value: Some(String("no"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"ab-loop-a";
}

impl GetProperty for AbLoopA {}

pub struct AbLoopB;

impl Property for AbLoopB {
    // type: Time
    // default_value: Some(String("no"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"ab-loop-b";
}

impl GetProperty for AbLoopB {}

pub enum AbLoopCount {
  // inf
  Inf,
}

impl Property for AbLoopCount {
  type Value = Self;

    const NAME: &CStr = c"ab-loop-count";
}

impl GetProperty for AbLoopCount {}

pub enum PlaylistStart {
  // auto
  Auto,
}

impl Property for PlaylistStart {
  type Value = Self;

    const NAME: &CStr = c"playlist-start";
}

impl GetProperty for PlaylistStart {}

pub enum PlaylistInheritOptions {
  // no
  No,
  // yes
  Yes,
  // current
  Current,
}

impl Property for PlaylistInheritOptions {
  type Value = Self;

    const NAME: &CStr = c"playlist-inherit-options";
}

impl GetProperty for PlaylistInheritOptions {}

pub struct Pause;

impl Property for Pause {
    type Value = bool;

    const NAME: &CStr = c"pause";
}

impl GetProperty for Pause {}

pub enum KeepOpen {
  // no
  No,
  // yes
  Yes,
  // always
  Always,
}

impl Property for KeepOpen {
  type Value = Self;

    const NAME: &CStr = c"keep-open";
}

impl GetProperty for KeepOpen {}

pub struct KeepOpenPause;

impl Property for KeepOpenPause {
    type Value = bool;

    const NAME: &CStr = c"keep-open-pause";
}

impl GetProperty for KeepOpenPause {}

pub struct ImageDisplayDuration;

impl Property for ImageDisplayDuration {
    type Value = f64;

    const NAME: &CStr = c"image-display-duration";
}

impl GetProperty for ImageDisplayDuration {}

pub enum Aid {
  // no
  No,
  // auto
  Auto,
}

impl Property for Aid {
  type Value = Self;

    const NAME: &CStr = c"aid";
}

impl GetProperty for Aid {}

pub enum Vid {
  // no
  No,
  // auto
  Auto,
}

impl Property for Vid {
  type Value = Self;

    const NAME: &CStr = c"vid";
}

impl GetProperty for Vid {}

pub enum Sid {
  // no
  No,
  // auto
  Auto,
}

impl Property for Sid {
  type Value = Self;

    const NAME: &CStr = c"sid";
}

impl GetProperty for Sid {}

pub enum SecondarySid {
  // no
  No,
  // auto
  Auto,
}

impl Property for SecondarySid {
  type Value = Self;

    const NAME: &CStr = c"secondary-sid";
}

impl GetProperty for SecondarySid {}

pub struct Alang;

impl Property for Alang {
    // type: String list
    // default_value: Some(Array([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"alang";
}

impl GetProperty for Alang {}

pub struct Slang;

impl Property for Slang {
    // type: String list
    // default_value: Some(Array([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"slang";
}

impl GetProperty for Slang {}

pub struct Vlang;

impl Property for Vlang {
    // type: String list
    // default_value: Some(Array([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"vlang";
}

impl GetProperty for Vlang {}

pub struct TrackAutoSelection;

impl Property for TrackAutoSelection {
    type Value = bool;

    const NAME: &CStr = c"track-auto-selection";
}

impl GetProperty for TrackAutoSelection {}

pub enum SubsWithMatchingAudio {
  // no
  No,
  // forced
  Forced,
  // yes
  Yes,
}

impl Property for SubsWithMatchingAudio {
  type Value = Self;

    const NAME: &CStr = c"subs-with-matching-audio";
}

impl GetProperty for SubsWithMatchingAudio {}

pub struct SubsMatchOsLanguage;

impl Property for SubsMatchOsLanguage {
    type Value = bool;

    const NAME: &CStr = c"subs-match-os-language";
}

impl GetProperty for SubsMatchOsLanguage {}

pub enum SubsFallback {
  // no
  No,
  // default
  Default,
  // yes
  Yes,
}

impl Property for SubsFallback {
  type Value = Self;

    const NAME: &CStr = c"subs-fallback";
}

impl GetProperty for SubsFallback {}

pub enum SubsFallbackForced {
  // no
  No,
  // yes
  Yes,
  // always
  Always,
}

impl Property for SubsFallbackForced {
  type Value = Self;

    const NAME: &CStr = c"subs-fallback-forced";
}

impl GetProperty for SubsFallbackForced {}

pub struct LavfiComplex;

impl Property for LavfiComplex {
    type Value = CString;

    const NAME: &CStr = c"lavfi-complex";
}

impl GetProperty for LavfiComplex {}

pub enum AudioDisplay {
  // no
  No,
  // embedded-first
  EmbeddedFirst,
  // external-first
  ExternalFirst,
}

impl Property for AudioDisplay {
  type Value = Self;

    const NAME: &CStr = c"audio-display";
}

impl GetProperty for AudioDisplay {}

pub enum HlsBitrate {
  // no
  No,
  // min
  Min,
  // max
  Max,
}

impl Property for HlsBitrate {
  type Value = Self;

    const NAME: &CStr = c"hls-bitrate";
}

impl GetProperty for HlsBitrate {}

pub struct DisplayTags;

impl Property for DisplayTags {
    // type: String list
    // default_value: Some(Array([String("Artist"), String("Album"), String("Album_Artist"), String("Comment"), String("Composer"), String("Date"), String("Description"), String("Genre"), String("Performer"), String("Rating"), String("Series"), String("Title"), String("Track"), String("icy-title"), String("service_name"), String("Uploader"), String("Channel_URL")]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"display-tags";
}

impl GetProperty for DisplayTags {}

pub struct Demuxer;

impl Property for Demuxer {
    type Value = CString;

    const NAME: &CStr = c"demuxer";
}

impl GetProperty for Demuxer {}

pub struct AudioDemuxer;

impl Property for AudioDemuxer {
    type Value = CString;

    const NAME: &CStr = c"audio-demuxer";
}

impl GetProperty for AudioDemuxer {}

pub struct SubDemuxer;

impl Property for SubDemuxer {
    type Value = CString;

    const NAME: &CStr = c"sub-demuxer";
}

impl GetProperty for SubDemuxer {}

pub struct DemuxerThread;

impl Property for DemuxerThread {
    type Value = bool;

    const NAME: &CStr = c"demuxer-thread";
}

impl GetProperty for DemuxerThread {}

pub struct DemuxerTerminationTimeout;

impl Property for DemuxerTerminationTimeout {
    type Value = f64;

    const NAME: &CStr = c"demuxer-termination-timeout";
}

impl GetProperty for DemuxerTerminationTimeout {}

pub struct DemuxerCacheWait;

impl Property for DemuxerCacheWait {
    type Value = bool;

    const NAME: &CStr = c"demuxer-cache-wait";
}

impl GetProperty for DemuxerCacheWait {}

pub struct PrefetchPlaylist;

impl Property for PrefetchPlaylist {
    type Value = bool;

    const NAME: &CStr = c"prefetch-playlist";
}

impl GetProperty for PrefetchPlaylist {}

pub struct CachePause;

impl Property for CachePause {
    type Value = bool;

    const NAME: &CStr = c"cache-pause";
}

impl GetProperty for CachePause {}

pub struct CachePauseInitial;

impl Property for CachePauseInitial {
    type Value = bool;

    const NAME: &CStr = c"cache-pause-initial";
}

impl GetProperty for CachePauseInitial {}

pub struct CachePauseWait;

impl Property for CachePauseWait {
    type Value = f32;

    const NAME: &CStr = c"cache-pause-wait";
}

impl GetProperty for CachePauseWait {}

pub struct Mc;

impl Property for Mc {
    type Value = f32;

    const NAME: &CStr = c"mc";
}

impl GetProperty for Mc {}

pub struct AudioSamplerate;

impl Property for AudioSamplerate {
    type Value = i64;

    const NAME: &CStr = c"audio-samplerate";
}

impl GetProperty for AudioSamplerate {}

pub struct AudioChannels;

impl Property for AudioChannels {
    // type: Audio channels or channel map
    // default_value: Some(String("auto-safe"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"audio-channels";
}

impl GetProperty for AudioChannels {}

pub struct AudioFormat;

impl Property for AudioFormat {
    // type: Audio format
    // default_value: Some(String("no"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"audio-format";
}

impl GetProperty for AudioFormat {}

pub struct Speed;

impl Property for Speed {
    type Value = f64;

    const NAME: &CStr = c"speed";
}

impl GetProperty for Speed {}

pub struct Pitch;

impl Property for Pitch {
    type Value = f64;

    const NAME: &CStr = c"pitch";
}

impl GetProperty for Pitch {}

pub struct AudioPitchCorrection;

impl Property for AudioPitchCorrection {
    type Value = bool;

    const NAME: &CStr = c"audio-pitch-correction";
}

impl GetProperty for AudioPitchCorrection {}

pub struct AudioDelay;

impl Property for AudioDelay {
    type Value = f64;

    const NAME: &CStr = c"audio-delay";
}

impl GetProperty for AudioDelay {}

pub struct Af;

impl Property for Af {
    // type: Object settings list
    // default_value: Some(Array([]))
    // choices: Some(["lavfi", "lavfi-bridge", "scaletempo", "scaletempo2", "lavfi-tempo", "format", "rubberband", "lavcac3enc", "drop", "abench", "acompressor", "acontrast", "acopy", "acue", "acrossfade", "acrossover", "acrusher", "adeclick", "adeclip", "adecorrelate", "adelay", "adenorm", "aderivative", "adrc", "adynamicequalizer", "adynamicsmooth", "aecho", "aemphasis", "aeval", "aexciter", "afade", "afftdn", "afftfilt", "afir", "aformat", "afreqshift", "afwtdn", "agate", "aiir", "aintegral", "ainterleave", "alatency", "alimiter", "allpass", "aloop", "amerge", "ametadata", "amix", "anequalizer", "anlmdn", "anull", "apad", "aperms", "aphaser", "aphaseshift", "apsyclip", "apulsator", "arealtime", "aresample", "areverse", "arnndn", "asegment", "aselect", "asendcmd", "asetnsamples", "asetpts", "asetrate", "asettb", "ashowinfo", "asidedata", "asoftclip", "aspectralstats", "asplit", "astats", "astreamselect", "asubboost", "asubcut", "asupercut", "asuperpass", "asuperstop", "atempo", "atilt", "atrim", "bandpass", "bandreject", "bass", "biquad", "channelmap", "channelsplit", "chorus", "compand", "compensationdelay", "crossfeed", "crystalizer", "dcshift", "deesser", "dialoguenhance", "drmeter", "dynaudnorm", "earwax", "ebur128", "equalizer", "extrastereo", "firequalizer", "flanger", "haas", "hdcd", "headphone", "highpass", "highshelf", "join", "loudnorm", "lowpass", "lowshelf", "mcompand", "pan", "replaygain", "rubberband", "silencedetect", "silenceremove", "speechnorm", "stereotools", "stereowiden", "superequalizer", "surround", "tiltshelf", "treble", "tremolo", "vibrato", "virtualbass", "volume", "volumedetect", "streamselect", "aphasemeter", "concat"])
    type Value = ();

    const NAME: &CStr = c"af";
}

impl GetProperty for Af {}

pub struct Vf;

impl Property for Vf {
    // type: Object settings list
    // default_value: Some(Array([]))
    // choices: Some(["format", "lavfi", "lavfi-bridge", "sub", "fingerprint", "vdpaupp", "vavpp", "gpu", "astreamselect", "addroi", "alphaextract", "amplify", "ass", "atadenoise", "avgblur", "avgblur_opencl", "backgroundkey", "bbox", "bench", "bilateral", "bilateral_cuda", "bitplanenoise", "blackdetect", "blackframe", "blockdetect", "blurdetect", "bm3d", "boxblur", "boxblur_opencl", "bwdif", "bwdif_cuda", "cas", "ccrepack", "chromahold", "chromakey", "chromakey_cuda", "chromanr", "chromashift", "ciescope", "codecview", "colorbalance", "colorchannelmixer", "colorcontrast", "colorcorrect", "colordetect", "colorize", "colorkey", "colorkey_opencl", "colorhold", "colorlevels", "colormatrix", "colorspace", "colorspace_cuda", "colortemperature", "convolution", "convolution_opencl", "copy", "cover_rect", "crop", "cropdetect", "cue", "curves", "datascope", "dblur", "dctdnoiz", "deband", "deblock", "decimate", "dedot", "deflate", "deflicker", "deinterlace_vaapi", "dejudder", "delogo", "denoise_vaapi", "deshake", "deshake_opencl", "despill", "detelecine", "dilation", "dilation_opencl", "doubleweave", "drawbox", "drawgraph", "drawgrid", "drawtext", "edgedetect", "elbg", "entropy", "epx", "eq", "erosion", "erosion_opencl", "estdif", "exposure", "extractplanes", "fade", "fftdnoiz", "fftfilt", "field", "fieldhint", "fieldmatch", "fieldorder", "fillborders", "find_rect", "floodfill", "format", "fps", "framerate", "framestep", "freezedetect", "fspp", "fsync", "gblur", "geq", "gradfun", "graphmonitor", "grayworld", "greyedge", "guided", "hflip", "histeq", "histogram", "hqdn3d", "hqx", "hstack", "hsvhold", "hsvkey", "hue", "huesaturation", "hwdownload", "hwmap", "hwupload", "hwupload_cuda", "idet", "il", "inflate", "interlace", "interleave", "kerndeint", "kirsch", "lagfun", "latency", "lenscorrection", "limitdiff", "limiter", "loop", "lumakey", "lut", "lut1d", "lut3d", "lutrgb", "lutyuv", "maskfun", "mcdeint", "median", "mergeplanes", "mestimate", "metadata", "minterpolate", "mix", "monochrome", "mpdecimate", "negate", "nlmeans", "nlmeans_opencl", "nnedi", "noformat", "noise", "normalize", "null", "oscilloscope", "owdenoise", "pad", "pad_cuda", "pad_opencl", "palettegen", "perms", "perspective", "phase", "photosensitivity", "pixdesctest", "pixelize", "pixscope", "pp7", "premultiply", "premultiply_dynamic", "prewitt", "prewitt_opencl", "procamp_vaapi", "program_opencl", "pseudocolor", "pullup", "qp", "random", "readeia608", "readvitc", "realtime", "removegrain", "removelogo", "repeatfields", "reverse", "rgbashift", "roberts", "roberts_opencl", "rotate", "sab", "scale", "vpp_amf", "sr_amf", "scale_cuda", "scale_vaapi", "scdet", "scharr", "scroll", "segment", "select", "selectivecolor", "sendcmd", "separatefields", "setdar", "setfield", "setparams", "setpts", "setrange", "setsar", "settb", "sharpness_vaapi", "shear", "showinfo", "showpalette", "shuffleframes", "shufflepixels", "shuffleplanes", "sidedata", "signalstats", "signature", "siti", "smartblur", "sobel", "sobel_opencl", "split", "spp", "stereo3d", "streamselect", "subtitles", "super2xsai", "swaprect", "swapuv", "tblend", "telecine", "thistogram", "thumbnail", "thumbnail_cuda", "tile", "tiltandshift", "tinterlace", "tlut2", "tmedian", "tmidequalizer", "tmix", "tonemap", "tonemap_opencl", "tonemap_vaapi", "tpad", "transpose", "transpose_cuda", "transpose_opencl", "transpose_vaapi", "trim", "unpremultiply", "unsharp", "unsharp_opencl", "untile", "uspp", "v360", "vaguedenoiser", "vectorscope", "vflip", "vfrdet", "vibrance", "vidstabdetect", "vidstabtransform", "vignette", "vmafmotion", "vstack", "w3fdif", "waveform", "weave", "xbr", "xmedian", "xstack", "yadif", "yadif_cuda", "yaepblur", "zoompan", "zscale", "hstack_vaapi", "vstack_vaapi", "xstack_vaapi", "pad_vaapi", "drawbox_vaapi", "concat"])
    type Value = ();

    const NAME: &CStr = c"vf";
}

impl GetProperty for Vf {}

pub struct SubFiles;

impl Property for SubFiles {
    // type: String list
    // default_value: Some(Array([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"sub-files";
}

impl GetProperty for SubFiles {}

pub struct AudioFiles;

impl Property for AudioFiles {
    // type: String list
    // default_value: Some(Array([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"audio-files";
}

impl GetProperty for AudioFiles {}

pub struct CoverArtFiles;

impl Property for CoverArtFiles {
    // type: String list
    // default_value: Some(Array([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"cover-art-files";
}

impl GetProperty for CoverArtFiles {}

pub struct SubFilePaths;

impl Property for SubFilePaths {
    // type: String list
    // default_value: Some(Array([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"sub-file-paths";
}

impl GetProperty for SubFilePaths {}

pub struct AudioFilePaths;

impl Property for AudioFilePaths {
    // type: String list
    // default_value: Some(Array([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"audio-file-paths";
}

impl GetProperty for AudioFilePaths {}

pub struct ExternalFiles;

impl Property for ExternalFiles {
    // type: String list
    // default_value: Some(Array([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"external-files";
}

impl GetProperty for ExternalFiles {}

pub struct AutoloadFiles;

impl Property for AutoloadFiles {
    type Value = bool;

    const NAME: &CStr = c"autoload-files";
}

impl GetProperty for AutoloadFiles {}

pub enum SubAuto {
  // no
  No,
  // exact
  Exact,
  // fuzzy
  Fuzzy,
  // all
  All,
}

impl Property for SubAuto {
  type Value = Self;

    const NAME: &CStr = c"sub-auto";
}

impl GetProperty for SubAuto {}

pub struct SubAutoExts;

impl Property for SubAutoExts {
    // type: String list
    // default_value: Some(Array([String("ass"), String("idx"), String("lrc"), String("mks"), String("pgs"), String("rt"), String("sbv"), String("scc"), String("smi"), String("srt"), String("srv3"), String("ssa"), String("sub"), String("sup"), String("utf"), String("utf-8"), String("utf8"), String("vtt"), String("ytt")]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"sub-auto-exts";
}

impl GetProperty for SubAutoExts {}

pub enum AudioFileAuto {
  // no
  No,
  // exact
  Exact,
  // fuzzy
  Fuzzy,
  // all
  All,
}

impl Property for AudioFileAuto {
  type Value = Self;

    const NAME: &CStr = c"audio-file-auto";
}

impl GetProperty for AudioFileAuto {}

pub struct AudioExts;

impl Property for AudioExts {
    // type: String list
    // default_value: Some(Array([String("aac"), String("ac3"), String("aiff"), String("ape"), String("au"), String("dff"), String("dsf"), String("dts"), String("eac3"), String("flac"), String("m4a"), String("mka"), String("mp1"), String("mp2"), String("mp3"), String("mpc"), String("oga"), String("ogg"), String("ogm"), String("opus"), String("tak"), String("thd"), String("tta"), String("wav"), String("wma"), String("wv")]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"audio-exts";
}

impl GetProperty for AudioExts {}

pub enum CoverArtAuto {
  // no
  No,
  // exact
  Exact,
  // fuzzy
  Fuzzy,
  // all
  All,
}

impl Property for CoverArtAuto {
  type Value = Self;

    const NAME: &CStr = c"cover-art-auto";
}

impl GetProperty for CoverArtAuto {}

pub struct ImageExts;

impl Property for ImageExts {
    // type: String list
    // default_value: Some(Array([String("avif"), String("bmp"), String("gif"), String("heic"), String("heif"), String("j2k"), String("jp2"), String("jpeg"), String("jpg"), String("jxl"), String("png"), String("qoi"), String("svg"), String("tga"), String("tif"), String("tiff"), String("webp")]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"image-exts";
}

impl GetProperty for ImageExts {}

pub struct CoverArtWhitelist;

impl Property for CoverArtWhitelist {
    // type: String list
    // default_value: Some(Array([String("AlbumArt"), String("Album"), String("cover"), String("front"), String("AlbumArtSmall"), String("Folder"), String(".folder"), String("thumb")]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"cover-art-whitelist";
}

impl GetProperty for CoverArtWhitelist {}

pub struct VideoExts;

impl Property for VideoExts {
    // type: String list
    // default_value: Some(Array([String("3g2"), String("3gp"), String("avi"), String("flv"), String("ivf"), String("m2ts"), String("m4v"), String("mj2"), String("mkv"), String("mov"), String("mp4"), String("mpeg"), String("mpg"), String("mxf"), String("ogv"), String("rmvb"), String("ts"), String("webm"), String("wmv"), String("y4m")]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"video-exts";
}

impl GetProperty for VideoExts {}

pub struct ArchiveExts;

impl Property for ArchiveExts {
    // type: String list
    // default_value: Some(Array([String("zip"), String("rar"), String("7z"), String("cbz"), String("cbr")]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"archive-exts";
}

impl GetProperty for ArchiveExts {}

pub struct PlaylistExts;

impl Property for PlaylistExts {
    // type: String list
    // default_value: Some(Array([String("cue"), String("edl"), String("m3u"), String("m3u8"), String("pls"), String("strm")]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"playlist-exts";
}

impl GetProperty for PlaylistExts {}

pub struct OsdBar;

impl Property for OsdBar {
    type Value = bool;

    const NAME: &CStr = c"osd-bar";
}

impl GetProperty for OsdBar {}

pub struct AudioExclusive;

impl Property for AudioExclusive {
    type Value = bool;

    const NAME: &CStr = c"audio-exclusive";
}

impl GetProperty for AudioExclusive {}

pub struct AudioFallbackToNull;

impl Property for AudioFallbackToNull {
    type Value = bool;

    const NAME: &CStr = c"audio-fallback-to-null";
}

impl GetProperty for AudioFallbackToNull {}

pub struct AudioStreamSilence;

impl Property for AudioStreamSilence {
    type Value = bool;

    const NAME: &CStr = c"audio-stream-silence";
}

impl GetProperty for AudioStreamSilence {}

pub struct AudioWaitOpen;

impl Property for AudioWaitOpen {
    type Value = f32;

    const NAME: &CStr = c"audio-wait-open";
}

impl GetProperty for AudioWaitOpen {}

pub enum ForceWindow {
  // no
  No,
  // yes
  Yes,
  // immediate
  Immediate,
}

impl Property for ForceWindow {
  type Value = Self;

    const NAME: &CStr = c"force-window";
}

impl GetProperty for ForceWindow {}

pub struct VolumeMax;

impl Property for VolumeMax {
    type Value = f32;

    const NAME: &CStr = c"volume-max";
}

impl GetProperty for VolumeMax {}

pub struct Volume;

impl Property for Volume {
    type Value = f32;

    const NAME: &CStr = c"volume";
}

impl GetProperty for Volume {}

pub struct VolumeGainMax;

impl Property for VolumeGainMax {
    type Value = f32;

    const NAME: &CStr = c"volume-gain-max";
}

impl GetProperty for VolumeGainMax {}

pub struct VolumeGainMin;

impl Property for VolumeGainMin {
    type Value = f32;

    const NAME: &CStr = c"volume-gain-min";
}

impl GetProperty for VolumeGainMin {}

pub struct VolumeGain;

impl Property for VolumeGain {
    type Value = f32;

    const NAME: &CStr = c"volume-gain";
}

impl GetProperty for VolumeGain {}

pub struct Mute;

impl Property for Mute {
    type Value = bool;

    const NAME: &CStr = c"mute";
}

impl GetProperty for Mute {}

pub enum Replaygain {
  // no
  No,
  // track
  Track,
  // album
  Album,
}

impl Property for Replaygain {
  type Value = Self;

    const NAME: &CStr = c"replaygain";
}

impl GetProperty for Replaygain {}

pub struct ReplaygainPreamp;

impl Property for ReplaygainPreamp {
    type Value = f32;

    const NAME: &CStr = c"replaygain-preamp";
}

impl GetProperty for ReplaygainPreamp {}

pub struct ReplaygainClip;

impl Property for ReplaygainClip {
    type Value = bool;

    const NAME: &CStr = c"replaygain-clip";
}

impl GetProperty for ReplaygainClip {}

pub struct ReplaygainFallback;

impl Property for ReplaygainFallback {
    type Value = f32;

    const NAME: &CStr = c"replaygain-fallback";
}

impl GetProperty for ReplaygainFallback {}

pub enum GaplessAudio {
  // no
  No,
  // yes
  Yes,
  // weak
  Weak,
}

impl Property for GaplessAudio {
  type Value = Self;

    const NAME: &CStr = c"gapless-audio";
}

impl GetProperty for GaplessAudio {}

pub struct Title;

impl Property for Title {
    type Value = CString;

    const NAME: &CStr = c"title";
}

impl GetProperty for Title {}

pub struct ForceMediaTitle;

impl Property for ForceMediaTitle {
    type Value = CString;

    const NAME: &CStr = c"force-media-title";
}

impl GetProperty for ForceMediaTitle {}

pub enum CursorAutohide {
  // no
  No,
  // always
  Always,
}

impl Property for CursorAutohide {
  type Value = Self;

    const NAME: &CStr = c"cursor-autohide";
}

impl GetProperty for CursorAutohide {}

pub struct CursorAutohideFsOnly;

impl Property for CursorAutohideFsOnly {
    type Value = bool;

    const NAME: &CStr = c"cursor-autohide-fs-only";
}

impl GetProperty for CursorAutohideFsOnly {}

pub enum StopScreensaver {
  // no
  No,
  // yes
  Yes,
  // always
  Always,
}

impl Property for StopScreensaver {
  type Value = Self;

    const NAME: &CStr = c"stop-screensaver";
}

impl GetProperty for StopScreensaver {}

pub struct UseFiledirConf;

impl Property for UseFiledirConf {
    type Value = bool;

    const NAME: &CStr = c"use-filedir-conf";
}

impl GetProperty for UseFiledirConf {}

pub enum OsdLevel {
  // 0
  Level0,
  // 1
  Level1,
  // 2
  Level2,
  // 3
  Level3,
}

impl Property for OsdLevel {
  type Value = Self;

    const NAME: &CStr = c"osd-level";
}

impl GetProperty for OsdLevel {}

pub enum OsdOnSeek {
  // no
  No,
  // bar
  Bar,
  // msg
  Msg,
  // msg-bar
  MsgBar,
}

impl Property for OsdOnSeek {
  type Value = Self;

    const NAME: &CStr = c"osd-on-seek";
}

impl GetProperty for OsdOnSeek {}

pub struct OsdDuration;

impl Property for OsdDuration {
    type Value = i64;

    const NAME: &CStr = c"osd-duration";
}

impl GetProperty for OsdDuration {}

pub struct OsdFractions;

impl Property for OsdFractions {
    type Value = bool;

    const NAME: &CStr = c"osd-fractions";
}

impl GetProperty for OsdFractions {}

pub struct Sstep;

impl Property for Sstep {
    type Value = f64;

    const NAME: &CStr = c"sstep";
}

impl GetProperty for Sstep {}

pub enum Framedrop {
  // no
  No,
  // vo
  Vo,
  // decoder
  Decoder,
  // decoder+vo
  DecoderPlusVo,
}

impl Property for Framedrop {
  type Value = Self;

    const NAME: &CStr = c"framedrop";
}

impl GetProperty for Framedrop {}

pub struct VideoLatencyHacks;

impl Property for VideoLatencyHacks {
    type Value = bool;

    const NAME: &CStr = c"video-latency-hacks";
}

impl GetProperty for VideoLatencyHacks {}

pub struct Untimed;

impl Property for Untimed {
    type Value = bool;

    const NAME: &CStr = c"untimed";
}

impl GetProperty for Untimed {}

pub struct StreamDump;

impl Property for StreamDump {
    type Value = CString;

    const NAME: &CStr = c"stream-dump";
}

impl GetProperty for StreamDump {}

pub struct StopPlaybackOnInitFailure;

impl Property for StopPlaybackOnInitFailure {
    type Value = bool;

    const NAME: &CStr = c"stop-playback-on-init-failure";
}

impl GetProperty for StopPlaybackOnInitFailure {}

pub enum LoopPlaylist {
  // no
  No,
  // inf
  Inf,
  // force
  Force,
}

impl Property for LoopPlaylist {
  type Value = Self;

    const NAME: &CStr = c"loop-playlist";
}

impl GetProperty for LoopPlaylist {}

pub enum LoopFile {
  // no
  No,
  // inf
  Inf,
}

impl Property for LoopFile {
  type Value = Self;

    const NAME: &CStr = c"loop-file";
}

impl GetProperty for LoopFile {}

pub struct ResumePlayback;

impl Property for ResumePlayback {
    type Value = bool;

    const NAME: &CStr = c"resume-playback";
}

impl GetProperty for ResumePlayback {}

pub struct ResumePlaybackCheckMtime;

impl Property for ResumePlaybackCheckMtime {
    type Value = bool;

    const NAME: &CStr = c"resume-playback-check-mtime";
}

impl GetProperty for ResumePlaybackCheckMtime {}

pub struct SavePositionOnQuit;

impl Property for SavePositionOnQuit {
    type Value = bool;

    const NAME: &CStr = c"save-position-on-quit";
}

impl GetProperty for SavePositionOnQuit {}

pub struct WriteFilenameInWatchLaterConfig;

impl Property for WriteFilenameInWatchLaterConfig {
    type Value = bool;

    const NAME: &CStr = c"write-filename-in-watch-later-config";
}

impl GetProperty for WriteFilenameInWatchLaterConfig {}

pub struct IgnorePathInWatchLaterConfig;

impl Property for IgnorePathInWatchLaterConfig {
    type Value = bool;

    const NAME: &CStr = c"ignore-path-in-watch-later-config";
}

impl GetProperty for IgnorePathInWatchLaterConfig {}

pub struct WatchLaterDir;

impl Property for WatchLaterDir {
    type Value = CString;

    const NAME: &CStr = c"watch-later-dir";
}

impl GetProperty for WatchLaterDir {}

pub struct WatchLaterOptions;

impl Property for WatchLaterOptions {
    // type: String list
    // default_value: Some(Array([String("start"), String("speed"), String("pitch"), String("edition"), String("volume"), String("mute"), String("audio-delay"), String("gamma"), String("brightness"), String("contrast"), String("saturation"), String("hue"), String("deinterlace"), String("vf"), String("af"), String("panscan"), String("aid"), String("vid"), String("sid"), String("sub-delay"), String("sub-speed"), String("sub-pos"), String("sub-visibility"), String("sub-scale"), String("sub-use-margins"), String("sub-ass-force-margins"), String("sub-ass-use-video-data"), String("sub-ass-override"), String("secondary-sid"), String("secondary-sub-delay"), String("secondary-sub-pos"), String("secondary-sub-scale"), String("secondary-sub-ass-override"), String("secondary-sub-visibility"), String("ab-loop-a"), String("ab-loop-b"), String("video-aspect-override"), String("video-aspect-method"), String("video-unscaled"), String("video-pan-x"), String("video-pan-y"), String("video-rotate"), String("video-crop"), String("video-zoom"), String("video-scale-x"), String("video-scale-y"), String("video-align-x"), String("video-align-y")]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"watch-later-options";
}

impl GetProperty for WatchLaterOptions {}

pub struct SaveWatchHistory;

impl Property for SaveWatchHistory {
    type Value = bool;

    const NAME: &CStr = c"save-watch-history";
}

impl GetProperty for SaveWatchHistory {}

pub struct WatchHistoryPath;

impl Property for WatchHistoryPath {
    type Value = CString;

    const NAME: &CStr = c"watch-history-path";
}

impl GetProperty for WatchHistoryPath {}

pub struct OrderedChapters;

impl Property for OrderedChapters {
    type Value = bool;

    const NAME: &CStr = c"ordered-chapters";
}

impl GetProperty for OrderedChapters {}

pub struct OrderedChaptersFiles;

impl Property for OrderedChaptersFiles {
    type Value = CString;

    const NAME: &CStr = c"ordered-chapters-files";
}

impl GetProperty for OrderedChaptersFiles {}

pub struct ChapterMergeThreshold;

impl Property for ChapterMergeThreshold {
    type Value = i64;

    const NAME: &CStr = c"chapter-merge-threshold";
}

impl GetProperty for ChapterMergeThreshold {}

pub struct ChapterSeekThreshold;

impl Property for ChapterSeekThreshold {
    type Value = f64;

    const NAME: &CStr = c"chapter-seek-threshold";
}

impl GetProperty for ChapterSeekThreshold {}

pub struct ChaptersFile;

impl Property for ChaptersFile {
    type Value = CString;

    const NAME: &CStr = c"chapters-file";
}

impl GetProperty for ChaptersFile {}

pub struct MergeFiles;

impl Property for MergeFiles {
    type Value = bool;

    const NAME: &CStr = c"merge-files";
}

impl GetProperty for MergeFiles {}

pub struct InitialAudioSync;

impl Property for InitialAudioSync {
    type Value = bool;

    const NAME: &CStr = c"initial-audio-sync";
}

impl GetProperty for InitialAudioSync {}

pub struct VideoSyncMaxVideoChange;

impl Property for VideoSyncMaxVideoChange {
    type Value = f64;

    const NAME: &CStr = c"video-sync-max-video-change";
}

impl GetProperty for VideoSyncMaxVideoChange {}

pub struct VideoSyncMaxAudioChange;

impl Property for VideoSyncMaxAudioChange {
    type Value = f64;

    const NAME: &CStr = c"video-sync-max-audio-change";
}

impl GetProperty for VideoSyncMaxAudioChange {}

pub struct VideoSyncMaxFactor;

impl Property for VideoSyncMaxFactor {
    type Value = i64;

    const NAME: &CStr = c"video-sync-max-factor";
}

impl GetProperty for VideoSyncMaxFactor {}

pub enum HrSeek {
  // no
  No,
  // absolute
  Absolute,
  // yes
  Yes,
  // default
  Default,
}

impl Property for HrSeek {
  type Value = Self;

    const NAME: &CStr = c"hr-seek";
}

impl GetProperty for HrSeek {}

pub struct HrSeekDemuxerOffset;

impl Property for HrSeekDemuxerOffset {
    type Value = f32;

    const NAME: &CStr = c"hr-seek-demuxer-offset";
}

impl GetProperty for HrSeekDemuxerOffset {}

pub struct HrSeekFramedrop;

impl Property for HrSeekFramedrop {
    type Value = bool;

    const NAME: &CStr = c"hr-seek-framedrop";
}

impl GetProperty for HrSeekFramedrop {}

pub enum Autosync {
  // no
  No,
}

impl Property for Autosync {
  type Value = Self;

    const NAME: &CStr = c"autosync";
}

impl GetProperty for Autosync {}

pub enum TermOsd {
  // force
  Force,
  // auto
  Auto,
  // no
  No,
}

impl Property for TermOsd {
  type Value = Self;

    const NAME: &CStr = c"term-osd";
}

impl GetProperty for TermOsd {}

pub struct TermOsdBar;

impl Property for TermOsdBar {
    type Value = bool;

    const NAME: &CStr = c"term-osd-bar";
}

impl GetProperty for TermOsdBar {}

pub struct TermOsdBarChars;

impl Property for TermOsdBarChars {
    type Value = CString;

    const NAME: &CStr = c"term-osd-bar-chars";
}

impl GetProperty for TermOsdBarChars {}

pub struct TermTitle;

impl Property for TermTitle {
    type Value = CString;

    const NAME: &CStr = c"term-title";
}

impl GetProperty for TermTitle {}

pub struct TermPlayingMsg;

impl Property for TermPlayingMsg {
    type Value = CString;

    const NAME: &CStr = c"term-playing-msg";
}

impl GetProperty for TermPlayingMsg {}

pub struct OsdPlayingMsg;

impl Property for OsdPlayingMsg {
    type Value = CString;

    const NAME: &CStr = c"osd-playing-msg";
}

impl GetProperty for OsdPlayingMsg {}

pub struct OsdPlayingMsgDuration;

impl Property for OsdPlayingMsgDuration {
    type Value = i64;

    const NAME: &CStr = c"osd-playing-msg-duration";
}

impl GetProperty for OsdPlayingMsgDuration {}

pub struct TermStatusMsg;

impl Property for TermStatusMsg {
    type Value = CString;

    const NAME: &CStr = c"term-status-msg";
}

impl GetProperty for TermStatusMsg {}

pub struct OsdStatusMsg;

impl Property for OsdStatusMsg {
    type Value = CString;

    const NAME: &CStr = c"osd-status-msg";
}

impl GetProperty for OsdStatusMsg {}

pub struct OsdMsg1;

impl Property for OsdMsg1 {
    type Value = CString;

    const NAME: &CStr = c"osd-msg1";
}

impl GetProperty for OsdMsg1 {}

pub struct OsdMsg2;

impl Property for OsdMsg2 {
    type Value = CString;

    const NAME: &CStr = c"osd-msg2";
}

impl GetProperty for OsdMsg2 {}

pub struct OsdMsg3;

impl Property for OsdMsg3 {
    type Value = CString;

    const NAME: &CStr = c"osd-msg3";
}

impl GetProperty for OsdMsg3 {}

pub enum OsdPlaylistEntry {
  // title
  Title,
  // filename
  Filename,
  // both
  Both,
}

impl Property for OsdPlaylistEntry {
  type Value = Self;

    const NAME: &CStr = c"osd-playlist-entry";
}

impl GetProperty for OsdPlaylistEntry {}

pub struct VideoOsd;

impl Property for VideoOsd {
    type Value = bool;

    const NAME: &CStr = c"video-osd";
}

impl GetProperty for VideoOsd {}

pub enum Idle {
  // no
  No,
  // once
  Once,
  // yes
  Yes,
}

impl Property for Idle {
  type Value = Self;

    const NAME: &CStr = c"idle";
}

impl GetProperty for Idle {}

pub struct InputCommands;

impl Property for InputCommands {
    // type: String list
    // default_value: Some(Array([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"input-commands";
}

impl GetProperty for InputCommands {}

pub struct InputTerminal;

impl Property for InputTerminal {
    type Value = bool;

    const NAME: &CStr = c"input-terminal";
}

impl GetProperty for InputTerminal {}

pub struct InputIpcServer;

impl Property for InputIpcServer {
    type Value = CString;

    const NAME: &CStr = c"input-ipc-server";
}

impl GetProperty for InputIpcServer {}

pub struct InputIpcClient;

impl Property for InputIpcClient {
    type Value = CString;

    const NAME: &CStr = c"input-ipc-client";
}

impl GetProperty for InputIpcClient {}

pub struct ScreenshotTemplate;

impl Property for ScreenshotTemplate {
    type Value = CString;

    const NAME: &CStr = c"screenshot-template";
}

impl GetProperty for ScreenshotTemplate {}

pub struct ScreenshotDir;

impl Property for ScreenshotDir {
    type Value = CString;

    const NAME: &CStr = c"screenshot-dir";
}

impl GetProperty for ScreenshotDir {}

pub struct ScreenshotSw;

impl Property for ScreenshotSw {
    type Value = bool;

    const NAME: &CStr = c"screenshot-sw";
}

impl GetProperty for ScreenshotSw {}

pub struct InputBuiltinDragAndDrop;

impl Property for InputBuiltinDragAndDrop {
    type Value = bool;

    const NAME: &CStr = c"input-builtin-drag-and-drop";
}

impl GetProperty for InputBuiltinDragAndDrop {}

pub struct DvdDevice;

impl Property for DvdDevice {
    type Value = CString;

    const NAME: &CStr = c"dvd-device";
}

impl GetProperty for DvdDevice {}

pub struct DvdSpeed;

impl Property for DvdSpeed {
    type Value = i64;

    const NAME: &CStr = c"dvd-speed";
}

impl GetProperty for DvdSpeed {}

pub struct DvdAngle;

impl Property for DvdAngle {
    type Value = i64;

    const NAME: &CStr = c"dvd-angle";
}

impl GetProperty for DvdAngle {}

pub enum DvdRegion {
  // auto
  Auto,
}

impl Property for DvdRegion {
  type Value = Self;

    const NAME: &CStr = c"dvd-region";
}

impl GetProperty for DvdRegion {}

pub struct BlurayDevice;

impl Property for BlurayDevice {
    type Value = CString;

    const NAME: &CStr = c"bluray-device";
}

impl GetProperty for BlurayDevice {}

pub struct BlurayKeyFile;

impl Property for BlurayKeyFile {
    type Value = CString;

    const NAME: &CStr = c"bluray-key-file";
}

impl GetProperty for BlurayKeyFile {}

pub struct BlurayAngle;

impl Property for BlurayAngle {
    type Value = i64;

    const NAME: &CStr = c"bluray-angle";
}

impl GetProperty for BlurayAngle {}

pub struct BlurayMinTitleLength;

impl Property for BlurayMinTitleLength {
    type Value = i64;

    const NAME: &CStr = c"bluray-min-title-length";
}

impl GetProperty for BlurayMinTitleLength {}

pub enum BlurayRegion {
  // auto
  Auto,
  // a
  A,
  // b
  B,
  // c
  C,
}

impl Property for BlurayRegion {
  type Value = Self;

    const NAME: &CStr = c"bluray-region";
}

impl GetProperty for BlurayRegion {}

pub enum BlurayUoRestriction {
  // auto
  Auto,
  // disabled
  Disabled,
  // relaxed
  Relaxed,
  // safe
  Safe,
  // compliant
  Compliant,
}

impl Property for BlurayUoRestriction {
  type Value = Self;

    const NAME: &CStr = c"bluray-uo-restriction";
}

impl GetProperty for BlurayUoRestriction {}

pub struct DvbinProg;

impl Property for DvbinProg {
    type Value = CString;

    const NAME: &CStr = c"dvbin-prog";
}

impl GetProperty for DvbinProg {}

pub struct DvbinCard;

impl Property for DvbinCard {
    type Value = i64;

    const NAME: &CStr = c"dvbin-card";
}

impl GetProperty for DvbinCard {}

pub struct DvbinTimeout;

impl Property for DvbinTimeout {
    type Value = f32;

    const NAME: &CStr = c"dvbin-timeout";
}

impl GetProperty for DvbinTimeout {}

pub struct DvbinFile;

impl Property for DvbinFile {
    type Value = CString;

    const NAME: &CStr = c"dvbin-file";
}

impl GetProperty for DvbinFile {}

pub struct DvbinFullTransponder;

impl Property for DvbinFullTransponder {
    type Value = bool;

    const NAME: &CStr = c"dvbin-full-transponder";
}

impl GetProperty for DvbinFullTransponder {}

pub struct DvbinChannelSwitchOffset;

impl Property for DvbinChannelSwitchOffset {
    type Value = i64;

    const NAME: &CStr = c"dvbin-channel-switch-offset";
}

impl GetProperty for DvbinChannelSwitchOffset {}

pub struct HttpHeaderFields;

impl Property for HttpHeaderFields {
    // type: String list
    // default_value: Some(Array([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"http-header-fields";
}

impl GetProperty for HttpHeaderFields {}

pub struct UserAgent;

impl Property for UserAgent {
    type Value = CString;

    const NAME: &CStr = c"user-agent";
}

impl GetProperty for UserAgent {}

pub struct Referrer;

impl Property for Referrer {
    type Value = CString;

    const NAME: &CStr = c"referrer";
}

impl GetProperty for Referrer {}

pub struct Cookies;

impl Property for Cookies {
    type Value = bool;

    const NAME: &CStr = c"cookies";
}

impl GetProperty for Cookies {}

pub struct CookiesFile;

impl Property for CookiesFile {
    type Value = CString;

    const NAME: &CStr = c"cookies-file";
}

impl GetProperty for CookiesFile {}

pub struct TlsVerify;

impl Property for TlsVerify {
    type Value = bool;

    const NAME: &CStr = c"tls-verify";
}

impl GetProperty for TlsVerify {}

pub struct TlsCaFile;

impl Property for TlsCaFile {
    type Value = CString;

    const NAME: &CStr = c"tls-ca-file";
}

impl GetProperty for TlsCaFile {}

pub struct TlsCertFile;

impl Property for TlsCertFile {
    type Value = CString;

    const NAME: &CStr = c"tls-cert-file";
}

impl GetProperty for TlsCertFile {}

pub struct TlsKeyFile;

impl Property for TlsKeyFile {
    type Value = CString;

    const NAME: &CStr = c"tls-key-file";
}

impl GetProperty for TlsKeyFile {}

pub struct NetworkTimeout;

impl Property for NetworkTimeout {
    type Value = f64;

    const NAME: &CStr = c"network-timeout";
}

impl GetProperty for NetworkTimeout {}

pub struct HttpProxy;

impl Property for HttpProxy {
    type Value = CString;

    const NAME: &CStr = c"http-proxy";
}

impl GetProperty for HttpProxy {}

pub struct StreamLavfO;

impl Property for StreamLavfO {
    // type: Key/value list
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"stream-lavf-o";
}

impl GetProperty for StreamLavfO {}

pub enum Deinterlace {
  // no
  No,
  // yes
  Yes,
  // auto
  Auto,
}

impl Property for Deinterlace {
  type Value = Self;

    const NAME: &CStr = c"deinterlace";
}

impl GetProperty for Deinterlace {}

pub enum DeinterlaceFieldParity {
  // tff
  Tff,
  // bff
  Bff,
  // auto
  Auto,
}

impl Property for DeinterlaceFieldParity {
  type Value = Self;

    const NAME: &CStr = c"deinterlace-field-parity";
}

impl GetProperty for DeinterlaceFieldParity {}

pub struct CorrectPts;

impl Property for CorrectPts {
    type Value = bool;

    const NAME: &CStr = c"correct-pts";
}

impl GetProperty for CorrectPts {}

pub struct ContainerFpsOverride;

impl Property for ContainerFpsOverride {
    type Value = f64;

    const NAME: &CStr = c"container-fps-override";
}

impl GetProperty for ContainerFpsOverride {}

pub struct Ad;

impl Property for Ad {
    type Value = CString;

    const NAME: &CStr = c"ad";
}

impl GetProperty for Ad {}

pub struct Vd;

impl Property for Vd {
    type Value = CString;

    const NAME: &CStr = c"vd";
}

impl GetProperty for Vd {}

pub struct AudioSpdif;

impl Property for AudioSpdif {
    type Value = CString;

    const NAME: &CStr = c"audio-spdif";
}

impl GetProperty for AudioSpdif {}

pub enum VideoRotate {
  // no
  No,
}

impl Property for VideoRotate {
  type Value = Self;

    const NAME: &CStr = c"video-rotate";
}

impl GetProperty for VideoRotate {}

pub struct VideoAspectOverride;

impl Property for VideoAspectOverride {
    // type: Aspect
    // default_value: Some(Double(-2.0))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"video-aspect-override";
}

impl GetProperty for VideoAspectOverride {}

pub enum VideoAspectMethod {
  // bitstream
  Bitstream,
  // container
  Container,
  // ignore
  Ignore,
}

impl Property for VideoAspectMethod {
  type Value = Self;

    const NAME: &CStr = c"video-aspect-method";
}

impl GetProperty for VideoAspectMethod {}

pub struct VideoReversalBuffer;

impl Property for VideoReversalBuffer {
    type Value = u32;

    const NAME: &CStr = c"video-reversal-buffer";
}

impl GetProperty for VideoReversalBuffer {}

pub struct AudioReversalBuffer;

impl Property for AudioReversalBuffer {
    type Value = u32;

    const NAME: &CStr = c"audio-reversal-buffer";
}

impl GetProperty for AudioReversalBuffer {}

pub struct VdQueueEnable;

impl Property for VdQueueEnable {
    type Value = bool;

    const NAME: &CStr = c"vd-queue-enable";
}

impl GetProperty for VdQueueEnable {}

pub struct VdQueueMaxSecs;

impl Property for VdQueueMaxSecs {
    type Value = f64;

    const NAME: &CStr = c"vd-queue-max-secs";
}

impl GetProperty for VdQueueMaxSecs {}

pub struct VdQueueMaxBytes;

impl Property for VdQueueMaxBytes {
    type Value = u32;

    const NAME: &CStr = c"vd-queue-max-bytes";
}

impl GetProperty for VdQueueMaxBytes {}

pub struct VdQueueMaxSamples;

impl Property for VdQueueMaxSamples {
    type Value = i64;

    const NAME: &CStr = c"vd-queue-max-samples";
}

impl GetProperty for VdQueueMaxSamples {}

pub struct AdQueueEnable;

impl Property for AdQueueEnable {
    type Value = bool;

    const NAME: &CStr = c"ad-queue-enable";
}

impl GetProperty for AdQueueEnable {}

pub struct AdQueueMaxSecs;

impl Property for AdQueueMaxSecs {
    type Value = f64;

    const NAME: &CStr = c"ad-queue-max-secs";
}

impl GetProperty for AdQueueMaxSecs {}

pub struct AdQueueMaxBytes;

impl Property for AdQueueMaxBytes {
    type Value = u32;

    const NAME: &CStr = c"ad-queue-max-bytes";
}

impl GetProperty for AdQueueMaxBytes {}

pub struct AdQueueMaxSamples;

impl Property for AdQueueMaxSamples {
    type Value = i64;

    const NAME: &CStr = c"ad-queue-max-samples";
}

impl GetProperty for AdQueueMaxSamples {}

pub struct VdLavcFast;

impl Property for VdLavcFast {
    type Value = bool;

    const NAME: &CStr = c"vd-lavc-fast";
}

impl GetProperty for VdLavcFast {}

pub enum VdLavcFilmGrain {
  // auto
  Auto,
  // cpu
  Cpu,
  // gpu
  Gpu,
}

impl Property for VdLavcFilmGrain {
  type Value = Self;

    const NAME: &CStr = c"vd-lavc-film-grain";
}

impl GetProperty for VdLavcFilmGrain {}

pub struct VdLavcShowAll;

impl Property for VdLavcShowAll {
    type Value = bool;

    const NAME: &CStr = c"vd-lavc-show-all";
}

impl GetProperty for VdLavcShowAll {}

pub enum VdLavcSkiploopfilter {
  // none
  None,
  // default
  Default,
  // nonref
  Nonref,
  // bidir
  Bidir,
  // nonkey
  Nonkey,
  // all
  All,
}

impl Property for VdLavcSkiploopfilter {
  type Value = Self;

    const NAME: &CStr = c"vd-lavc-skiploopfilter";
}

impl GetProperty for VdLavcSkiploopfilter {}

pub enum VdLavcSkipidct {
  // none
  None,
  // default
  Default,
  // nonref
  Nonref,
  // bidir
  Bidir,
  // nonkey
  Nonkey,
  // all
  All,
}

impl Property for VdLavcSkipidct {
  type Value = Self;

    const NAME: &CStr = c"vd-lavc-skipidct";
}

impl GetProperty for VdLavcSkipidct {}

pub enum VdLavcSkipframe {
  // none
  None,
  // default
  Default,
  // nonref
  Nonref,
  // bidir
  Bidir,
  // nonkey
  Nonkey,
  // all
  All,
}

impl Property for VdLavcSkipframe {
  type Value = Self;

    const NAME: &CStr = c"vd-lavc-skipframe";
}

impl GetProperty for VdLavcSkipframe {}

pub enum VdLavcFramedrop {
  // none
  None,
  // default
  Default,
  // nonref
  Nonref,
  // bidir
  Bidir,
  // nonkey
  Nonkey,
  // all
  All,
}

impl Property for VdLavcFramedrop {
  type Value = Self;

    const NAME: &CStr = c"vd-lavc-framedrop";
}

impl GetProperty for VdLavcFramedrop {}

pub struct VdLavcThreads;

impl Property for VdLavcThreads {
    type Value = i64;

    const NAME: &CStr = c"vd-lavc-threads";
}

impl GetProperty for VdLavcThreads {}

pub struct VdLavcBitexact;

impl Property for VdLavcBitexact {
    type Value = bool;

    const NAME: &CStr = c"vd-lavc-bitexact";
}

impl GetProperty for VdLavcBitexact {}

pub struct VdLavcAssumeOldX264;

impl Property for VdLavcAssumeOldX264 {
    type Value = bool;

    const NAME: &CStr = c"vd-lavc-assume-old-x264";
}

impl GetProperty for VdLavcAssumeOldX264 {}

pub struct VdLavcCheckHwProfile;

impl Property for VdLavcCheckHwProfile {
    type Value = bool;

    const NAME: &CStr = c"vd-lavc-check-hw-profile";
}

impl GetProperty for VdLavcCheckHwProfile {}

pub struct VdLavcO;

impl Property for VdLavcO {
    // type: Key/value list
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"vd-lavc-o";
}

impl GetProperty for VdLavcO {}

pub enum VdLavcDr {
  // auto
  Auto,
  // no
  No,
  // yes
  Yes,
}

impl Property for VdLavcDr {
  type Value = Self;

    const NAME: &CStr = c"vd-lavc-dr";
}

impl GetProperty for VdLavcDr {}

pub struct VdApplyCropping;

impl Property for VdApplyCropping {
    type Value = bool;

    const NAME: &CStr = c"vd-apply-cropping";
}

impl GetProperty for VdApplyCropping {}

pub struct AdLavcAc3Drc;

impl Property for AdLavcAc3Drc {
    type Value = f32;

    const NAME: &CStr = c"ad-lavc-ac3drc";
}

impl GetProperty for AdLavcAc3Drc {}

pub struct AdLavcDownmix;

impl Property for AdLavcDownmix {
    type Value = bool;

    const NAME: &CStr = c"ad-lavc-downmix";
}

impl GetProperty for AdLavcDownmix {}

pub struct AdLavcThreads;

impl Property for AdLavcThreads {
    type Value = i64;

    const NAME: &CStr = c"ad-lavc-threads";
}

impl GetProperty for AdLavcThreads {}

pub struct AdLavcO;

impl Property for AdLavcO {
    // type: Key/value list
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"ad-lavc-o";
}

impl GetProperty for AdLavcO {}

pub struct Hwdec;

impl Property for Hwdec {
    // type: String list
    // default_value: Some(Array([String("no")]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"hwdec";
}

impl GetProperty for Hwdec {}

pub struct HwdecCodecs;

impl Property for HwdecCodecs {
    type Value = CString;

    const NAME: &CStr = c"hwdec-codecs";
}

impl GetProperty for HwdecCodecs {}

pub enum HwdecExtraFrames {
  // auto
  Auto,
}

impl Property for HwdecExtraFrames {
  type Value = Self;

    const NAME: &CStr = c"hwdec-extra-frames";
}

impl GetProperty for HwdecExtraFrames {}

pub struct HwdecImageFormat;

impl Property for HwdecImageFormat {
    // type: Image format
    // default_value: Some(String("no"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"hwdec-image-format";
}

impl GetProperty for HwdecImageFormat {}

pub enum HwdecSoftwareFallback {
  // no
  No,
  // yes
  Yes,
}

impl Property for HwdecSoftwareFallback {
  type Value = Self;

    const NAME: &CStr = c"hwdec-software-fallback";
}

impl GetProperty for HwdecSoftwareFallback {}

pub struct HwdecThreads;

impl Property for HwdecThreads {
    type Value = i64;

    const NAME: &CStr = c"hwdec-threads";
}

impl GetProperty for HwdecThreads {}

pub struct DemuxerLavfProbesize;

impl Property for DemuxerLavfProbesize {
    type Value = u32;

    const NAME: &CStr = c"demuxer-lavf-probesize";
}

impl GetProperty for DemuxerLavfProbesize {}

pub enum DemuxerLavfProbeInfo {
  // no
  No,
  // yes
  Yes,
  // auto
  Auto,
  // nostreams
  Nostreams,
}

impl Property for DemuxerLavfProbeInfo {
  type Value = Self;

    const NAME: &CStr = c"demuxer-lavf-probe-info";
}

impl GetProperty for DemuxerLavfProbeInfo {}

pub struct DemuxerLavfFormat;

impl Property for DemuxerLavfFormat {
    type Value = CString;

    const NAME: &CStr = c"demuxer-lavf-format";
}

impl GetProperty for DemuxerLavfFormat {}

pub struct DemuxerLavfAnalyzeduration;

impl Property for DemuxerLavfAnalyzeduration {
    type Value = f32;

    const NAME: &CStr = c"demuxer-lavf-analyzeduration";
}

impl GetProperty for DemuxerLavfAnalyzeduration {}

pub struct DemuxerLavfBuffersize;

impl Property for DemuxerLavfBuffersize {
    type Value = u32;

    const NAME: &CStr = c"demuxer-lavf-buffersize";
}

impl GetProperty for DemuxerLavfBuffersize {}

pub struct DemuxerLavfAllowMimetype;

impl Property for DemuxerLavfAllowMimetype {
    type Value = bool;

    const NAME: &CStr = c"demuxer-lavf-allow-mimetype";
}

impl GetProperty for DemuxerLavfAllowMimetype {}

pub struct DemuxerLavfProbescore;

impl Property for DemuxerLavfProbescore {
    type Value = i64;

    const NAME: &CStr = c"demuxer-lavf-probescore";
}

impl GetProperty for DemuxerLavfProbescore {}

pub struct DemuxerLavfHacks;

impl Property for DemuxerLavfHacks {
    type Value = bool;

    const NAME: &CStr = c"demuxer-lavf-hacks";
}

impl GetProperty for DemuxerLavfHacks {}

pub struct DemuxerLavfO;

impl Property for DemuxerLavfO {
    // type: Key/value list
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"demuxer-lavf-o";
}

impl GetProperty for DemuxerLavfO {}

pub struct SubCodepage;

impl Property for SubCodepage {
    type Value = CString;

    const NAME: &CStr = c"sub-codepage";
}

impl GetProperty for SubCodepage {}

pub enum RtspTransport {
  // lavf
  Lavf,
  // udp
  Udp,
  // tcp
  Tcp,
  // http
  Http,
  // udp_multicast
  UdpMulticast,
}

impl Property for RtspTransport {
  type Value = Self;

    const NAME: &CStr = c"rtsp-transport";
}

impl GetProperty for RtspTransport {}

pub enum DemuxerLavfLinearizeTimestamps {
  // no
  No,
  // auto
  Auto,
  // yes
  Yes,
}

impl Property for DemuxerLavfLinearizeTimestamps {
  type Value = Self;

    const NAME: &CStr = c"demuxer-lavf-linearize-timestamps";
}

impl GetProperty for DemuxerLavfLinearizeTimestamps {}

pub struct DemuxerLavfPropagateOpts;

impl Property for DemuxerLavfPropagateOpts {
    type Value = bool;

    const NAME: &CStr = c"demuxer-lavf-propagate-opts";
}

impl GetProperty for DemuxerLavfPropagateOpts {}

pub struct DemuxerRawaudioChannels;

impl Property for DemuxerRawaudioChannels {
    // type: Audio channels or channel map
    // default_value: Some(String("stereo"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"demuxer-rawaudio-channels";
}

impl GetProperty for DemuxerRawaudioChannels {}

pub struct DemuxerRawaudioRate;

impl Property for DemuxerRawaudioRate {
    type Value = i64;

    const NAME: &CStr = c"demuxer-rawaudio-rate";
}

impl GetProperty for DemuxerRawaudioRate {}

pub enum DemuxerRawaudioFormat {
  // u8
  U8,
  // s8
  S8,
  // u16le
  U16Le,
  // u16be
  U16Be,
  // s16le
  S16Le,
  // s16be
  S16Be,
  // u24le
  U24Le,
  // u24be
  U24Be,
  // s24le
  S24Le,
  // s24be
  S24Be,
  // u32le
  U32Le,
  // u32be
  U32Be,
  // s32le
  S32Le,
  // s32be
  S32Be,
  // floatle
  Floatle,
  // floatbe
  Floatbe,
  // doublele
  Doublele,
  // doublebe
  Doublebe,
  // u16
  U16,
  // s16
  S16,
  // u24
  U24,
  // s24
  S24,
  // u32
  U32,
  // s32
  S32,
  // float
  Float,
  // double
  Double,
}

impl Property for DemuxerRawaudioFormat {
  type Value = Self;

    const NAME: &CStr = c"demuxer-rawaudio-format";
}

impl GetProperty for DemuxerRawaudioFormat {}

pub struct DemuxerRawvideoW;

impl Property for DemuxerRawvideoW {
    type Value = i64;

    const NAME: &CStr = c"demuxer-rawvideo-w";
}

impl GetProperty for DemuxerRawvideoW {}

pub struct DemuxerRawvideoH;

impl Property for DemuxerRawvideoH {
    type Value = i64;

    const NAME: &CStr = c"demuxer-rawvideo-h";
}

impl GetProperty for DemuxerRawvideoH {}

pub struct DemuxerRawvideoFormat;

impl Property for DemuxerRawvideoFormat {
    // type: FourCC
    // default_value: Some(String("30323449"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"demuxer-rawvideo-format";
}

impl GetProperty for DemuxerRawvideoFormat {}

pub struct DemuxerRawvideoMpFormat;

impl Property for DemuxerRawvideoMpFormat {
    // type: Image format
    // default_value: Some(String("no"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"demuxer-rawvideo-mp-format";
}

impl GetProperty for DemuxerRawvideoMpFormat {}

pub struct DemuxerRawvideoCodec;

impl Property for DemuxerRawvideoCodec {
    type Value = CString;

    const NAME: &CStr = c"demuxer-rawvideo-codec";
}

impl GetProperty for DemuxerRawvideoCodec {}

pub struct DemuxerRawvideoFps;

impl Property for DemuxerRawvideoFps {
    type Value = f32;

    const NAME: &CStr = c"demuxer-rawvideo-fps";
}

impl GetProperty for DemuxerRawvideoFps {}

pub struct DemuxerRawvideoSize;

impl Property for DemuxerRawvideoSize {
    type Value = i64;

    const NAME: &CStr = c"demuxer-rawvideo-size";
}

impl GetProperty for DemuxerRawvideoSize {}

pub enum DirectoryMode {
  // auto
  Auto,
  // lazy
  Lazy,
  // recursive
  Recursive,
  // ignore
  Ignore,
}

impl Property for DirectoryMode {
  type Value = Self;

    const NAME: &CStr = c"directory-mode";
}

impl GetProperty for DirectoryMode {}

pub enum DemuxerMkvSubtitlePreroll {
  // no
  No,
  // yes
  Yes,
  // index
  Index,
}

impl Property for DemuxerMkvSubtitlePreroll {
  type Value = Self;

    const NAME: &CStr = c"demuxer-mkv-subtitle-preroll";
}

impl GetProperty for DemuxerMkvSubtitlePreroll {}

pub struct DemuxerMkvSubtitlePrerollSecs;

impl Property for DemuxerMkvSubtitlePrerollSecs {
    type Value = f64;

    const NAME: &CStr = c"demuxer-mkv-subtitle-preroll-secs";
}

impl GetProperty for DemuxerMkvSubtitlePrerollSecs {}

pub struct DemuxerMkvSubtitlePrerollSecsIndex;

impl Property for DemuxerMkvSubtitlePrerollSecsIndex {
    type Value = f64;

    const NAME: &CStr = c"demuxer-mkv-subtitle-preroll-secs-index";
}

impl GetProperty for DemuxerMkvSubtitlePrerollSecsIndex {}

pub enum DemuxerMkvProbeVideoDuration {
  // no
  No,
  // yes
  Yes,
  // full
  Full,
}

impl Property for DemuxerMkvProbeVideoDuration {
  type Value = Self;

    const NAME: &CStr = c"demuxer-mkv-probe-video-duration";
}

impl GetProperty for DemuxerMkvProbeVideoDuration {}

pub struct DemuxerMkvProbeStartTime;

impl Property for DemuxerMkvProbeStartTime {
    type Value = bool;

    const NAME: &CStr = c"demuxer-mkv-probe-start-time";
}

impl GetProperty for DemuxerMkvProbeStartTime {}

pub struct DemuxerMkvCropCompat;

impl Property for DemuxerMkvCropCompat {
    type Value = bool;

    const NAME: &CStr = c"demuxer-mkv-crop-compat";
}

impl GetProperty for DemuxerMkvCropCompat {}

pub struct SubFps;

impl Property for SubFps {
    type Value = f32;

    const NAME: &CStr = c"sub-fps";
}

impl GetProperty for SubFps {}

pub struct SubSpeed;

impl Property for SubSpeed {
    type Value = f32;

    const NAME: &CStr = c"sub-speed";
}

impl GetProperty for SubSpeed {}

pub struct SubForcedEventsOnly;

impl Property for SubForcedEventsOnly {
    type Value = bool;

    const NAME: &CStr = c"sub-forced-events-only";
}

impl GetProperty for SubForcedEventsOnly {}

pub struct StretchDvdSubs;

impl Property for StretchDvdSubs {
    type Value = bool;

    const NAME: &CStr = c"stretch-dvd-subs";
}

impl GetProperty for StretchDvdSubs {}

pub struct StretchImageSubsToScreen;

impl Property for StretchImageSubsToScreen {
    type Value = bool;

    const NAME: &CStr = c"stretch-image-subs-to-screen";
}

impl GetProperty for StretchImageSubsToScreen {}

pub struct ImageSubsVideoResolution;

impl Property for ImageSubsVideoResolution {
    type Value = bool;

    const NAME: &CStr = c"image-subs-video-resolution";
}

impl GetProperty for ImageSubsVideoResolution {}

pub struct SubFixTiming;

impl Property for SubFixTiming {
    type Value = bool;

    const NAME: &CStr = c"sub-fix-timing";
}

impl GetProperty for SubFixTiming {}

pub struct SubFixTimingThreshold;

impl Property for SubFixTimingThreshold {
    type Value = i64;

    const NAME: &CStr = c"sub-fix-timing-threshold";
}

impl GetProperty for SubFixTimingThreshold {}

pub struct SubFixTimingKeep;

impl Property for SubFixTimingKeep {
    type Value = i64;

    const NAME: &CStr = c"sub-fix-timing-keep";
}

impl GetProperty for SubFixTimingKeep {}

pub struct SubStretchDurations;

impl Property for SubStretchDurations {
    type Value = bool;

    const NAME: &CStr = c"sub-stretch-durations";
}

impl GetProperty for SubStretchDurations {}

pub struct SubGauss;

impl Property for SubGauss {
    type Value = f32;

    const NAME: &CStr = c"sub-gauss";
}

impl GetProperty for SubGauss {}

pub struct SubGray;

impl Property for SubGray {
    type Value = bool;

    const NAME: &CStr = c"sub-gray";
}

impl GetProperty for SubGray {}

pub struct SubAss;

impl Property for SubAss {
    type Value = bool;

    const NAME: &CStr = c"sub-ass";
}

impl GetProperty for SubAss {}

pub struct SubScaleSigns;

impl Property for SubScaleSigns {
    type Value = bool;

    const NAME: &CStr = c"sub-scale-signs";
}

impl GetProperty for SubScaleSigns {}

pub struct SubLineSpacing;

impl Property for SubLineSpacing {
    type Value = f32;

    const NAME: &CStr = c"sub-line-spacing";
}

impl GetProperty for SubLineSpacing {}

pub struct SubUseMargins;

impl Property for SubUseMargins {
    type Value = bool;

    const NAME: &CStr = c"sub-use-margins";
}

impl GetProperty for SubUseMargins {}

pub struct SubAssForceMargins;

impl Property for SubAssForceMargins {
    type Value = bool;

    const NAME: &CStr = c"sub-ass-force-margins";
}

impl GetProperty for SubAssForceMargins {}

pub enum SubAssVsfilterColorCompat {
  // no
  No,
  // basic
  Basic,
  // full
  Full,
  // force-601
  Force601,
}

impl Property for SubAssVsfilterColorCompat {
  type Value = Self;

    const NAME: &CStr = c"sub-ass-vsfilter-color-compat";
}

impl GetProperty for SubAssVsfilterColorCompat {}

pub struct SubVsfilterBidiCompat;

impl Property for SubVsfilterBidiCompat {
    type Value = bool;

    const NAME: &CStr = c"sub-vsfilter-bidi-compat";
}

impl GetProperty for SubVsfilterBidiCompat {}

pub enum SubAssUseVideoData {
  // none
  None,
  // aspect-ratio
  AspectRatio,
  // all
  All,
}

impl Property for SubAssUseVideoData {
  type Value = Self;

    const NAME: &CStr = c"sub-ass-use-video-data";
}

impl GetProperty for SubAssUseVideoData {}

pub struct SubAssVideoAspectOverride;

impl Property for SubAssVideoAspectOverride {
    // type: Aspect
    // default_value: Some(Double(0.0))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"sub-ass-video-aspect-override";
}

impl GetProperty for SubAssVideoAspectOverride {}

pub struct Embeddedfonts;

impl Property for Embeddedfonts {
    type Value = bool;

    const NAME: &CStr = c"embeddedfonts";
}

impl GetProperty for Embeddedfonts {}

pub struct SubAssStyleOverrides;

impl Property for SubAssStyleOverrides {
    // type: String list
    // default_value: Some(Array([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"sub-ass-style-overrides";
}

impl GetProperty for SubAssStyleOverrides {}

pub struct SubAssStyles;

impl Property for SubAssStyles {
    type Value = CString;

    const NAME: &CStr = c"sub-ass-styles";
}

impl GetProperty for SubAssStyles {}

pub enum SubHinting {
  // none
  None,
  // light
  Light,
  // normal
  Normal,
  // native
  Native,
}

impl Property for SubHinting {
  type Value = Self;

    const NAME: &CStr = c"sub-hinting";
}

impl GetProperty for SubHinting {}

pub enum SubShaper {
  // simple
  Simple,
  // complex
  Complex,
}

impl Property for SubShaper {
  type Value = Self;

    const NAME: &CStr = c"sub-shaper";
}

impl GetProperty for SubShaper {}

pub struct SubAssPruneDelay;

impl Property for SubAssPruneDelay {
    type Value = f64;

    const NAME: &CStr = c"sub-ass-prune-delay";
}

impl GetProperty for SubAssPruneDelay {}

pub struct SubAssJustify;

impl Property for SubAssJustify {
    type Value = bool;

    const NAME: &CStr = c"sub-ass-justify";
}

impl GetProperty for SubAssJustify {}

pub struct SubScaleByWindow;

impl Property for SubScaleByWindow {
    type Value = bool;

    const NAME: &CStr = c"sub-scale-by-window";
}

impl GetProperty for SubScaleByWindow {}

pub struct SubScaleWithWindow;

impl Property for SubScaleWithWindow {
    type Value = bool;

    const NAME: &CStr = c"sub-scale-with-window";
}

impl GetProperty for SubScaleWithWindow {}

pub struct SubAssScaleWithWindow;

impl Property for SubAssScaleWithWindow {
    type Value = bool;

    const NAME: &CStr = c"sub-ass-scale-with-window";
}

impl GetProperty for SubAssScaleWithWindow {}

pub struct SubClearOnSeek;

impl Property for SubClearOnSeek {
    type Value = bool;

    const NAME: &CStr = c"sub-clear-on-seek";
}

impl GetProperty for SubClearOnSeek {}

pub struct TeletextPage;

impl Property for TeletextPage {
    type Value = i64;

    const NAME: &CStr = c"teletext-page";
}

impl GetProperty for TeletextPage {}

pub struct SubPastVideoEnd;

impl Property for SubPastVideoEnd {
    type Value = bool;

    const NAME: &CStr = c"sub-past-video-end";
}

impl GetProperty for SubPastVideoEnd {}

pub struct SubLavcO;

impl Property for SubLavcO {
    // type: Key/value list
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"sub-lavc-o";
}

impl GetProperty for SubLavcO {}

pub struct SubGlyphLimit;

impl Property for SubGlyphLimit {
    type Value = i64;

    const NAME: &CStr = c"sub-glyph-limit";
}

impl GetProperty for SubGlyphLimit {}

pub struct SubBitmapMaxSize;

impl Property for SubBitmapMaxSize {
    type Value = i64;

    const NAME: &CStr = c"sub-bitmap-max-size";
}

impl GetProperty for SubBitmapMaxSize {}

pub struct SubFont;

impl Property for SubFont {
    type Value = CString;

    const NAME: &CStr = c"sub-font";
}

impl GetProperty for SubFont {}

pub struct SubFontSize;

impl Property for SubFontSize {
    type Value = f32;

    const NAME: &CStr = c"sub-font-size";
}

impl GetProperty for SubFontSize {}

pub struct SubColor;

impl Property for SubColor {
    type Value = Color;

    const NAME: &CStr = c"sub-color";
}

impl GetProperty for SubColor {}

pub struct SubOutlineColor;

impl Property for SubOutlineColor {
    type Value = Color;

    const NAME: &CStr = c"sub-outline-color";
}

impl GetProperty for SubOutlineColor {}

pub struct SubBackColor;

impl Property for SubBackColor {
    type Value = Color;

    const NAME: &CStr = c"sub-back-color";
}

impl GetProperty for SubBackColor {}

pub struct SubOutlineSize;

impl Property for SubOutlineSize {
    type Value = f32;

    const NAME: &CStr = c"sub-outline-size";
}

impl GetProperty for SubOutlineSize {}

pub enum SubBorderStyle {
  // outline-and-shadow
  OutlineAndShadow,
  // opaque-box
  OpaqueBox,
  // background-box
  BackgroundBox,
}

impl Property for SubBorderStyle {
  type Value = Self;

    const NAME: &CStr = c"sub-border-style";
}

impl GetProperty for SubBorderStyle {}

pub struct SubShadowOffset;

impl Property for SubShadowOffset {
    type Value = f32;

    const NAME: &CStr = c"sub-shadow-offset";
}

impl GetProperty for SubShadowOffset {}

pub struct SubSpacing;

impl Property for SubSpacing {
    type Value = f32;

    const NAME: &CStr = c"sub-spacing";
}

impl GetProperty for SubSpacing {}

pub struct SubMarginX;

impl Property for SubMarginX {
    type Value = i64;

    const NAME: &CStr = c"sub-margin-x";
}

impl GetProperty for SubMarginX {}

pub struct SubMarginY;

impl Property for SubMarginY {
    type Value = i64;

    const NAME: &CStr = c"sub-margin-y";
}

impl GetProperty for SubMarginY {}

pub struct SubMarginYOffset;

impl Property for SubMarginYOffset {
    type Value = i64;

    const NAME: &CStr = c"sub-margin-y-offset";
}

impl GetProperty for SubMarginYOffset {}

pub enum SubAlignX {
  // left
  Left,
  // center
  Center,
  // right
  Right,
}

impl Property for SubAlignX {
  type Value = Self;

    const NAME: &CStr = c"sub-align-x";
}

impl GetProperty for SubAlignX {}

pub enum SubAlignY {
  // top
  Top,
  // center
  Center,
  // bottom
  Bottom,
}

impl Property for SubAlignY {
  type Value = Self;

    const NAME: &CStr = c"sub-align-y";
}

impl GetProperty for SubAlignY {}

pub struct SubBlur;

impl Property for SubBlur {
    type Value = f32;

    const NAME: &CStr = c"sub-blur";
}

impl GetProperty for SubBlur {}

pub struct SubBold;

impl Property for SubBold {
    type Value = bool;

    const NAME: &CStr = c"sub-bold";
}

impl GetProperty for SubBold {}

pub struct SubItalic;

impl Property for SubItalic {
    type Value = bool;

    const NAME: &CStr = c"sub-italic";
}

impl GetProperty for SubItalic {}

pub enum SubJustify {
  // auto
  Auto,
  // left
  Left,
  // center
  Center,
  // right
  Right,
}

impl Property for SubJustify {
  type Value = Self;

    const NAME: &CStr = c"sub-justify";
}

impl GetProperty for SubJustify {}

pub enum SubFontProvider {
  // auto
  Auto,
  // none
  None,
  // fontconfig
  Fontconfig,
}

impl Property for SubFontProvider {
  type Value = Self;

    const NAME: &CStr = c"sub-font-provider";
}

impl GetProperty for SubFontProvider {}

pub struct SubFontsDir;

impl Property for SubFontsDir {
    type Value = CString;

    const NAME: &CStr = c"sub-fonts-dir";
}

impl GetProperty for SubFontsDir {}

pub struct SubDelay;

impl Property for SubDelay {
    type Value = f64;

    const NAME: &CStr = c"sub-delay";
}

impl GetProperty for SubDelay {}

pub struct SecondarySubDelay;

impl Property for SecondarySubDelay {
    type Value = f64;

    const NAME: &CStr = c"secondary-sub-delay";
}

impl GetProperty for SecondarySubDelay {}

pub struct SubPos;

impl Property for SubPos {
    type Value = f32;

    const NAME: &CStr = c"sub-pos";
}

impl GetProperty for SubPos {}

pub struct SecondarySubPos;

impl Property for SecondarySubPos {
    type Value = f32;

    const NAME: &CStr = c"secondary-sub-pos";
}

impl GetProperty for SecondarySubPos {}

pub struct SubScale;

impl Property for SubScale {
    type Value = f32;

    const NAME: &CStr = c"sub-scale";
}

impl GetProperty for SubScale {}

pub struct SecondarySubScale;

impl Property for SecondarySubScale {
    type Value = f32;

    const NAME: &CStr = c"secondary-sub-scale";
}

impl GetProperty for SecondarySubScale {}

pub struct SubVisibility;

impl Property for SubVisibility {
    type Value = bool;

    const NAME: &CStr = c"sub-visibility";
}

impl GetProperty for SubVisibility {}

pub struct SecondarySubVisibility;

impl Property for SecondarySubVisibility {
    type Value = bool;

    const NAME: &CStr = c"secondary-sub-visibility";
}

impl GetProperty for SecondarySubVisibility {}

pub enum SubAssOverride {
  // no
  No,
  // yes
  Yes,
  // scale
  Scale,
  // force
  Force,
  // strip
  Strip,
}

impl Property for SubAssOverride {
  type Value = Self;

    const NAME: &CStr = c"sub-ass-override";
}

impl GetProperty for SubAssOverride {}

pub enum SecondarySubAssOverride {
  // no
  No,
  // yes
  Yes,
  // scale
  Scale,
  // force
  Force,
  // strip
  Strip,
}

impl Property for SecondarySubAssOverride {
  type Value = Self;

    const NAME: &CStr = c"secondary-sub-ass-override";
}

impl GetProperty for SecondarySubAssOverride {}

pub struct SubFilterSdh;

impl Property for SubFilterSdh {
    type Value = bool;

    const NAME: &CStr = c"sub-filter-sdh";
}

impl GetProperty for SubFilterSdh {}

pub struct SubFilterSdhHarder;

impl Property for SubFilterSdhHarder {
    type Value = bool;

    const NAME: &CStr = c"sub-filter-sdh-harder";
}

impl GetProperty for SubFilterSdhHarder {}

pub struct SubFilterSdhEnclosures;

impl Property for SubFilterSdhEnclosures {
    // type: String list
    // default_value: Some(Array([String("()"), String("[]"), String("（）")]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"sub-filter-sdh-enclosures";
}

impl GetProperty for SubFilterSdhEnclosures {}

pub struct SubFilterRegexEnable;

impl Property for SubFilterRegexEnable {
    type Value = bool;

    const NAME: &CStr = c"sub-filter-regex-enable";
}

impl GetProperty for SubFilterRegexEnable {}

pub struct SubFilterRegexPlain;

impl Property for SubFilterRegexPlain {
    type Value = bool;

    const NAME: &CStr = c"sub-filter-regex-plain";
}

impl GetProperty for SubFilterRegexPlain {}

pub struct SubFilterRegex;

impl Property for SubFilterRegex {
    // type: String list
    // default_value: Some(Array([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"sub-filter-regex";
}

impl GetProperty for SubFilterRegex {}

pub struct SubFilterJsre;

impl Property for SubFilterJsre {
    // type: String list
    // default_value: Some(Array([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"sub-filter-jsre";
}

impl GetProperty for SubFilterJsre {}

pub struct SubFilterRegexWarn;

impl Property for SubFilterRegexWarn {
    type Value = bool;

    const NAME: &CStr = c"sub-filter-regex-warn";
}

impl GetProperty for SubFilterRegexWarn {}

pub struct OsdScale;

impl Property for OsdScale {
    type Value = f32;

    const NAME: &CStr = c"osd-scale";
}

impl GetProperty for OsdScale {}

pub struct OsdScaleByWindow;

impl Property for OsdScaleByWindow {
    type Value = bool;

    const NAME: &CStr = c"osd-scale-by-window";
}

impl GetProperty for OsdScaleByWindow {}

pub struct OsdSelectedColor;

impl Property for OsdSelectedColor {
    type Value = Color;

    const NAME: &CStr = c"osd-selected-color";
}

impl GetProperty for OsdSelectedColor {}

pub struct OsdSelectedOutlineColor;

impl Property for OsdSelectedOutlineColor {
    type Value = Color;

    const NAME: &CStr = c"osd-selected-outline-color";
}

impl GetProperty for OsdSelectedOutlineColor {}

pub struct ForceRgbaOsdRendering;

impl Property for ForceRgbaOsdRendering {
    type Value = bool;

    const NAME: &CStr = c"force-rgba-osd-rendering";
}

impl GetProperty for ForceRgbaOsdRendering {}

pub struct OsdPruneDelay;

impl Property for OsdPruneDelay {
    type Value = f64;

    const NAME: &CStr = c"osd-prune-delay";
}

impl GetProperty for OsdPruneDelay {}

pub struct OsdGlyphLimit;

impl Property for OsdGlyphLimit {
    type Value = i64;

    const NAME: &CStr = c"osd-glyph-limit";
}

impl GetProperty for OsdGlyphLimit {}

pub struct OsdBitmapMaxSize;

impl Property for OsdBitmapMaxSize {
    type Value = i64;

    const NAME: &CStr = c"osd-bitmap-max-size";
}

impl GetProperty for OsdBitmapMaxSize {}

pub enum OsdShaper {
  // simple
  Simple,
  // complex
  Complex,
}

impl Property for OsdShaper {
  type Value = Self;

    const NAME: &CStr = c"osd-shaper";
}

impl GetProperty for OsdShaper {}

pub struct OsdFont;

impl Property for OsdFont {
    type Value = CString;

    const NAME: &CStr = c"osd-font";
}

impl GetProperty for OsdFont {}

pub struct OsdFontSize;

impl Property for OsdFontSize {
    type Value = f32;

    const NAME: &CStr = c"osd-font-size";
}

impl GetProperty for OsdFontSize {}

pub struct OsdColor;

impl Property for OsdColor {
    type Value = Color;

    const NAME: &CStr = c"osd-color";
}

impl GetProperty for OsdColor {}

pub struct OsdOutlineColor;

impl Property for OsdOutlineColor {
    type Value = Color;

    const NAME: &CStr = c"osd-outline-color";
}

impl GetProperty for OsdOutlineColor {}

pub struct OsdBackColor;

impl Property for OsdBackColor {
    type Value = Color;

    const NAME: &CStr = c"osd-back-color";
}

impl GetProperty for OsdBackColor {}

pub struct OsdOutlineSize;

impl Property for OsdOutlineSize {
    type Value = f32;

    const NAME: &CStr = c"osd-outline-size";
}

impl GetProperty for OsdOutlineSize {}

pub enum OsdBorderStyle {
  // outline-and-shadow
  OutlineAndShadow,
  // opaque-box
  OpaqueBox,
  // background-box
  BackgroundBox,
}

impl Property for OsdBorderStyle {
  type Value = Self;

    const NAME: &CStr = c"osd-border-style";
}

impl GetProperty for OsdBorderStyle {}

pub struct OsdShadowOffset;

impl Property for OsdShadowOffset {
    type Value = f32;

    const NAME: &CStr = c"osd-shadow-offset";
}

impl GetProperty for OsdShadowOffset {}

pub struct OsdSpacing;

impl Property for OsdSpacing {
    type Value = f32;

    const NAME: &CStr = c"osd-spacing";
}

impl GetProperty for OsdSpacing {}

pub struct OsdMarginX;

impl Property for OsdMarginX {
    type Value = i64;

    const NAME: &CStr = c"osd-margin-x";
}

impl GetProperty for OsdMarginX {}

pub struct OsdMarginY;

impl Property for OsdMarginY {
    type Value = i64;

    const NAME: &CStr = c"osd-margin-y";
}

impl GetProperty for OsdMarginY {}

pub struct OsdMarginYOffset;

impl Property for OsdMarginYOffset {
    type Value = i64;

    const NAME: &CStr = c"osd-margin-y-offset";
}

impl GetProperty for OsdMarginYOffset {}

pub enum OsdAlignX {
  // left
  Left,
  // center
  Center,
  // right
  Right,
}

impl Property for OsdAlignX {
  type Value = Self;

    const NAME: &CStr = c"osd-align-x";
}

impl GetProperty for OsdAlignX {}

pub enum OsdAlignY {
  // top
  Top,
  // center
  Center,
  // bottom
  Bottom,
}

impl Property for OsdAlignY {
  type Value = Self;

    const NAME: &CStr = c"osd-align-y";
}

impl GetProperty for OsdAlignY {}

pub struct OsdBlur;

impl Property for OsdBlur {
    type Value = f32;

    const NAME: &CStr = c"osd-blur";
}

impl GetProperty for OsdBlur {}

pub struct OsdBold;

impl Property for OsdBold {
    type Value = bool;

    const NAME: &CStr = c"osd-bold";
}

impl GetProperty for OsdBold {}

pub struct OsdItalic;

impl Property for OsdItalic {
    type Value = bool;

    const NAME: &CStr = c"osd-italic";
}

impl GetProperty for OsdItalic {}

pub enum OsdJustify {
  // auto
  Auto,
  // left
  Left,
  // center
  Center,
  // right
  Right,
}

impl Property for OsdJustify {
  type Value = Self;

    const NAME: &CStr = c"osd-justify";
}

impl GetProperty for OsdJustify {}

pub enum OsdFontProvider {
  // auto
  Auto,
  // none
  None,
  // fontconfig
  Fontconfig,
}

impl Property for OsdFontProvider {
  type Value = Self;

    const NAME: &CStr = c"osd-font-provider";
}

impl GetProperty for OsdFontProvider {}

pub struct OsdFontsDir;

impl Property for OsdFontsDir {
    type Value = CString;

    const NAME: &CStr = c"osd-fonts-dir";
}

impl GetProperty for OsdFontsDir {}

pub struct OsdBarAlignX;

impl Property for OsdBarAlignX {
    type Value = f32;

    const NAME: &CStr = c"osd-bar-align-x";
}

impl GetProperty for OsdBarAlignX {}

pub struct OsdBarAlignY;

impl Property for OsdBarAlignY {
    type Value = f32;

    const NAME: &CStr = c"osd-bar-align-y";
}

impl GetProperty for OsdBarAlignY {}

pub struct OsdBarW;

impl Property for OsdBarW {
    type Value = f32;

    const NAME: &CStr = c"osd-bar-w";
}

impl GetProperty for OsdBarW {}

pub struct OsdBarH;

impl Property for OsdBarH {
    type Value = f32;

    const NAME: &CStr = c"osd-bar-h";
}

impl GetProperty for OsdBarH {}

pub struct OsdBarOutlineSize;

impl Property for OsdBarOutlineSize {
    type Value = f32;

    const NAME: &CStr = c"osd-bar-outline-size";
}

impl GetProperty for OsdBarOutlineSize {}

pub struct OsdBarMarkerScale;

impl Property for OsdBarMarkerScale {
    type Value = f32;

    const NAME: &CStr = c"osd-bar-marker-scale";
}

impl GetProperty for OsdBarMarkerScale {}

pub struct OsdBarMarkerMinSize;

impl Property for OsdBarMarkerMinSize {
    type Value = f32;

    const NAME: &CStr = c"osd-bar-marker-min-size";
}

impl GetProperty for OsdBarMarkerMinSize {}

pub enum OsdBarMarkerStyle {
  // none
  None,
  // triangle
  Triangle,
  // line
  Line,
}

impl Property for OsdBarMarkerStyle {
  type Value = Self;

    const NAME: &CStr = c"osd-bar-marker-style";
}

impl GetProperty for OsdBarMarkerStyle {}

pub struct Ao;

impl Property for Ao {
    // type: Object settings list
    // default_value: Some(Array([]))
    // choices: Some(["pipewire", "pulse", "alsa", "openal", "null", "pcm", "lavc"])
    type Value = ();

    const NAME: &CStr = c"ao";
}

impl GetProperty for Ao {}

pub struct AudioDevice;

impl Property for AudioDevice {
    type Value = CString;

    const NAME: &CStr = c"audio-device";
}

impl GetProperty for AudioDevice {}

pub struct AudioClientName;

impl Property for AudioClientName {
    type Value = CString;

    const NAME: &CStr = c"audio-client-name";
}

impl GetProperty for AudioClientName {}

pub struct AudioBuffer;

impl Property for AudioBuffer {
    type Value = f64;

    const NAME: &CStr = c"audio-buffer";
}

impl GetProperty for AudioBuffer {}

pub struct AudioSetMediaRole;

impl Property for AudioSetMediaRole {
    type Value = bool;

    const NAME: &CStr = c"audio-set-media-role";
}

impl GetProperty for AudioSetMediaRole {}

pub enum PipewireBuffer {
  // native
  Native,
}

impl Property for PipewireBuffer {
  type Value = Self;

    const NAME: &CStr = c"pipewire-buffer";
}

impl GetProperty for PipewireBuffer {}

pub struct PipewireRemote;

impl Property for PipewireRemote {
    type Value = CString;

    const NAME: &CStr = c"pipewire-remote";
}

impl GetProperty for PipewireRemote {}

pub enum PipewireVolumeMode {
  // channel
  Channel,
  // global
  Global,
}

impl Property for PipewireVolumeMode {
  type Value = Self;

    const NAME: &CStr = c"pipewire-volume-mode";
}

impl GetProperty for PipewireVolumeMode {}

pub struct PulseHost;

impl Property for PulseHost {
    type Value = CString;

    const NAME: &CStr = c"pulse-host";
}

impl GetProperty for PulseHost {}

pub enum PulseBuffer {
  // native
  Native,
}

impl Property for PulseBuffer {
  type Value = Self;

    const NAME: &CStr = c"pulse-buffer";
}

impl GetProperty for PulseBuffer {}

pub struct PulseLatencyHacks;

impl Property for PulseLatencyHacks {
    type Value = bool;

    const NAME: &CStr = c"pulse-latency-hacks";
}

impl GetProperty for PulseLatencyHacks {}

pub struct PulseAllowSuspended;

impl Property for PulseAllowSuspended {
    type Value = bool;

    const NAME: &CStr = c"pulse-allow-suspended";
}

impl GetProperty for PulseAllowSuspended {}

pub struct AlsaResample;

impl Property for AlsaResample {
    type Value = bool;

    const NAME: &CStr = c"alsa-resample";
}

impl GetProperty for AlsaResample {}

pub struct AlsaMixerDevice;

impl Property for AlsaMixerDevice {
    type Value = CString;

    const NAME: &CStr = c"alsa-mixer-device";
}

impl GetProperty for AlsaMixerDevice {}

pub struct AlsaMixerName;

impl Property for AlsaMixerName {
    type Value = CString;

    const NAME: &CStr = c"alsa-mixer-name";
}

impl GetProperty for AlsaMixerName {}

pub struct AlsaMixerIndex;

impl Property for AlsaMixerIndex {
    type Value = i64;

    const NAME: &CStr = c"alsa-mixer-index";
}

impl GetProperty for AlsaMixerIndex {}

pub struct AlsaNonInterleaved;

impl Property for AlsaNonInterleaved {
    type Value = bool;

    const NAME: &CStr = c"alsa-non-interleaved";
}

impl GetProperty for AlsaNonInterleaved {}

pub struct AlsaIgnoreChmap;

impl Property for AlsaIgnoreChmap {
    type Value = bool;

    const NAME: &CStr = c"alsa-ignore-chmap";
}

impl GetProperty for AlsaIgnoreChmap {}

pub struct AlsaBufferTime;

impl Property for AlsaBufferTime {
    type Value = i64;

    const NAME: &CStr = c"alsa-buffer-time";
}

impl GetProperty for AlsaBufferTime {}

pub struct AlsaPeriods;

impl Property for AlsaPeriods {
    type Value = i64;

    const NAME: &CStr = c"alsa-periods";
}

impl GetProperty for AlsaPeriods {}

pub struct OpenalNumBuffers;

impl Property for OpenalNumBuffers {
    type Value = i64;

    const NAME: &CStr = c"openal-num-buffers";
}

impl GetProperty for OpenalNumBuffers {}

pub struct OpenalNumSamples;

impl Property for OpenalNumSamples {
    type Value = i64;

    const NAME: &CStr = c"openal-num-samples";
}

impl GetProperty for OpenalNumSamples {}

pub struct OpenalDirectChannels;

impl Property for OpenalDirectChannels {
    type Value = bool;

    const NAME: &CStr = c"openal-direct-channels";
}

impl GetProperty for OpenalDirectChannels {}

pub struct AoNullUntimed;

impl Property for AoNullUntimed {
    type Value = bool;

    const NAME: &CStr = c"ao-null-untimed";
}

impl GetProperty for AoNullUntimed {}

pub struct AoNullBuffer;

impl Property for AoNullBuffer {
    type Value = f32;

    const NAME: &CStr = c"ao-null-buffer";
}

impl GetProperty for AoNullBuffer {}

pub struct AoNullOutburst;

impl Property for AoNullOutburst {
    type Value = i64;

    const NAME: &CStr = c"ao-null-outburst";
}

impl GetProperty for AoNullOutburst {}

pub struct AoNullSpeed;

impl Property for AoNullSpeed {
    type Value = f32;

    const NAME: &CStr = c"ao-null-speed";
}

impl GetProperty for AoNullSpeed {}

pub struct AoNullLatency;

impl Property for AoNullLatency {
    type Value = f32;

    const NAME: &CStr = c"ao-null-latency";
}

impl GetProperty for AoNullLatency {}

pub struct AoNullBrokenEof;

impl Property for AoNullBrokenEof {
    type Value = bool;

    const NAME: &CStr = c"ao-null-broken-eof";
}

impl GetProperty for AoNullBrokenEof {}

pub struct AoNullBrokenDelay;

impl Property for AoNullBrokenDelay {
    type Value = bool;

    const NAME: &CStr = c"ao-null-broken-delay";
}

impl GetProperty for AoNullBrokenDelay {}

pub struct AoNullChannelLayouts;

impl Property for AoNullChannelLayouts {
    // type: Audio channels or channel map
    // default_value: Some(String(""))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"ao-null-channel-layouts";
}

impl GetProperty for AoNullChannelLayouts {}

pub struct AoNullFormat;

impl Property for AoNullFormat {
    // type: Audio format
    // default_value: Some(String("no"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"ao-null-format";
}

impl GetProperty for AoNullFormat {}

pub struct AoPcmFile;

impl Property for AoPcmFile {
    type Value = CString;

    const NAME: &CStr = c"ao-pcm-file";
}

impl GetProperty for AoPcmFile {}

pub struct AoPcmWaveheader;

impl Property for AoPcmWaveheader {
    type Value = bool;

    const NAME: &CStr = c"ao-pcm-waveheader";
}

impl GetProperty for AoPcmWaveheader {}

pub struct AoPcmAppend;

impl Property for AoPcmAppend {
    type Value = bool;

    const NAME: &CStr = c"ao-pcm-append";
}

impl GetProperty for AoPcmAppend {}

pub struct Brightness;

impl Property for Brightness {
    type Value = f32;

    const NAME: &CStr = c"brightness";
}

impl GetProperty for Brightness {}

pub struct Saturation;

impl Property for Saturation {
    type Value = f32;

    const NAME: &CStr = c"saturation";
}

impl GetProperty for Saturation {}

pub struct Contrast;

impl Property for Contrast {
    type Value = f32;

    const NAME: &CStr = c"contrast";
}

impl GetProperty for Contrast {}

pub struct Hue;

impl Property for Hue {
    type Value = f32;

    const NAME: &CStr = c"hue";
}

impl GetProperty for Hue {}

pub struct Gamma;

impl Property for Gamma {
    type Value = f32;

    const NAME: &CStr = c"gamma";
}

impl GetProperty for Gamma {}

pub enum VideoOutputLevels {
  // auto
  Auto,
  // limited
  Limited,
  // full
  Full,
}

impl Property for VideoOutputLevels {
  type Value = Self;

    const NAME: &CStr = c"video-output-levels";
}

impl GetProperty for VideoOutputLevels {}

pub enum ScreenshotFormat {
  // jpg
  Jpg,
  // png
  Png,
  // webp
  Webp,
  // jxl
  Jxl,
  // avif
  Avif,
}

impl Property for ScreenshotFormat {
  type Value = Self;

    const NAME: &CStr = c"screenshot-format";
}

impl GetProperty for ScreenshotFormat {}

pub struct ScreenshotJpegQuality;

impl Property for ScreenshotJpegQuality {
    type Value = i64;

    const NAME: &CStr = c"screenshot-jpeg-quality";
}

impl GetProperty for ScreenshotJpegQuality {}

pub struct ScreenshotJpegSourceChroma;

impl Property for ScreenshotJpegSourceChroma {
    type Value = bool;

    const NAME: &CStr = c"screenshot-jpeg-source-chroma";
}

impl GetProperty for ScreenshotJpegSourceChroma {}

pub struct ScreenshotPngCompression;

impl Property for ScreenshotPngCompression {
    type Value = i64;

    const NAME: &CStr = c"screenshot-png-compression";
}

impl GetProperty for ScreenshotPngCompression {}

pub struct ScreenshotPngFilter;

impl Property for ScreenshotPngFilter {
    type Value = i64;

    const NAME: &CStr = c"screenshot-png-filter";
}

impl GetProperty for ScreenshotPngFilter {}

pub struct ScreenshotWebpLossless;

impl Property for ScreenshotWebpLossless {
    type Value = bool;

    const NAME: &CStr = c"screenshot-webp-lossless";
}

impl GetProperty for ScreenshotWebpLossless {}

pub struct ScreenshotWebpQuality;

impl Property for ScreenshotWebpQuality {
    type Value = i64;

    const NAME: &CStr = c"screenshot-webp-quality";
}

impl GetProperty for ScreenshotWebpQuality {}

pub struct ScreenshotWebpCompression;

impl Property for ScreenshotWebpCompression {
    type Value = i64;

    const NAME: &CStr = c"screenshot-webp-compression";
}

impl GetProperty for ScreenshotWebpCompression {}

pub struct ScreenshotJxlDistance;

impl Property for ScreenshotJxlDistance {
    type Value = f64;

    const NAME: &CStr = c"screenshot-jxl-distance";
}

impl GetProperty for ScreenshotJxlDistance {}

pub struct ScreenshotJxlEffort;

impl Property for ScreenshotJxlEffort {
    type Value = i64;

    const NAME: &CStr = c"screenshot-jxl-effort";
}

impl GetProperty for ScreenshotJxlEffort {}

pub struct ScreenshotAvifEncoder;

impl Property for ScreenshotAvifEncoder {
    type Value = CString;

    const NAME: &CStr = c"screenshot-avif-encoder";
}

impl GetProperty for ScreenshotAvifEncoder {}

pub struct ScreenshotAvifOpts;

impl Property for ScreenshotAvifOpts {
    // type: Key/value list
    // default_value: Some(Map([("usage", String("allintra")), ("crf", String("0")), ("cpu-used", String("8"))]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"screenshot-avif-opts";
}

impl GetProperty for ScreenshotAvifOpts {}

pub struct ScreenshotAvifPixfmt;

impl Property for ScreenshotAvifPixfmt {
    type Value = CString;

    const NAME: &CStr = c"screenshot-avif-pixfmt";
}

impl GetProperty for ScreenshotAvifPixfmt {}

pub struct ScreenshotHighBitDepth;

impl Property for ScreenshotHighBitDepth {
    type Value = bool;

    const NAME: &CStr = c"screenshot-high-bit-depth";
}

impl GetProperty for ScreenshotHighBitDepth {}

pub struct ScreenshotTagColorspace;

impl Property for ScreenshotTagColorspace {
    type Value = bool;

    const NAME: &CStr = c"screenshot-tag-colorspace";
}

impl GetProperty for ScreenshotTagColorspace {}

pub struct AudioResampleFilterSize;

impl Property for AudioResampleFilterSize {
    type Value = i64;

    const NAME: &CStr = c"audio-resample-filter-size";
}

impl GetProperty for AudioResampleFilterSize {}

pub struct AudioResamplePhaseShift;

impl Property for AudioResamplePhaseShift {
    type Value = i64;

    const NAME: &CStr = c"audio-resample-phase-shift";
}

impl GetProperty for AudioResamplePhaseShift {}

pub struct AudioResampleLinear;

impl Property for AudioResampleLinear {
    type Value = bool;

    const NAME: &CStr = c"audio-resample-linear";
}

impl GetProperty for AudioResampleLinear {}

pub struct AudioResampleCutoff;

impl Property for AudioResampleCutoff {
    type Value = f64;

    const NAME: &CStr = c"audio-resample-cutoff";
}

impl GetProperty for AudioResampleCutoff {}

pub struct AudioNormalizeDownmix;

impl Property for AudioNormalizeDownmix {
    type Value = bool;

    const NAME: &CStr = c"audio-normalize-downmix";
}

impl GetProperty for AudioNormalizeDownmix {}

pub struct AudioResampleMaxOutputSize;

impl Property for AudioResampleMaxOutputSize {
    type Value = f64;

    const NAME: &CStr = c"audio-resample-max-output-size";
}

impl GetProperty for AudioResampleMaxOutputSize {}

pub struct AudioSwresampleO;

impl Property for AudioSwresampleO {
    // type: Key/value list
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"audio-swresample-o";
}

impl GetProperty for AudioSwresampleO {}

pub struct InputConf;

impl Property for InputConf {
    type Value = CString;

    const NAME: &CStr = c"input-conf";
}

impl GetProperty for InputConf {}

pub struct InputArDelay;

impl Property for InputArDelay {
    type Value = i64;

    const NAME: &CStr = c"input-ar-delay";
}

impl GetProperty for InputArDelay {}

pub struct InputArRate;

impl Property for InputArRate {
    type Value = i64;

    const NAME: &CStr = c"input-ar-rate";
}

impl GetProperty for InputArRate {}

pub struct InputDefaultBindings;

impl Property for InputDefaultBindings {
    type Value = bool;

    const NAME: &CStr = c"input-default-bindings";
}

impl GetProperty for InputDefaultBindings {}

pub struct InputBuiltinBindings;

impl Property for InputBuiltinBindings {
    type Value = bool;

    const NAME: &CStr = c"input-builtin-bindings";
}

impl GetProperty for InputBuiltinBindings {}

pub struct InputBuiltinDragging;

impl Property for InputBuiltinDragging {
    type Value = bool;

    const NAME: &CStr = c"input-builtin-dragging";
}

impl GetProperty for InputBuiltinDragging {}

pub struct InputTest;

impl Property for InputTest {
    type Value = bool;

    const NAME: &CStr = c"input-test";
}

impl GetProperty for InputTest {}

pub struct InputDoubleclickTime;

impl Property for InputDoubleclickTime {
    type Value = i64;

    const NAME: &CStr = c"input-doubleclick-time";
}

impl GetProperty for InputDoubleclickTime {}

pub struct InputRightAltGr;

impl Property for InputRightAltGr {
    type Value = bool;

    const NAME: &CStr = c"input-right-alt-gr";
}

impl GetProperty for InputRightAltGr {}

pub struct InputKeyFifoSize;

impl Property for InputKeyFifoSize {
    type Value = i64;

    const NAME: &CStr = c"input-key-fifo-size";
}

impl GetProperty for InputKeyFifoSize {}

pub struct InputCursor;

impl Property for InputCursor {
    type Value = bool;

    const NAME: &CStr = c"input-cursor";
}

impl GetProperty for InputCursor {}

pub struct InputVoKeyboard;

impl Property for InputVoKeyboard {
    type Value = bool;

    const NAME: &CStr = c"input-vo-keyboard";
}

impl GetProperty for InputVoKeyboard {}

pub struct InputMediaKeys;

impl Property for InputMediaKeys {
    type Value = bool;

    const NAME: &CStr = c"input-media-keys";
}

impl GetProperty for InputMediaKeys {}

pub struct InputPreprocessWheel;

impl Property for InputPreprocessWheel {
    type Value = bool;

    const NAME: &CStr = c"input-preprocess-wheel";
}

impl GetProperty for InputPreprocessWheel {}

pub struct InputTouchEmulateMouse;

impl Property for InputTouchEmulateMouse {
    type Value = bool;

    const NAME: &CStr = c"input-touch-emulate-mouse";
}

impl GetProperty for InputTouchEmulateMouse {}

pub struct InputTabletEmulateMouse;

impl Property for InputTabletEmulateMouse {
    type Value = bool;

    const NAME: &CStr = c"input-tablet-emulate-mouse";
}

impl GetProperty for InputTabletEmulateMouse {}

pub struct InputDraggingDeadzone;

impl Property for InputDraggingDeadzone {
    type Value = i64;

    const NAME: &CStr = c"input-dragging-deadzone";
}

impl GetProperty for InputDraggingDeadzone {}

pub struct WindowDragging;

impl Property for WindowDragging {
    type Value = bool;

    const NAME: &CStr = c"window-dragging";
}

impl GetProperty for WindowDragging {}

pub struct ClipboardMonitor;

impl Property for ClipboardMonitor {
    type Value = bool;

    const NAME: &CStr = c"clipboard-monitor";
}

impl GetProperty for ClipboardMonitor {}

pub struct ClipboardXwayland;

impl Property for ClipboardXwayland {
    type Value = bool;

    const NAME: &CStr = c"clipboard-xwayland";
}

impl GetProperty for ClipboardXwayland {}

pub struct ClipboardBackends;

impl Property for ClipboardBackends {
    // type: Object settings list
    // default_value: Some(Array([Map([("name", String("win32")), ("enabled", Flag(true)), ("params", Map([]))]), Map([("name", String("mac")), ("enabled", Flag(true)), ("params", Map([]))]), Map([("name", String("wayland")), ("enabled", Flag(true)), ("params", Map([]))]), Map([("name", String("x11")), ("enabled", Flag(true)), ("params", Map([]))]), Map([("name", String("vo")), ("enabled", Flag(true)), ("params", Map([]))])]))
    // choices: Some(["wayland", "x11", "vo"])
    type Value = ();

    const NAME: &CStr = c"clipboard-backends";
}

impl GetProperty for ClipboardBackends {}

pub struct CurlEnabled;

impl Property for CurlEnabled {
    type Value = bool;

    const NAME: &CStr = c"curl-enabled";
}

impl GetProperty for CurlEnabled {}

pub enum CurlHttpVersion {
  // auto
  Auto,
  // 1.0
  V1_0,
  // 1.1
  V1_1,
  // 2
  V2,
  // 2tls
  V2Tls,
  // 2-prior-knowledge
  V2PriorKnowledge,
  // 3
  V3,
  // 3only
  V3Only,
}

impl Property for CurlHttpVersion {
  type Value = Self;

    const NAME: &CStr = c"curl-http-version";
}

impl GetProperty for CurlHttpVersion {}

pub struct CurlMaxRedirects;

impl Property for CurlMaxRedirects {
    type Value = i64;

    const NAME: &CStr = c"curl-max-redirects";
}

impl GetProperty for CurlMaxRedirects {}

pub struct CurlMaxRetries;

impl Property for CurlMaxRetries {
    type Value = i64;

    const NAME: &CStr = c"curl-max-retries";
}

impl GetProperty for CurlMaxRetries {}

pub struct CurlConnectTimeout;

impl Property for CurlConnectTimeout {
    type Value = f64;

    const NAME: &CStr = c"curl-connect-timeout";
}

impl GetProperty for CurlConnectTimeout {}

pub struct CurlBufferSize;

impl Property for CurlBufferSize {
    type Value = u32;

    const NAME: &CStr = c"curl-buffer-size";
}

impl GetProperty for CurlBufferSize {}

pub struct CurlMaxRequestSize;

impl Property for CurlMaxRequestSize {
    type Value = u32;

    const NAME: &CStr = c"curl-max-request-size";
}

impl GetProperty for CurlMaxRequestSize {}

pub struct Vo;

impl Property for Vo {
    // type: Object settings list
    // default_value: Some(Array([]))
    // choices: Some(["gpu-next", "gpu", "vdpau", "dmabuf-wayland", "wlshm", "vaapi", "x11", "libmpv", "null", "image", "tct", "caca", "drm", "kitty", "lavc"])
    type Value = ();

    const NAME: &CStr = c"vo";
}

impl GetProperty for Vo {}

pub struct TaskbarProgress;

impl Property for TaskbarProgress {
    type Value = bool;

    const NAME: &CStr = c"taskbar-progress";
}

impl GetProperty for TaskbarProgress {}

pub enum DragAndDrop {
  // no
  No,
  // auto
  Auto,
  // replace
  Replace,
  // append
  Append,
  // insert-next
  InsertNext,
}

impl Property for DragAndDrop {
  type Value = Self;

    const NAME: &CStr = c"drag-and-drop";
}

impl GetProperty for DragAndDrop {}

pub struct SnapWindow;

impl Property for SnapWindow {
    type Value = bool;

    const NAME: &CStr = c"snap-window";
}

impl GetProperty for SnapWindow {}

pub struct Ontop;

impl Property for Ontop {
    type Value = bool;

    const NAME: &CStr = c"ontop";
}

impl GetProperty for Ontop {}

pub enum OntopLevel {
  // window
  Window,
  // system
  System,
  // desktop
  Desktop,
}

impl Property for OntopLevel {
  type Value = Self;

    const NAME: &CStr = c"ontop-level";
}

impl GetProperty for OntopLevel {}

pub struct Border;

impl Property for Border {
    type Value = bool;

    const NAME: &CStr = c"border";
}

impl GetProperty for Border {}

pub struct TitleBar;

impl Property for TitleBar {
    type Value = bool;

    const NAME: &CStr = c"title-bar";
}

impl GetProperty for TitleBar {}

pub struct OnAllWorkspaces;

impl Property for OnAllWorkspaces {
    type Value = bool;

    const NAME: &CStr = c"on-all-workspaces";
}

impl GetProperty for OnAllWorkspaces {}

pub struct Geometry;

impl Property for Geometry {
    // type: Window geometry
    // default_value: Some(String(""))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"geometry";
}

impl GetProperty for Geometry {}

pub struct Autofit;

impl Property for Autofit {
    // type: Window size
    // default_value: Some(String(""))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"autofit";
}

impl GetProperty for Autofit {}

pub struct AutofitLarger;

impl Property for AutofitLarger {
    // type: Window size
    // default_value: Some(String(""))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"autofit-larger";
}

impl GetProperty for AutofitLarger {}

pub struct AutofitSmaller;

impl Property for AutofitSmaller {
    // type: Window size
    // default_value: Some(String(""))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"autofit-smaller";
}

impl GetProperty for AutofitSmaller {}

pub struct AutoWindowResize;

impl Property for AutoWindowResize {
    type Value = bool;

    const NAME: &CStr = c"auto-window-resize";
}

impl GetProperty for AutoWindowResize {}

pub struct WindowScale;

impl Property for WindowScale {
    type Value = f64;

    const NAME: &CStr = c"window-scale";
}

impl GetProperty for WindowScale {}

pub struct WindowMinimized;

impl Property for WindowMinimized {
    type Value = bool;

    const NAME: &CStr = c"window-minimized";
}

impl GetProperty for WindowMinimized {}

pub struct WindowMaximized;

impl Property for WindowMaximized {
    type Value = bool;

    const NAME: &CStr = c"window-maximized";
}

impl GetProperty for WindowMaximized {}

pub enum FocusOn {
  // never
  Never,
  // open
  Open,
  // all
  All,
}

impl Property for FocusOn {
  type Value = Self;

    const NAME: &CStr = c"focus-on";
}

impl GetProperty for FocusOn {}

pub struct ForceRender;

impl Property for ForceRender {
    type Value = bool;

    const NAME: &CStr = c"force-render";
}

impl GetProperty for ForceRender {}

pub struct ForceWindowPosition;

impl Property for ForceWindowPosition {
    type Value = bool;

    const NAME: &CStr = c"force-window-position";
}

impl GetProperty for ForceWindowPosition {}

pub struct X11Name;

impl Property for X11Name {
    type Value = CString;

    const NAME: &CStr = c"x11-name";
}

impl GetProperty for X11Name {}

pub struct WaylandAppId;

impl Property for WaylandAppId {
    type Value = CString;

    const NAME: &CStr = c"wayland-app-id";
}

impl GetProperty for WaylandAppId {}

pub struct Monitoraspect;

impl Property for Monitoraspect {
    type Value = f32;

    const NAME: &CStr = c"monitoraspect";
}

impl GetProperty for Monitoraspect {}

pub struct Monitorpixelaspect;

impl Property for Monitorpixelaspect {
    type Value = f32;

    const NAME: &CStr = c"monitorpixelaspect";
}

impl GetProperty for Monitorpixelaspect {}

pub struct Fullscreen;

impl Property for Fullscreen {
    type Value = bool;

    const NAME: &CStr = c"fullscreen";
}

impl GetProperty for Fullscreen {}

pub struct InputCursorPassthrough;

impl Property for InputCursorPassthrough {
    type Value = bool;

    const NAME: &CStr = c"input-cursor-passthrough";
}

impl GetProperty for InputCursorPassthrough {}

pub struct NativeKeyrepeat;

impl Property for NativeKeyrepeat {
    type Value = bool;

    const NAME: &CStr = c"native-keyrepeat";
}

impl GetProperty for NativeKeyrepeat {}

pub struct InputIme;

impl Property for InputIme {
    type Value = bool;

    const NAME: &CStr = c"input-ime";
}

impl GetProperty for InputIme {}

pub struct Panscan;

impl Property for Panscan {
    type Value = f32;

    const NAME: &CStr = c"panscan";
}

impl GetProperty for Panscan {}

pub struct VideoZoom;

impl Property for VideoZoom {
    type Value = f32;

    const NAME: &CStr = c"video-zoom";
}

impl GetProperty for VideoZoom {}

pub struct VideoPanX;

impl Property for VideoPanX {
    type Value = f32;

    const NAME: &CStr = c"video-pan-x";
}

impl GetProperty for VideoPanX {}

pub struct VideoPanY;

impl Property for VideoPanY {
    type Value = f32;

    const NAME: &CStr = c"video-pan-y";
}

impl GetProperty for VideoPanY {}

pub struct VideoAlignX;

impl Property for VideoAlignX {
    type Value = f32;

    const NAME: &CStr = c"video-align-x";
}

impl GetProperty for VideoAlignX {}

pub struct VideoAlignY;

impl Property for VideoAlignY {
    type Value = f32;

    const NAME: &CStr = c"video-align-y";
}

impl GetProperty for VideoAlignY {}

pub struct VideoScaleX;

impl Property for VideoScaleX {
    type Value = f32;

    const NAME: &CStr = c"video-scale-x";
}

impl GetProperty for VideoScaleX {}

pub struct VideoScaleY;

impl Property for VideoScaleY {
    type Value = f32;

    const NAME: &CStr = c"video-scale-y";
}

impl GetProperty for VideoScaleY {}

pub struct VideoMarginRatioLeft;

impl Property for VideoMarginRatioLeft {
    type Value = f32;

    const NAME: &CStr = c"video-margin-ratio-left";
}

impl GetProperty for VideoMarginRatioLeft {}

pub struct VideoMarginRatioRight;

impl Property for VideoMarginRatioRight {
    type Value = f32;

    const NAME: &CStr = c"video-margin-ratio-right";
}

impl GetProperty for VideoMarginRatioRight {}

pub struct VideoMarginRatioTop;

impl Property for VideoMarginRatioTop {
    type Value = f32;

    const NAME: &CStr = c"video-margin-ratio-top";
}

impl GetProperty for VideoMarginRatioTop {}

pub struct VideoMarginRatioBottom;

impl Property for VideoMarginRatioBottom {
    type Value = f32;

    const NAME: &CStr = c"video-margin-ratio-bottom";
}

impl GetProperty for VideoMarginRatioBottom {}

pub struct VideoCrop;

impl Property for VideoCrop {
    // type: Video rect
    // default_value: Some(String(""))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"video-crop";
}

impl GetProperty for VideoCrop {}

pub enum VideoUnscaled {
  // no
  No,
  // yes
  Yes,
  // downscale-big
  DownscaleBig,
}

impl Property for VideoUnscaled {
  type Value = Self;

    const NAME: &CStr = c"video-unscaled";
}

impl GetProperty for VideoUnscaled {}

pub struct VideoRecenter;

impl Property for VideoRecenter {
    type Value = bool;

    const NAME: &CStr = c"video-recenter";
}

impl GetProperty for VideoRecenter {}

pub struct Wid;

impl Property for Wid {
    type Value = i64;

    const NAME: &CStr = c"wid";
}

impl GetProperty for Wid {}

pub enum Screen {
  // default
  Default,
}

impl Property for Screen {
  type Value = Self;

    const NAME: &CStr = c"screen";
}

impl GetProperty for Screen {}

pub struct ScreenName;

impl Property for ScreenName {
    type Value = CString;

    const NAME: &CStr = c"screen-name";
}

impl GetProperty for ScreenName {}

pub enum FsScreen {
  // all
  All,
  // current
  Current,
}

impl Property for FsScreen {
  type Value = Self;

    const NAME: &CStr = c"fs-screen";
}

impl GetProperty for FsScreen {}

pub struct FsScreenName;

impl Property for FsScreenName {
    type Value = CString;

    const NAME: &CStr = c"fs-screen-name";
}

impl GetProperty for FsScreenName {}

pub struct Keepaspect;

impl Property for Keepaspect {
    type Value = bool;

    const NAME: &CStr = c"keepaspect";
}

impl GetProperty for Keepaspect {}

pub struct KeepaspectWindow;

impl Property for KeepaspectWindow {
    type Value = bool;

    const NAME: &CStr = c"keepaspect-window";
}

impl GetProperty for KeepaspectWindow {}

pub struct HidpiWindowScale;

impl Property for HidpiWindowScale {
    type Value = bool;

    const NAME: &CStr = c"hidpi-window-scale";
}

impl GetProperty for HidpiWindowScale {}

pub struct NativeFs;

impl Property for NativeFs {
    type Value = bool;

    const NAME: &CStr = c"native-fs";
}

impl GetProperty for NativeFs {}

pub struct NativeTouch;

impl Property for NativeTouch {
    type Value = bool;

    const NAME: &CStr = c"native-touch";
}

impl GetProperty for NativeTouch {}

pub struct ShowInTaskbar;

impl Property for ShowInTaskbar {
    type Value = bool;

    const NAME: &CStr = c"show-in-taskbar";
}

impl GetProperty for ShowInTaskbar {}

pub struct DisplayFpsOverride;

impl Property for DisplayFpsOverride {
    type Value = f64;

    const NAME: &CStr = c"display-fps-override";
}

impl GetProperty for DisplayFpsOverride {}

pub struct VideoTimingOffset;

impl Property for VideoTimingOffset {
    type Value = f64;

    const NAME: &CStr = c"video-timing-offset";
}

impl GetProperty for VideoTimingOffset {}

pub enum VideoSync {
  // audio
  Audio,
  // display-resample
  DisplayResample,
  // display-resample-vdrop
  DisplayResampleVdrop,
  // display-resample-desync
  DisplayResampleDesync,
  // display-tempo
  DisplayTempo,
  // display-adrop
  DisplayAdrop,
  // display-vdrop
  DisplayVdrop,
  // display-desync
  DisplayDesync,
  // desync
  Desync,
}

impl Property for VideoSync {
  type Value = Self;

    const NAME: &CStr = c"video-sync";
}

impl GetProperty for VideoSync {}

pub enum X11Netwm {
  // auto
  Auto,
  // no
  No,
  // yes
  Yes,
}

impl Property for X11Netwm {
  type Value = Self;

    const NAME: &CStr = c"x11-netwm";
}

impl GetProperty for X11Netwm {}

pub enum X11BypassCompositor {
  // no
  No,
  // yes
  Yes,
  // fs-only
  FsOnly,
  // never
  Never,
}

impl Property for X11BypassCompositor {
  type Value = Self;

    const NAME: &CStr = c"x11-bypass-compositor";
}

impl GetProperty for X11BypassCompositor {}

pub enum X11Present {
  // no
  No,
  // auto
  Auto,
  // yes
  Yes,
}

impl Property for X11Present {
  type Value = Self;

    const NAME: &CStr = c"x11-present";
}

impl GetProperty for X11Present {}

pub struct X11WidTitle;

impl Property for X11WidTitle {
    type Value = bool;

    const NAME: &CStr = c"x11-wid-title";
}

impl GetProperty for X11WidTitle {}

pub enum WaylandConfigureBounds {
  // auto
  Auto,
  // no
  No,
  // yes
  Yes,
}

impl Property for WaylandConfigureBounds {
  type Value = Self;

    const NAME: &CStr = c"wayland-configure-bounds";
}

impl GetProperty for WaylandConfigureBounds {}

pub enum WaylandContentType {
  // auto
  Auto,
  // none
  None,
  // photo
  Photo,
  // video
  Video,
  // game
  Game,
}

impl Property for WaylandContentType {
  type Value = Self;

    const NAME: &CStr = c"wayland-content-type";
}

impl GetProperty for WaylandContentType {}

pub struct WaylandDisableVsync;

impl Property for WaylandDisableVsync {
    type Value = bool;

    const NAME: &CStr = c"wayland-disable-vsync";
}

impl GetProperty for WaylandDisableVsync {}

pub enum WaylandInternalVsync {
  // no
  No,
  // auto
  Auto,
  // yes
  Yes,
}

impl Property for WaylandInternalVsync {
  type Value = Self;

    const NAME: &CStr = c"wayland-internal-vsync";
}

impl GetProperty for WaylandInternalVsync {}

pub struct WaylandEdgePixelsPointer;

impl Property for WaylandEdgePixelsPointer {
    type Value = i64;

    const NAME: &CStr = c"wayland-edge-pixels-pointer";
}

impl GetProperty for WaylandEdgePixelsPointer {}

pub struct WaylandEdgePixelsTouch;

impl Property for WaylandEdgePixelsTouch {
    type Value = i64;

    const NAME: &CStr = c"wayland-edge-pixels-touch";
}

impl GetProperty for WaylandEdgePixelsTouch {}

pub struct WaylandPresent;

impl Property for WaylandPresent {
    type Value = bool;

    const NAME: &CStr = c"wayland-present";
}

impl GetProperty for WaylandPresent {}

pub struct WaylandSession;

impl Property for WaylandSession {
    type Value = CString;

    const NAME: &CStr = c"wayland-session";
}

impl GetProperty for WaylandSession {}

pub struct SwapchainDepth;

impl Property for SwapchainDepth {
    type Value = i64;

    const NAME: &CStr = c"swapchain-depth";
}

impl GetProperty for SwapchainDepth {}

pub struct VoVdpauChromaDeint;

impl Property for VoVdpauChromaDeint {
    type Value = bool;

    const NAME: &CStr = c"vo-vdpau-chroma-deint";
}

impl GetProperty for VoVdpauChromaDeint {}

pub struct VoVdpauPullup;

impl Property for VoVdpauPullup {
    type Value = bool;

    const NAME: &CStr = c"vo-vdpau-pullup";
}

impl GetProperty for VoVdpauPullup {}

pub struct VoVdpauDenoise;

impl Property for VoVdpauDenoise {
    type Value = f32;

    const NAME: &CStr = c"vo-vdpau-denoise";
}

impl GetProperty for VoVdpauDenoise {}

pub struct VoVdpauSharpen;

impl Property for VoVdpauSharpen {
    type Value = f32;

    const NAME: &CStr = c"vo-vdpau-sharpen";
}

impl GetProperty for VoVdpauSharpen {}

pub struct VoVdpauHqscaling;

impl Property for VoVdpauHqscaling {
    type Value = i64;

    const NAME: &CStr = c"vo-vdpau-hqscaling";
}

impl GetProperty for VoVdpauHqscaling {}

pub struct VoVdpauFps;

impl Property for VoVdpauFps {
    type Value = f64;

    const NAME: &CStr = c"vo-vdpau-fps";
}

impl GetProperty for VoVdpauFps {}

pub struct VoVdpauCompositeDetect;

impl Property for VoVdpauCompositeDetect {
    type Value = bool;

    const NAME: &CStr = c"vo-vdpau-composite-detect";
}

impl GetProperty for VoVdpauCompositeDetect {}

pub struct VoVdpauQueuetimeWindowed;

impl Property for VoVdpauQueuetimeWindowed {
    type Value = i64;

    const NAME: &CStr = c"vo-vdpau-queuetime-windowed";
}

impl GetProperty for VoVdpauQueuetimeWindowed {}

pub struct VoVdpauQueuetimeFs;

impl Property for VoVdpauQueuetimeFs {
    type Value = i64;

    const NAME: &CStr = c"vo-vdpau-queuetime-fs";
}

impl GetProperty for VoVdpauQueuetimeFs {}

pub struct VoVdpauOutputSurfaces;

impl Property for VoVdpauOutputSurfaces {
    type Value = i64;

    const NAME: &CStr = c"vo-vdpau-output-surfaces";
}

impl GetProperty for VoVdpauOutputSurfaces {}

pub struct VoVdpauColorkey;

impl Property for VoVdpauColorkey {
    type Value = Color;

    const NAME: &CStr = c"vo-vdpau-colorkey";
}

impl GetProperty for VoVdpauColorkey {}

pub struct VoVdpauForceYuv;

impl Property for VoVdpauForceYuv {
    type Value = bool;

    const NAME: &CStr = c"vo-vdpau-force-yuv";
}

impl GetProperty for VoVdpauForceYuv {}

pub enum VoVaapiScaling {
  // default
  Default,
  // fast
  Fast,
  // hq
  Hq,
  // nla
  Nla,
}

impl Property for VoVaapiScaling {
  type Value = Self;

    const NAME: &CStr = c"vo-vaapi-scaling";
}

impl GetProperty for VoVaapiScaling {}

pub struct VoVaapiScaledOsd;

impl Property for VoVaapiScaledOsd {
    type Value = bool;

    const NAME: &CStr = c"vo-vaapi-scaled-osd";
}

impl GetProperty for VoVaapiScaledOsd {}

pub struct VoNullFps;

impl Property for VoNullFps {
    type Value = f64;

    const NAME: &CStr = c"vo-null-fps";
}

impl GetProperty for VoNullFps {}

pub struct VoImageOutdir;

impl Property for VoImageOutdir {
    type Value = CString;

    const NAME: &CStr = c"vo-image-outdir";
}

impl GetProperty for VoImageOutdir {}

pub enum VoImageFormat {
  // jpg
  Jpg,
  // png
  Png,
  // webp
  Webp,
  // jxl
  Jxl,
  // avif
  Avif,
}

impl Property for VoImageFormat {
  type Value = Self;

    const NAME: &CStr = c"vo-image-format";
}

impl GetProperty for VoImageFormat {}

pub struct VoImageJpegQuality;

impl Property for VoImageJpegQuality {
    type Value = i64;

    const NAME: &CStr = c"vo-image-jpeg-quality";
}

impl GetProperty for VoImageJpegQuality {}

pub struct VoImageJpegSourceChroma;

impl Property for VoImageJpegSourceChroma {
    type Value = bool;

    const NAME: &CStr = c"vo-image-jpeg-source-chroma";
}

impl GetProperty for VoImageJpegSourceChroma {}

pub struct VoImagePngCompression;

impl Property for VoImagePngCompression {
    type Value = i64;

    const NAME: &CStr = c"vo-image-png-compression";
}

impl GetProperty for VoImagePngCompression {}

pub struct VoImagePngFilter;

impl Property for VoImagePngFilter {
    type Value = i64;

    const NAME: &CStr = c"vo-image-png-filter";
}

impl GetProperty for VoImagePngFilter {}

pub struct VoImageWebpLossless;

impl Property for VoImageWebpLossless {
    type Value = bool;

    const NAME: &CStr = c"vo-image-webp-lossless";
}

impl GetProperty for VoImageWebpLossless {}

pub struct VoImageWebpQuality;

impl Property for VoImageWebpQuality {
    type Value = i64;

    const NAME: &CStr = c"vo-image-webp-quality";
}

impl GetProperty for VoImageWebpQuality {}

pub struct VoImageWebpCompression;

impl Property for VoImageWebpCompression {
    type Value = i64;

    const NAME: &CStr = c"vo-image-webp-compression";
}

impl GetProperty for VoImageWebpCompression {}

pub struct VoImageJxlDistance;

impl Property for VoImageJxlDistance {
    type Value = f64;

    const NAME: &CStr = c"vo-image-jxl-distance";
}

impl GetProperty for VoImageJxlDistance {}

pub struct VoImageJxlEffort;

impl Property for VoImageJxlEffort {
    type Value = i64;

    const NAME: &CStr = c"vo-image-jxl-effort";
}

impl GetProperty for VoImageJxlEffort {}

pub struct VoImageAvifEncoder;

impl Property for VoImageAvifEncoder {
    type Value = CString;

    const NAME: &CStr = c"vo-image-avif-encoder";
}

impl GetProperty for VoImageAvifEncoder {}

pub struct VoImageAvifOpts;

impl Property for VoImageAvifOpts {
    // type: Key/value list
    // default_value: Some(Map([("usage", String("allintra")), ("crf", String("0")), ("cpu-used", String("8"))]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"vo-image-avif-opts";
}

impl GetProperty for VoImageAvifOpts {}

pub struct VoImageAvifPixfmt;

impl Property for VoImageAvifPixfmt {
    type Value = CString;

    const NAME: &CStr = c"vo-image-avif-pixfmt";
}

impl GetProperty for VoImageAvifPixfmt {}

pub struct VoImageHighBitDepth;

impl Property for VoImageHighBitDepth {
    type Value = bool;

    const NAME: &CStr = c"vo-image-high-bit-depth";
}

impl GetProperty for VoImageHighBitDepth {}

pub struct VoImageTagColorspace;

impl Property for VoImageTagColorspace {
    type Value = bool;

    const NAME: &CStr = c"vo-image-tag-colorspace";
}

impl GetProperty for VoImageTagColorspace {}

pub enum VoTctAlgo {
  // plain
  Plain,
  // half-blocks
  HalfBlocks,
}

impl Property for VoTctAlgo {
  type Value = Self;

    const NAME: &CStr = c"vo-tct-algo";
}

impl GetProperty for VoTctAlgo {}

pub struct VoTctWidth;

impl Property for VoTctWidth {
    type Value = i64;

    const NAME: &CStr = c"vo-tct-width";
}

impl GetProperty for VoTctWidth {}

pub struct VoTctHeight;

impl Property for VoTctHeight {
    type Value = i64;

    const NAME: &CStr = c"vo-tct-height";
}

impl GetProperty for VoTctHeight {}

pub struct VoTct256;

impl Property for VoTct256 {
    type Value = bool;

    const NAME: &CStr = c"vo-tct-256";
}

impl GetProperty for VoTct256 {}

pub enum VoTctBuffering {
  // pixel
  Pixel,
  // line
  Line,
  // frame
  Frame,
}

impl Property for VoTctBuffering {
  type Value = Self;

    const NAME: &CStr = c"vo-tct-buffering";
}

impl GetProperty for VoTctBuffering {}

pub struct VoKittyWidth;

impl Property for VoKittyWidth {
    type Value = i64;

    const NAME: &CStr = c"vo-kitty-width";
}

impl GetProperty for VoKittyWidth {}

pub struct VoKittyHeight;

impl Property for VoKittyHeight {
    type Value = i64;

    const NAME: &CStr = c"vo-kitty-height";
}

impl GetProperty for VoKittyHeight {}

pub struct VoKittyTop;

impl Property for VoKittyTop {
    type Value = i64;

    const NAME: &CStr = c"vo-kitty-top";
}

impl GetProperty for VoKittyTop {}

pub struct VoKittyLeft;

impl Property for VoKittyLeft {
    type Value = i64;

    const NAME: &CStr = c"vo-kitty-left";
}

impl GetProperty for VoKittyLeft {}

pub struct VoKittyRows;

impl Property for VoKittyRows {
    type Value = i64;

    const NAME: &CStr = c"vo-kitty-rows";
}

impl GetProperty for VoKittyRows {}

pub struct VoKittyCols;

impl Property for VoKittyCols {
    type Value = i64;

    const NAME: &CStr = c"vo-kitty-cols";
}

impl GetProperty for VoKittyCols {}

pub struct VoKittyConfigClear;

impl Property for VoKittyConfigClear {
    type Value = bool;

    const NAME: &CStr = c"vo-kitty-config-clear";
}

impl GetProperty for VoKittyConfigClear {}

pub struct VoKittyAltScreen;

impl Property for VoKittyAltScreen {
    type Value = bool;

    const NAME: &CStr = c"vo-kitty-alt-screen";
}

impl GetProperty for VoKittyAltScreen {}

pub struct VoKittyUseShm;

impl Property for VoKittyUseShm {
    type Value = bool;

    const NAME: &CStr = c"vo-kitty-use-shm";
}

impl GetProperty for VoKittyUseShm {}

pub struct VoKittyAutoMultiplexerPassthrough;

impl Property for VoKittyAutoMultiplexerPassthrough {
    type Value = bool;

    const NAME: &CStr = c"vo-kitty-auto-multiplexer-passthrough";
}

impl GetProperty for VoKittyAutoMultiplexerPassthrough {}

pub enum Cache {
  // no
  No,
  // auto
  Auto,
  // yes
  Yes,
}

impl Property for Cache {
  type Value = Self;

    const NAME: &CStr = c"cache";
}

impl GetProperty for Cache {}

pub struct CacheOnDisk;

impl Property for CacheOnDisk {
    type Value = bool;

    const NAME: &CStr = c"cache-on-disk";
}

impl GetProperty for CacheOnDisk {}

pub struct DemuxerReadaheadSecs;

impl Property for DemuxerReadaheadSecs {
    type Value = f64;

    const NAME: &CStr = c"demuxer-readahead-secs";
}

impl GetProperty for DemuxerReadaheadSecs {}

pub struct DemuxerHysteresisSecs;

impl Property for DemuxerHysteresisSecs {
    type Value = f64;

    const NAME: &CStr = c"demuxer-hysteresis-secs";
}

impl GetProperty for DemuxerHysteresisSecs {}

pub struct DemuxerHysteresisBytes;

impl Property for DemuxerHysteresisBytes {
    type Value = u32;

    const NAME: &CStr = c"demuxer-hysteresis-bytes";
}

impl GetProperty for DemuxerHysteresisBytes {}

pub struct DemuxerMaxBytes;

impl Property for DemuxerMaxBytes {
    type Value = u32;

    const NAME: &CStr = c"demuxer-max-bytes";
}

impl GetProperty for DemuxerMaxBytes {}

pub struct DemuxerMaxBackBytes;

impl Property for DemuxerMaxBackBytes {
    type Value = u32;

    const NAME: &CStr = c"demuxer-max-back-bytes";
}

impl GetProperty for DemuxerMaxBackBytes {}

pub struct DemuxerDonateBuffer;

impl Property for DemuxerDonateBuffer {
    type Value = bool;

    const NAME: &CStr = c"demuxer-donate-buffer";
}

impl GetProperty for DemuxerDonateBuffer {}

pub struct ForceSeekable;

impl Property for ForceSeekable {
    type Value = bool;

    const NAME: &CStr = c"force-seekable";
}

impl GetProperty for ForceSeekable {}

pub struct CacheSecs;

impl Property for CacheSecs {
    type Value = f64;

    const NAME: &CStr = c"cache-secs";
}

impl GetProperty for CacheSecs {}

pub struct AccessReferences;

impl Property for AccessReferences {
    type Value = bool;

    const NAME: &CStr = c"access-references";
}

impl GetProperty for AccessReferences {}

pub enum DemuxerSeekableCache {
  // auto
  Auto,
  // no
  No,
  // yes
  Yes,
}

impl Property for DemuxerSeekableCache {
  type Value = Self;

    const NAME: &CStr = c"demuxer-seekable-cache";
}

impl GetProperty for DemuxerSeekableCache {}

pub enum Index {
  // default
  Default,
  // recreate
  Recreate,
}

impl Property for Index {
  type Value = Self;

    const NAME: &CStr = c"index";
}

impl GetProperty for Index {}

pub struct MfFps;

impl Property for MfFps {
    type Value = f64;

    const NAME: &CStr = c"mf-fps";
}

impl GetProperty for MfFps {}

pub struct MfType;

impl Property for MfType {
    type Value = CString;

    const NAME: &CStr = c"mf-type";
}

impl GetProperty for MfType {}

pub struct SubCreateCcTrack;

impl Property for SubCreateCcTrack {
    type Value = bool;

    const NAME: &CStr = c"sub-create-cc-track";
}

impl GetProperty for SubCreateCcTrack {}

pub struct StreamRecord;

impl Property for StreamRecord {
    type Value = CString;

    const NAME: &CStr = c"stream-record";
}

impl GetProperty for StreamRecord {}

pub enum VideoBackwardOverlap {
  // auto
  Auto,
}

impl Property for VideoBackwardOverlap {
  type Value = Self;

    const NAME: &CStr = c"video-backward-overlap";
}

impl GetProperty for VideoBackwardOverlap {}

pub enum AudioBackwardOverlap {
  // auto
  Auto,
}

impl Property for AudioBackwardOverlap {
  type Value = Self;

    const NAME: &CStr = c"audio-backward-overlap";
}

impl GetProperty for AudioBackwardOverlap {}

pub struct VideoBackwardBatch;

impl Property for VideoBackwardBatch {
    type Value = i64;

    const NAME: &CStr = c"video-backward-batch";
}

impl GetProperty for VideoBackwardBatch {}

pub struct AudioBackwardBatch;

impl Property for AudioBackwardBatch {
    type Value = i64;

    const NAME: &CStr = c"audio-backward-batch";
}

impl GetProperty for AudioBackwardBatch {}

pub struct DemuxerBackwardPlaybackStep;

impl Property for DemuxerBackwardPlaybackStep {
    type Value = f64;

    const NAME: &CStr = c"demuxer-backward-playback-step";
}

impl GetProperty for DemuxerBackwardPlaybackStep {}

pub struct MetadataCodepage;

impl Property for MetadataCodepage {
    type Value = CString;

    const NAME: &CStr = c"metadata-codepage";
}

impl GetProperty for MetadataCodepage {}

pub struct DirectoryFilterTypes;

impl Property for DirectoryFilterTypes {
    // type: String list
    // default_value: Some(Array([String("video"), String("audio"), String("image"), String("archive"), String("playlist")]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"directory-filter-types";
}

impl GetProperty for DirectoryFilterTypes {}

pub enum AutocreatePlaylist {
  // no
  No,
  // filter
  Filter,
  // same
  Same,
}

impl Property for AutocreatePlaylist {
  type Value = Self;

    const NAME: &CStr = c"autocreate-playlist";
}

impl GetProperty for AutocreatePlaylist {}

pub struct RarListAllVolumes;

impl Property for RarListAllVolumes {
    type Value = bool;

    const NAME: &CStr = c"rar-list-all-volumes";
}

impl GetProperty for RarListAllVolumes {}

pub struct DemuxerCacheDir;

impl Property for DemuxerCacheDir {
    type Value = CString;

    const NAME: &CStr = c"demuxer-cache-dir";
}

impl GetProperty for DemuxerCacheDir {}

pub enum DemuxerCacheUnlinkFiles {
  // immediate
  Immediate,
  // whendone
  Whendone,
  // no
  No,
}

impl Property for DemuxerCacheUnlinkFiles {
  type Value = Self;

    const NAME: &CStr = c"demuxer-cache-unlink-files";
}

impl GetProperty for DemuxerCacheUnlinkFiles {}

pub struct StreamBufferSize;

impl Property for StreamBufferSize {
    type Value = u32;

    const NAME: &CStr = c"stream-buffer-size";
}

impl GetProperty for StreamBufferSize {}

pub struct LoadUnsafePlaylists;

impl Property for LoadUnsafePlaylists {
    type Value = bool;

    const NAME: &CStr = c"load-unsafe-playlists";
}

impl GetProperty for LoadUnsafePlaylists {}

pub struct GpuContext;

impl Property for GpuContext {
    // type: Object settings list
    // default_value: Some(Array([]))
    // choices: Some(["auto", "waylandvk", "x11vk", "wayland", "x11egl", "drm", "displayvk"])
    type Value = ();

    const NAME: &CStr = c"gpu-context";
}

impl GetProperty for GpuContext {}

pub struct GpuApi;

impl Property for GpuApi {
    // type: Object settings list
    // default_value: Some(Array([]))
    // choices: Some(["auto", "vulkan", "opengl", "vulkan"])
    type Value = ();

    const NAME: &CStr = c"gpu-api";
}

impl GetProperty for GpuApi {}

pub struct GpuDebug;

impl Property for GpuDebug {
    type Value = bool;

    const NAME: &CStr = c"gpu-debug";
}

impl GetProperty for GpuDebug {}

pub struct GpuSw;

impl Property for GpuSw {
    type Value = bool;

    const NAME: &CStr = c"gpu-sw";
}

impl GetProperty for GpuSw {}

pub enum GpuDumbMode {
  // auto
  Auto,
  // yes
  Yes,
  // no
  No,
}

impl Property for GpuDumbMode {
  type Value = Self;

    const NAME: &CStr = c"gpu-dumb-mode";
}

impl GetProperty for GpuDumbMode {}

pub struct GammaFactor;

impl Property for GammaFactor {
    type Value = f32;

    const NAME: &CStr = c"gamma-factor";
}

impl GetProperty for GammaFactor {}

pub struct GammaAuto;

impl Property for GammaAuto {
    type Value = bool;

    const NAME: &CStr = c"gamma-auto";
}

impl GetProperty for GammaAuto {}

pub enum TargetPrim {
  // auto
  Auto,
  // bt.601-525
  Bt601525,
  // bt.601-625
  Bt601625,
  // bt.709
  Bt709,
  // bt.2020
  Bt2020,
  // bt.470m
  Bt470M,
  // apple
  Apple,
  // adobe
  Adobe,
  // prophoto
  Prophoto,
  // cie1931
  Cie1931,
  // dci-p3
  DciP3,
  // display-p3
  DisplayP3,
  // v-gamut
  VGamut,
  // s-gamut
  SGamut,
  // ebu3213
  Ebu3213,
  // film-c
  FilmC,
  // aces-ap0
  AcesAp0,
  // aces-ap1
  AcesAp1,
}

impl Property for TargetPrim {
  type Value = Self;

    const NAME: &CStr = c"target-prim";
}

impl GetProperty for TargetPrim {}

pub enum TargetTrc {
  // auto
  Auto,
  // bt.1886
  Bt1886,
  // srgb
  Srgb,
  // linear
  Linear,
  // gamma1.8
  Gamma1_8,
  // gamma2.0
  Gamma2_0,
  // gamma2.2
  Gamma2_2,
  // gamma2.4
  Gamma2_4,
  // gamma2.6
  Gamma2_6,
  // gamma2.8
  Gamma2_8,
  // prophoto
  Prophoto,
  // pq
  Pq,
  // hlg
  Hlg,
  // v-log
  VLog,
  // s-log1
  SLog1,
  // s-log2
  SLog2,
  // st428
  St428,
  // scrgb
  Scrgb,
}

impl Property for TargetTrc {
  type Value = Self;

    const NAME: &CStr = c"target-trc";
}

impl GetProperty for TargetTrc {}

pub enum TargetPeak {
  // auto
  Auto,
}

impl Property for TargetPeak {
  type Value = Self;

    const NAME: &CStr = c"target-peak";
}

impl GetProperty for TargetPeak {}

pub enum HdrReferenceWhite {
  // auto
  Auto,
}

impl Property for HdrReferenceWhite {
  type Value = Self;

    const NAME: &CStr = c"hdr-reference-white";
}

impl GetProperty for HdrReferenceWhite {}

pub enum SdrAdjustGamma {
  // auto
  Auto,
  // yes
  Yes,
  // no
  No,
}

impl Property for SdrAdjustGamma {
  type Value = Self;

    const NAME: &CStr = c"sdr-adjust-gamma";
}

impl GetProperty for SdrAdjustGamma {}

pub enum TreatSrgbAsPower22 {
  // no
  No,
  // input
  Input,
  // output
  Output,
  // both
  Both,
  // auto
  Auto,
}

impl Property for TreatSrgbAsPower22 {
  type Value = Self;

    const NAME: &CStr = c"treat-srgb-as-power22";
}

impl GetProperty for TreatSrgbAsPower22 {}

pub enum TargetContrast {
  // auto
  Auto,
  // inf
  Inf,
}

impl Property for TargetContrast {
  type Value = Self;

    const NAME: &CStr = c"target-contrast";
}

impl GetProperty for TargetContrast {}

pub struct TargetGamut;

impl Property for TargetGamut {
    type Value = CString;

    const NAME: &CStr = c"target-gamut";
}

impl GetProperty for TargetGamut {}

pub enum ToneMapping {
  // auto
  Auto,
  // clip
  Clip,
  // mobius
  Mobius,
  // reinhard
  Reinhard,
  // hable
  Hable,
  // gamma
  Gamma,
  // linear
  Linear,
  // spline
  Spline,
  // bt.2390
  Bt2390,
  // bt.2446a
  Bt2446A,
  // st2094-40
  St209440,
  // st2094-10
  St209410,
}

impl Property for ToneMapping {
  type Value = Self;

    const NAME: &CStr = c"tone-mapping";
}

impl GetProperty for ToneMapping {}

pub struct ToneMappingParam;

impl Property for ToneMappingParam {
    // type: Float
    // default_value: Some(String("default"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"tone-mapping-param";
}

impl GetProperty for ToneMappingParam {}

pub struct InverseToneMapping;

impl Property for InverseToneMapping {
    type Value = bool;

    const NAME: &CStr = c"inverse-tone-mapping";
}

impl GetProperty for InverseToneMapping {}

pub struct ToneMappingMaxBoost;

impl Property for ToneMappingMaxBoost {
    type Value = f32;

    const NAME: &CStr = c"tone-mapping-max-boost";
}

impl GetProperty for ToneMappingMaxBoost {}

pub struct ToneMappingVisualize;

impl Property for ToneMappingVisualize {
    type Value = bool;

    const NAME: &CStr = c"tone-mapping-visualize";
}

impl GetProperty for ToneMappingVisualize {}

pub enum GamutMappingMode {
  // auto
  Auto,
  // clip
  Clip,
  // perceptual
  Perceptual,
  // relative
  Relative,
  // saturation
  Saturation,
  // absolute
  Absolute,
  // desaturate
  Desaturate,
  // darken
  Darken,
  // warn
  Warn,
  // linear
  Linear,
}

impl Property for GamutMappingMode {
  type Value = Self;

    const NAME: &CStr = c"gamut-mapping-mode";
}

impl GetProperty for GamutMappingMode {}

pub enum HdrComputePeak {
  // auto
  Auto,
  // yes
  Yes,
  // no
  No,
}

impl Property for HdrComputePeak {
  type Value = Self;

    const NAME: &CStr = c"hdr-compute-peak";
}

impl GetProperty for HdrComputePeak {}

pub struct HdrPeakPercentile;

impl Property for HdrPeakPercentile {
    type Value = f32;

    const NAME: &CStr = c"hdr-peak-percentile";
}

impl GetProperty for HdrPeakPercentile {}

pub struct HdrPeakDecayRate;

impl Property for HdrPeakDecayRate {
    type Value = f32;

    const NAME: &CStr = c"hdr-peak-decay-rate";
}

impl GetProperty for HdrPeakDecayRate {}

pub struct HdrSceneThresholdLow;

impl Property for HdrSceneThresholdLow {
    type Value = f32;

    const NAME: &CStr = c"hdr-scene-threshold-low";
}

impl GetProperty for HdrSceneThresholdLow {}

pub struct HdrSceneThresholdHigh;

impl Property for HdrSceneThresholdHigh {
    type Value = f32;

    const NAME: &CStr = c"hdr-scene-threshold-high";
}

impl GetProperty for HdrSceneThresholdHigh {}

pub struct HdrContrastRecovery;

impl Property for HdrContrastRecovery {
    type Value = f32;

    const NAME: &CStr = c"hdr-contrast-recovery";
}

impl GetProperty for HdrContrastRecovery {}

pub struct HdrContrastSmoothness;

impl Property for HdrContrastSmoothness {
    type Value = f32;

    const NAME: &CStr = c"hdr-contrast-smoothness";
}

impl GetProperty for HdrContrastSmoothness {}

pub struct HdrMasteringClip;

impl Property for HdrMasteringClip {
    type Value = f32;

    const NAME: &CStr = c"hdr-mastering-clip";
}

impl GetProperty for HdrMasteringClip {}

pub struct HdrFilmStrength;

impl Property for HdrFilmStrength {
    type Value = f32;

    const NAME: &CStr = c"hdr-film-strength";
}

impl GetProperty for HdrFilmStrength {}

pub struct OpenglPbo;

impl Property for OpenglPbo {
    type Value = bool;

    const NAME: &CStr = c"opengl-pbo";
}

impl GetProperty for OpenglPbo {}

pub enum Scale {
  // bilinear
  Bilinear,
  // bicubic_fast
  BicubicFast,
  // oversample
  Oversample,
  // spline16
  Spline16,
  // spline36
  Spline36,
  // spline64
  Spline64,
  // sinc
  Sinc,
  // lanczos
  Lanczos,
  // ginseng
  Ginseng,
  // bicubic
  Bicubic,
  // hermite
  Hermite,
  // catmull_rom
  CatmullRom,
  // mitchell
  Mitchell,
  // robidoux
  Robidoux,
  // robidouxsharp
  Robidouxsharp,
  // box
  Box,
  // nearest
  Nearest,
  // triangle
  Triangle,
  // gaussian
  Gaussian,
  // jinc
  Jinc,
  // ewa_lanczos
  EwaLanczos,
  // ewa_hanning
  EwaHanning,
  // ewa_ginseng
  EwaGinseng,
  // ewa_lanczossharp
  EwaLanczossharp,
  // ewa_lanczos4sharpest
  EwaLanczos4Sharpest,
  // ewa_lanczossoft
  EwaLanczossoft,
  // haasnsoft
  Haasnsoft,
  // ewa_robidoux
  EwaRobidoux,
  // ewa_robidouxsharp
  EwaRobidouxsharp,
  // bartlett
  Bartlett,
  // cosine
  Cosine,
  // hanning
  Hanning,
  // tukey
  Tukey,
  // hamming
  Hamming,
  // quadric
  Quadric,
  // welch
  Welch,
  // kaiser
  Kaiser,
  // blackman
  Blackman,
  // sphinx
  Sphinx,
}

impl Property for Scale {
  type Value = Self;

    const NAME: &CStr = c"scale";
}

impl GetProperty for Scale {}

pub struct ScaleParam1;

impl Property for ScaleParam1 {
    // type: Float
    // default_value: Some(String("default"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"scale-param1";
}

impl GetProperty for ScaleParam1 {}

pub struct ScaleParam2;

impl Property for ScaleParam2 {
    // type: Float
    // default_value: Some(String("default"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"scale-param2";
}

impl GetProperty for ScaleParam2 {}

pub struct ScaleBlur;

impl Property for ScaleBlur {
    type Value = f32;

    const NAME: &CStr = c"scale-blur";
}

impl GetProperty for ScaleBlur {}

pub struct ScaleTaper;

impl Property for ScaleTaper {
    type Value = f32;

    const NAME: &CStr = c"scale-taper";
}

impl GetProperty for ScaleTaper {}

pub struct ScaleWparam;

impl Property for ScaleWparam {
    // type: Float
    // default_value: Some(String("default"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"scale-wparam";
}

impl GetProperty for ScaleWparam {}

pub struct ScaleWtaper;

impl Property for ScaleWtaper {
    type Value = f32;

    const NAME: &CStr = c"scale-wtaper";
}

impl GetProperty for ScaleWtaper {}

pub struct ScaleClamp;

impl Property for ScaleClamp {
    type Value = f32;

    const NAME: &CStr = c"scale-clamp";
}

impl GetProperty for ScaleClamp {}

pub struct ScaleRadius;

impl Property for ScaleRadius {
    type Value = f32;

    const NAME: &CStr = c"scale-radius";
}

impl GetProperty for ScaleRadius {}

pub struct ScaleAntiring;

impl Property for ScaleAntiring {
    type Value = f32;

    const NAME: &CStr = c"scale-antiring";
}

impl GetProperty for ScaleAntiring {}

pub enum ScaleWindow {
  // 
  None,
  // bartlett
  Bartlett,
  // cosine
  Cosine,
  // hanning
  Hanning,
  // tukey
  Tukey,
  // hamming
  Hamming,
  // quadric
  Quadric,
  // welch
  Welch,
  // kaiser
  Kaiser,
  // blackman
  Blackman,
  // sphinx
  Sphinx,
  // jinc
  Jinc,
}

impl Property for ScaleWindow {
  type Value = Self;

    const NAME: &CStr = c"scale-window";
}

impl GetProperty for ScaleWindow {}

pub enum Dscale {
  // 
  None,
  // bilinear
  Bilinear,
  // bicubic_fast
  BicubicFast,
  // oversample
  Oversample,
  // spline16
  Spline16,
  // spline36
  Spline36,
  // spline64
  Spline64,
  // sinc
  Sinc,
  // lanczos
  Lanczos,
  // ginseng
  Ginseng,
  // bicubic
  Bicubic,
  // hermite
  Hermite,
  // catmull_rom
  CatmullRom,
  // mitchell
  Mitchell,
  // robidoux
  Robidoux,
  // robidouxsharp
  Robidouxsharp,
  // box
  Box,
  // nearest
  Nearest,
  // triangle
  Triangle,
  // gaussian
  Gaussian,
  // jinc
  Jinc,
  // ewa_lanczos
  EwaLanczos,
  // ewa_hanning
  EwaHanning,
  // ewa_ginseng
  EwaGinseng,
  // ewa_lanczossharp
  EwaLanczossharp,
  // ewa_lanczos4sharpest
  EwaLanczos4Sharpest,
  // ewa_lanczossoft
  EwaLanczossoft,
  // haasnsoft
  Haasnsoft,
  // ewa_robidoux
  EwaRobidoux,
  // ewa_robidouxsharp
  EwaRobidouxsharp,
  // bartlett
  Bartlett,
  // cosine
  Cosine,
  // hanning
  Hanning,
  // tukey
  Tukey,
  // hamming
  Hamming,
  // quadric
  Quadric,
  // welch
  Welch,
  // kaiser
  Kaiser,
  // blackman
  Blackman,
  // sphinx
  Sphinx,
}

impl Property for Dscale {
  type Value = Self;

    const NAME: &CStr = c"dscale";
}

impl GetProperty for Dscale {}

pub struct DscaleParam1;

impl Property for DscaleParam1 {
    // type: Float
    // default_value: Some(String("default"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"dscale-param1";
}

impl GetProperty for DscaleParam1 {}

pub struct DscaleParam2;

impl Property for DscaleParam2 {
    // type: Float
    // default_value: Some(String("default"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"dscale-param2";
}

impl GetProperty for DscaleParam2 {}

pub struct DscaleBlur;

impl Property for DscaleBlur {
    type Value = f32;

    const NAME: &CStr = c"dscale-blur";
}

impl GetProperty for DscaleBlur {}

pub struct DscaleTaper;

impl Property for DscaleTaper {
    type Value = f32;

    const NAME: &CStr = c"dscale-taper";
}

impl GetProperty for DscaleTaper {}

pub struct DscaleWparam;

impl Property for DscaleWparam {
    // type: Float
    // default_value: Some(String("default"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"dscale-wparam";
}

impl GetProperty for DscaleWparam {}

pub struct DscaleWtaper;

impl Property for DscaleWtaper {
    type Value = f32;

    const NAME: &CStr = c"dscale-wtaper";
}

impl GetProperty for DscaleWtaper {}

pub struct DscaleClamp;

impl Property for DscaleClamp {
    type Value = f32;

    const NAME: &CStr = c"dscale-clamp";
}

impl GetProperty for DscaleClamp {}

pub struct DscaleRadius;

impl Property for DscaleRadius {
    type Value = f32;

    const NAME: &CStr = c"dscale-radius";
}

impl GetProperty for DscaleRadius {}

pub struct DscaleAntiring;

impl Property for DscaleAntiring {
    type Value = f32;

    const NAME: &CStr = c"dscale-antiring";
}

impl GetProperty for DscaleAntiring {}

pub enum DscaleWindow {
  // 
  None,
  // bartlett
  Bartlett,
  // cosine
  Cosine,
  // hanning
  Hanning,
  // tukey
  Tukey,
  // hamming
  Hamming,
  // quadric
  Quadric,
  // welch
  Welch,
  // kaiser
  Kaiser,
  // blackman
  Blackman,
  // sphinx
  Sphinx,
  // jinc
  Jinc,
}

impl Property for DscaleWindow {
  type Value = Self;

    const NAME: &CStr = c"dscale-window";
}

impl GetProperty for DscaleWindow {}

pub enum Cscale {
  // 
  None,
  // bilinear
  Bilinear,
  // bicubic_fast
  BicubicFast,
  // oversample
  Oversample,
  // spline16
  Spline16,
  // spline36
  Spline36,
  // spline64
  Spline64,
  // sinc
  Sinc,
  // lanczos
  Lanczos,
  // ginseng
  Ginseng,
  // bicubic
  Bicubic,
  // hermite
  Hermite,
  // catmull_rom
  CatmullRom,
  // mitchell
  Mitchell,
  // robidoux
  Robidoux,
  // robidouxsharp
  Robidouxsharp,
  // box
  Box,
  // nearest
  Nearest,
  // triangle
  Triangle,
  // gaussian
  Gaussian,
  // jinc
  Jinc,
  // ewa_lanczos
  EwaLanczos,
  // ewa_hanning
  EwaHanning,
  // ewa_ginseng
  EwaGinseng,
  // ewa_lanczossharp
  EwaLanczossharp,
  // ewa_lanczos4sharpest
  EwaLanczos4Sharpest,
  // ewa_lanczossoft
  EwaLanczossoft,
  // haasnsoft
  Haasnsoft,
  // ewa_robidoux
  EwaRobidoux,
  // ewa_robidouxsharp
  EwaRobidouxsharp,
  // bartlett
  Bartlett,
  // cosine
  Cosine,
  // hanning
  Hanning,
  // tukey
  Tukey,
  // hamming
  Hamming,
  // quadric
  Quadric,
  // welch
  Welch,
  // kaiser
  Kaiser,
  // blackman
  Blackman,
  // sphinx
  Sphinx,
}

impl Property for Cscale {
  type Value = Self;

    const NAME: &CStr = c"cscale";
}

impl GetProperty for Cscale {}

pub struct CscaleParam1;

impl Property for CscaleParam1 {
    // type: Float
    // default_value: Some(String("default"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"cscale-param1";
}

impl GetProperty for CscaleParam1 {}

pub struct CscaleParam2;

impl Property for CscaleParam2 {
    // type: Float
    // default_value: Some(String("default"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"cscale-param2";
}

impl GetProperty for CscaleParam2 {}

pub struct CscaleBlur;

impl Property for CscaleBlur {
    type Value = f32;

    const NAME: &CStr = c"cscale-blur";
}

impl GetProperty for CscaleBlur {}

pub struct CscaleTaper;

impl Property for CscaleTaper {
    type Value = f32;

    const NAME: &CStr = c"cscale-taper";
}

impl GetProperty for CscaleTaper {}

pub struct CscaleWparam;

impl Property for CscaleWparam {
    // type: Float
    // default_value: Some(String("default"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"cscale-wparam";
}

impl GetProperty for CscaleWparam {}

pub struct CscaleWtaper;

impl Property for CscaleWtaper {
    type Value = f32;

    const NAME: &CStr = c"cscale-wtaper";
}

impl GetProperty for CscaleWtaper {}

pub struct CscaleClamp;

impl Property for CscaleClamp {
    type Value = f32;

    const NAME: &CStr = c"cscale-clamp";
}

impl GetProperty for CscaleClamp {}

pub struct CscaleRadius;

impl Property for CscaleRadius {
    type Value = f32;

    const NAME: &CStr = c"cscale-radius";
}

impl GetProperty for CscaleRadius {}

pub struct CscaleAntiring;

impl Property for CscaleAntiring {
    type Value = f32;

    const NAME: &CStr = c"cscale-antiring";
}

impl GetProperty for CscaleAntiring {}

pub enum CscaleWindow {
  // 
  None,
  // bartlett
  Bartlett,
  // cosine
  Cosine,
  // hanning
  Hanning,
  // tukey
  Tukey,
  // hamming
  Hamming,
  // quadric
  Quadric,
  // welch
  Welch,
  // kaiser
  Kaiser,
  // blackman
  Blackman,
  // sphinx
  Sphinx,
  // jinc
  Jinc,
}

impl Property for CscaleWindow {
  type Value = Self;

    const NAME: &CStr = c"cscale-window";
}

impl GetProperty for CscaleWindow {}

pub enum Tscale {
  // oversample
  Oversample,
  // linear
  Linear,
  // spline16
  Spline16,
  // spline36
  Spline36,
  // spline64
  Spline64,
  // sinc
  Sinc,
  // lanczos
  Lanczos,
  // ginseng
  Ginseng,
  // bicubic
  Bicubic,
  // hermite
  Hermite,
  // catmull_rom
  CatmullRom,
  // mitchell
  Mitchell,
  // robidoux
  Robidoux,
  // robidouxsharp
  Robidouxsharp,
  // box
  Box,
  // nearest
  Nearest,
  // triangle
  Triangle,
  // gaussian
  Gaussian,
  // bartlett
  Bartlett,
  // cosine
  Cosine,
  // hanning
  Hanning,
  // tukey
  Tukey,
  // hamming
  Hamming,
  // quadric
  Quadric,
  // welch
  Welch,
  // kaiser
  Kaiser,
  // blackman
  Blackman,
  // sphinx
  Sphinx,
  // jinc
  Jinc,
}

impl Property for Tscale {
  type Value = Self;

    const NAME: &CStr = c"tscale";
}

impl GetProperty for Tscale {}

pub struct TscaleParam1;

impl Property for TscaleParam1 {
    // type: Float
    // default_value: Some(String("default"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"tscale-param1";
}

impl GetProperty for TscaleParam1 {}

pub struct TscaleParam2;

impl Property for TscaleParam2 {
    // type: Float
    // default_value: Some(String("default"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"tscale-param2";
}

impl GetProperty for TscaleParam2 {}

pub struct TscaleBlur;

impl Property for TscaleBlur {
    type Value = f32;

    const NAME: &CStr = c"tscale-blur";
}

impl GetProperty for TscaleBlur {}

pub struct TscaleTaper;

impl Property for TscaleTaper {
    type Value = f32;

    const NAME: &CStr = c"tscale-taper";
}

impl GetProperty for TscaleTaper {}

pub struct TscaleWparam;

impl Property for TscaleWparam {
    // type: Float
    // default_value: Some(String("default"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"tscale-wparam";
}

impl GetProperty for TscaleWparam {}

pub struct TscaleWtaper;

impl Property for TscaleWtaper {
    type Value = f32;

    const NAME: &CStr = c"tscale-wtaper";
}

impl GetProperty for TscaleWtaper {}

pub struct TscaleClamp;

impl Property for TscaleClamp {
    type Value = f32;

    const NAME: &CStr = c"tscale-clamp";
}

impl GetProperty for TscaleClamp {}

pub struct TscaleRadius;

impl Property for TscaleRadius {
    type Value = f32;

    const NAME: &CStr = c"tscale-radius";
}

impl GetProperty for TscaleRadius {}

pub struct TscaleAntiring;

impl Property for TscaleAntiring {
    type Value = f32;

    const NAME: &CStr = c"tscale-antiring";
}

impl GetProperty for TscaleAntiring {}

pub enum TscaleWindow {
  // 
  None,
  // bartlett
  Bartlett,
  // cosine
  Cosine,
  // hanning
  Hanning,
  // tukey
  Tukey,
  // hamming
  Hamming,
  // quadric
  Quadric,
  // welch
  Welch,
  // kaiser
  Kaiser,
  // blackman
  Blackman,
  // sphinx
  Sphinx,
  // jinc
  Jinc,
}

impl Property for TscaleWindow {
  type Value = Self;

    const NAME: &CStr = c"tscale-window";
}

impl GetProperty for TscaleWindow {}

pub struct ScalerResizesOnly;

impl Property for ScalerResizesOnly {
    type Value = bool;

    const NAME: &CStr = c"scaler-resizes-only";
}

impl GetProperty for ScalerResizesOnly {}

pub struct CorrectDownscaling;

impl Property for CorrectDownscaling {
    type Value = bool;

    const NAME: &CStr = c"correct-downscaling";
}

impl GetProperty for CorrectDownscaling {}

pub struct LinearDownscaling;

impl Property for LinearDownscaling {
    type Value = bool;

    const NAME: &CStr = c"linear-downscaling";
}

impl GetProperty for LinearDownscaling {}

pub struct LinearUpscaling;

impl Property for LinearUpscaling {
    type Value = bool;

    const NAME: &CStr = c"linear-upscaling";
}

impl GetProperty for LinearUpscaling {}

pub struct SigmoidUpscaling;

impl Property for SigmoidUpscaling {
    type Value = bool;

    const NAME: &CStr = c"sigmoid-upscaling";
}

impl GetProperty for SigmoidUpscaling {}

pub struct SigmoidCenter;

impl Property for SigmoidCenter {
    type Value = f32;

    const NAME: &CStr = c"sigmoid-center";
}

impl GetProperty for SigmoidCenter {}

pub struct SigmoidSlope;

impl Property for SigmoidSlope {
    type Value = f32;

    const NAME: &CStr = c"sigmoid-slope";
}

impl GetProperty for SigmoidSlope {}

pub struct FboFormat;

impl Property for FboFormat {
    type Value = CString;

    const NAME: &CStr = c"fbo-format";
}

impl GetProperty for FboFormat {}

pub enum DitherDepth {
  // no
  No,
  // auto
  Auto,
}

impl Property for DitherDepth {
  type Value = Self;

    const NAME: &CStr = c"dither-depth";
}

impl GetProperty for DitherDepth {}

pub enum Dither {
  // fruit
  Fruit,
  // ordered
  Ordered,
  // error-diffusion
  ErrorDiffusion,
  // no
  No,
}

impl Property for Dither {
  type Value = Self;

    const NAME: &CStr = c"dither";
}

impl GetProperty for Dither {}

pub struct DitherSizeFruit;

impl Property for DitherSizeFruit {
    type Value = i64;

    const NAME: &CStr = c"dither-size-fruit";
}

impl GetProperty for DitherSizeFruit {}

pub struct TemporalDither;

impl Property for TemporalDither {
    type Value = bool;

    const NAME: &CStr = c"temporal-dither";
}

impl GetProperty for TemporalDither {}

pub struct TemporalDitherPeriod;

impl Property for TemporalDitherPeriod {
    type Value = i64;

    const NAME: &CStr = c"temporal-dither-period";
}

impl GetProperty for TemporalDitherPeriod {}

pub struct ErrorDiffusion;

impl Property for ErrorDiffusion {
    type Value = CString;

    const NAME: &CStr = c"error-diffusion";
}

impl GetProperty for ErrorDiffusion {}

pub enum Background {
  // none
  None,
  // color
  Color,
  // tiles
  Tiles,
}

impl Property for Background {
  type Value = Self;

    const NAME: &CStr = c"background";
}

impl GetProperty for Background {}

pub struct OpenglRectangleTextures;

impl Property for OpenglRectangleTextures {
    type Value = bool;

    const NAME: &CStr = c"opengl-rectangle-textures";
}

impl GetProperty for OpenglRectangleTextures {}

pub struct BackgroundColor;

impl Property for BackgroundColor {
    type Value = Color;

    const NAME: &CStr = c"background-color";
}

impl GetProperty for BackgroundColor {}

pub struct BackgroundTileColor0;

impl Property for BackgroundTileColor0 {
    type Value = Color;

    const NAME: &CStr = c"background-tile-color-0";
}

impl GetProperty for BackgroundTileColor0 {}

pub struct BackgroundTileColor1;

impl Property for BackgroundTileColor1 {
    type Value = Color;

    const NAME: &CStr = c"background-tile-color-1";
}

impl GetProperty for BackgroundTileColor1 {}

pub struct BackgroundTileSize;

impl Property for BackgroundTileSize {
    type Value = i64;

    const NAME: &CStr = c"background-tile-size";
}

impl GetProperty for BackgroundTileSize {}

pub struct Interpolation;

impl Property for Interpolation {
    type Value = bool;

    const NAME: &CStr = c"interpolation";
}

impl GetProperty for Interpolation {}

pub struct InterpolationThreshold;

impl Property for InterpolationThreshold {
    type Value = f32;

    const NAME: &CStr = c"interpolation-threshold";
}

impl GetProperty for InterpolationThreshold {}

pub enum BlendSubtitles {
  // no
  No,
  // yes
  Yes,
  // video
  Video,
}

impl Property for BlendSubtitles {
  type Value = Self;

    const NAME: &CStr = c"blend-subtitles";
}

impl GetProperty for BlendSubtitles {}

pub struct GlslShaders;

impl Property for GlslShaders {
    // type: String list
    // default_value: Some(Array([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"glsl-shaders";
}

impl GetProperty for GlslShaders {}

pub struct GlslShaderOpts;

impl Property for GlslShaderOpts {
    // type: Key/value list
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"glsl-shader-opts";
}

impl GetProperty for GlslShaderOpts {}

pub struct Deband;

impl Property for Deband {
    type Value = bool;

    const NAME: &CStr = c"deband";
}

impl GetProperty for Deband {}

pub struct Sharpen;

impl Property for Sharpen {
    type Value = f32;

    const NAME: &CStr = c"sharpen";
}

impl GetProperty for Sharpen {}

pub struct GpuTexPadX;

impl Property for GpuTexPadX {
    type Value = i64;

    const NAME: &CStr = c"gpu-tex-pad-x";
}

impl GetProperty for GpuTexPadX {}

pub struct GpuTexPadY;

impl Property for GpuTexPadY {
    type Value = i64;

    const NAME: &CStr = c"gpu-tex-pad-y";
}

impl GetProperty for GpuTexPadY {}

pub struct GpuShaderCache;

impl Property for GpuShaderCache {
    type Value = bool;

    const NAME: &CStr = c"gpu-shader-cache";
}

impl GetProperty for GpuShaderCache {}

pub struct GpuShaderCacheDir;

impl Property for GpuShaderCacheDir {
    type Value = CString;

    const NAME: &CStr = c"gpu-shader-cache-dir";
}

impl GetProperty for GpuShaderCacheDir {}

pub struct GpuHwdecInterop;

impl Property for GpuHwdecInterop {
    type Value = CString;

    const NAME: &CStr = c"gpu-hwdec-interop";
}

impl GetProperty for GpuHwdecInterop {}

pub struct DebandIterations;

impl Property for DebandIterations {
    type Value = i64;

    const NAME: &CStr = c"deband-iterations";
}

impl GetProperty for DebandIterations {}

pub struct DebandThreshold;

impl Property for DebandThreshold {
    type Value = f32;

    const NAME: &CStr = c"deband-threshold";
}

impl GetProperty for DebandThreshold {}

pub struct DebandRange;

impl Property for DebandRange {
    type Value = f32;

    const NAME: &CStr = c"deband-range";
}

impl GetProperty for DebandRange {}

pub struct DebandGrain;

impl Property for DebandGrain {
    type Value = f32;

    const NAME: &CStr = c"deband-grain";
}

impl GetProperty for DebandGrain {}

pub struct UseEmbeddedIccProfile;

impl Property for UseEmbeddedIccProfile {
    type Value = bool;

    const NAME: &CStr = c"use-embedded-icc-profile";
}

impl GetProperty for UseEmbeddedIccProfile {}

pub struct IccProfile;

impl Property for IccProfile {
    type Value = CString;

    const NAME: &CStr = c"icc-profile";
}

impl GetProperty for IccProfile {}

pub struct IccProfileAuto;

impl Property for IccProfileAuto {
    type Value = bool;

    const NAME: &CStr = c"icc-profile-auto";
}

impl GetProperty for IccProfileAuto {}

pub struct IccCache;

impl Property for IccCache {
    type Value = bool;

    const NAME: &CStr = c"icc-cache";
}

impl GetProperty for IccCache {}

pub struct IccCacheDir;

impl Property for IccCacheDir {
    type Value = CString;

    const NAME: &CStr = c"icc-cache-dir";
}

impl GetProperty for IccCacheDir {}

pub struct IccIntent;

impl Property for IccIntent {
    type Value = i64;

    const NAME: &CStr = c"icc-intent";
}

impl GetProperty for IccIntent {}

pub enum IccForceContrast {
  // no
  No,
  // inf
  Inf,
}

impl Property for IccForceContrast {
  type Value = Self;

    const NAME: &CStr = c"icc-force-contrast";
}

impl GetProperty for IccForceContrast {}

pub struct Icc3DlutSize;

impl Property for Icc3DlutSize {
    type Value = CString;

    const NAME: &CStr = c"icc-3dlut-size";
}

impl GetProperty for Icc3DlutSize {}

pub struct IccUseLuma;

impl Property for IccUseLuma {
    type Value = bool;

    const NAME: &CStr = c"icc-use-luma";
}

impl GetProperty for IccUseLuma {}

pub struct ToneMappingKneeAdaptation;

impl Property for ToneMappingKneeAdaptation {
    type Value = f32;

    const NAME: &CStr = c"tone-mapping-knee-adaptation";
}

impl GetProperty for ToneMappingKneeAdaptation {}

pub struct ToneMappingKneeMinimum;

impl Property for ToneMappingKneeMinimum {
    type Value = f32;

    const NAME: &CStr = c"tone-mapping-knee-minimum";
}

impl GetProperty for ToneMappingKneeMinimum {}

pub struct ToneMappingKneeMaximum;

impl Property for ToneMappingKneeMaximum {
    type Value = f32;

    const NAME: &CStr = c"tone-mapping-knee-maximum";
}

impl GetProperty for ToneMappingKneeMaximum {}

pub struct ToneMappingKneeDefault;

impl Property for ToneMappingKneeDefault {
    type Value = f32;

    const NAME: &CStr = c"tone-mapping-knee-default";
}

impl GetProperty for ToneMappingKneeDefault {}

pub struct ToneMappingKneeOffset;

impl Property for ToneMappingKneeOffset {
    type Value = f32;

    const NAME: &CStr = c"tone-mapping-knee-offset";
}

impl GetProperty for ToneMappingKneeOffset {}

pub struct ToneMappingSlopeTuning;

impl Property for ToneMappingSlopeTuning {
    type Value = f32;

    const NAME: &CStr = c"tone-mapping-slope-tuning";
}

impl GetProperty for ToneMappingSlopeTuning {}

pub struct ToneMappingSlopeOffset;

impl Property for ToneMappingSlopeOffset {
    type Value = f32;

    const NAME: &CStr = c"tone-mapping-slope-offset";
}

impl GetProperty for ToneMappingSlopeOffset {}

pub struct ToneMappingSplineContrast;

impl Property for ToneMappingSplineContrast {
    type Value = f32;

    const NAME: &CStr = c"tone-mapping-spline-contrast";
}

impl GetProperty for ToneMappingSplineContrast {}

pub struct ToneMappingReinhardContrast;

impl Property for ToneMappingReinhardContrast {
    type Value = f32;

    const NAME: &CStr = c"tone-mapping-reinhard-contrast";
}

impl GetProperty for ToneMappingReinhardContrast {}

pub struct ToneMappingLinearKnee;

impl Property for ToneMappingLinearKnee {
    type Value = f32;

    const NAME: &CStr = c"tone-mapping-linear-knee";
}

impl GetProperty for ToneMappingLinearKnee {}

pub struct ToneMappingExposure;

impl Property for ToneMappingExposure {
    type Value = f32;

    const NAME: &CStr = c"tone-mapping-exposure";
}

impl GetProperty for ToneMappingExposure {}

pub enum SubHdrPeak {
  // auto
  Auto,
  // sdr
  Sdr,
}

impl Property for SubHdrPeak {
  type Value = Self;

    const NAME: &CStr = c"sub-hdr-peak";
}

impl GetProperty for SubHdrPeak {}

pub enum ImageSubsHdrPeak {
  // sdr
  Sdr,
  // video
  Video,
  // video-static
  VideoStatic,
  // video-dynamic
  VideoDynamic,
}

impl Property for ImageSubsHdrPeak {
  type Value = Self;

    const NAME: &CStr = c"image-subs-hdr-peak";
}

impl GetProperty for ImageSubsHdrPeak {}

pub struct AllowDelayedPeakDetect;

impl Property for AllowDelayedPeakDetect {
    type Value = bool;

    const NAME: &CStr = c"allow-delayed-peak-detect";
}

impl GetProperty for AllowDelayedPeakDetect {}

pub enum BorderBackground {
  // none
  None,
  // color
  Color,
  // tiles
  Tiles,
  // blur
  Blur,
}

impl Property for BorderBackground {
  type Value = Self;

    const NAME: &CStr = c"border-background";
}

impl GetProperty for BorderBackground {}

pub struct BackgroundBlurRadius;

impl Property for BackgroundBlurRadius {
    type Value = f32;

    const NAME: &CStr = c"background-blur-radius";
}

impl GetProperty for BackgroundBlurRadius {}

pub struct CornerRounding;

impl Property for CornerRounding {
    type Value = f32;

    const NAME: &CStr = c"corner-rounding";
}

impl GetProperty for CornerRounding {}

pub struct InterpolationPreserve;

impl Property for InterpolationPreserve {
    type Value = bool;

    const NAME: &CStr = c"interpolation-preserve";
}

impl GetProperty for InterpolationPreserve {}

pub struct Lut;

impl Property for Lut {
    type Value = CString;

    const NAME: &CStr = c"lut";
}

impl GetProperty for Lut {}

pub enum LutType {
  // auto
  Auto,
  // native
  Native,
  // normalized
  Normalized,
  // conversion
  Conversion,
}

impl Property for LutType {
  type Value = Self;

    const NAME: &CStr = c"lut-type";
}

impl GetProperty for LutType {}

pub struct ImageLut;

impl Property for ImageLut {
    type Value = CString;

    const NAME: &CStr = c"image-lut";
}

impl GetProperty for ImageLut {}

pub enum ImageLutType {
  // auto
  Auto,
  // native
  Native,
  // normalized
  Normalized,
  // conversion
  Conversion,
}

impl Property for ImageLutType {
  type Value = Self;

    const NAME: &CStr = c"image-lut-type";
}

impl GetProperty for ImageLutType {}

pub struct TargetLut;

impl Property for TargetLut {
    type Value = CString;

    const NAME: &CStr = c"target-lut";
}

impl GetProperty for TargetLut {}

pub enum TargetColorspaceHint {
  // auto
  Auto,
  // no
  No,
  // yes
  Yes,
}

impl Property for TargetColorspaceHint {
  type Value = Self;

    const NAME: &CStr = c"target-colorspace-hint";
}

impl GetProperty for TargetColorspaceHint {}

pub enum TargetColorspaceHintMode {
  // target
  Target,
  // source
  Source,
  // source-dynamic
  SourceDynamic,
}

impl Property for TargetColorspaceHintMode {
  type Value = Self;

    const NAME: &CStr = c"target-colorspace-hint-mode";
}

impl GetProperty for TargetColorspaceHintMode {}

pub struct TargetColorspaceHintStrict;

impl Property for TargetColorspaceHintStrict {
    type Value = bool;

    const NAME: &CStr = c"target-colorspace-hint-strict";
}

impl GetProperty for TargetColorspaceHintStrict {}

pub struct LibplaceboOpts;

impl Property for LibplaceboOpts {
    // type: Key/value list
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"libplacebo-opts";
}

impl GetProperty for LibplaceboOpts {}

pub enum SpirvCompiler {
  // auto
  Auto,
}

impl Property for SpirvCompiler {
  type Value = Self;

    const NAME: &CStr = c"spirv-compiler";
}

impl GetProperty for SpirvCompiler {}

pub struct OpenglGlfinish;

impl Property for OpenglGlfinish {
    type Value = bool;

    const NAME: &CStr = c"opengl-glfinish";
}

impl GetProperty for OpenglGlfinish {}

pub struct OpenglWaitvsync;

impl Property for OpenglWaitvsync {
    type Value = bool;

    const NAME: &CStr = c"opengl-waitvsync";
}

impl GetProperty for OpenglWaitvsync {}

pub struct OpenglSwapinterval;

impl Property for OpenglSwapinterval {
    type Value = i64;

    const NAME: &CStr = c"opengl-swapinterval";
}

impl GetProperty for OpenglSwapinterval {}

pub struct OpenglCheckPatternA;

impl Property for OpenglCheckPatternA {
    type Value = i64;

    const NAME: &CStr = c"opengl-check-pattern-a";
}

impl GetProperty for OpenglCheckPatternA {}

pub struct OpenglCheckPatternB;

impl Property for OpenglCheckPatternB {
    type Value = i64;

    const NAME: &CStr = c"opengl-check-pattern-b";
}

impl GetProperty for OpenglCheckPatternB {}

pub enum OpenglEs {
  // auto
  Auto,
  // yes
  Yes,
  // no
  No,
}

impl Property for OpenglEs {
  type Value = Self;

    const NAME: &CStr = c"opengl-es";
}

impl GetProperty for OpenglEs {}

pub enum OpenglEarlyFlush {
  // no
  No,
  // yes
  Yes,
  // auto
  Auto,
}

impl Property for OpenglEarlyFlush {
  type Value = Self;

    const NAME: &CStr = c"opengl-early-flush";
}

impl GetProperty for OpenglEarlyFlush {}

pub struct EglConfigId;

impl Property for EglConfigId {
    type Value = i64;

    const NAME: &CStr = c"egl-config-id";
}

impl GetProperty for EglConfigId {}

pub enum EglOutputFormat {
  // auto
  Auto,
  // rgb8
  Rgb8,
  // rgba8
  Rgba8,
  // rgb10
  Rgb10,
  // rgb10_a2
  Rgb10A2,
  // rgb16
  Rgb16,
  // rgba16
  Rgba16,
  // rgb16f
  Rgb16F,
  // rgba16f
  Rgba16F,
  // rgb32f
  Rgb32F,
  // rgba32f
  Rgba32F,
}

impl Property for EglOutputFormat {
  type Value = Self;

    const NAME: &CStr = c"egl-output-format";
}

impl GetProperty for EglOutputFormat {}

pub struct VulkanDevice;

impl Property for VulkanDevice {
    type Value = CString;

    const NAME: &CStr = c"vulkan-device";
}

impl GetProperty for VulkanDevice {}

pub enum VulkanSwapMode {
  // auto
  Auto,
  // fifo
  Fifo,
  // fifo-relaxed
  FifoRelaxed,
  // mailbox
  Mailbox,
  // immediate
  Immediate,
}

impl Property for VulkanSwapMode {
  type Value = Self;

    const NAME: &CStr = c"vulkan-swap-mode";
}

impl GetProperty for VulkanSwapMode {}

pub struct VulkanQueueCount;

impl Property for VulkanQueueCount {
    type Value = i64;

    const NAME: &CStr = c"vulkan-queue-count";
}

impl GetProperty for VulkanQueueCount {}

pub struct VulkanAsyncTransfer;

impl Property for VulkanAsyncTransfer {
    type Value = bool;

    const NAME: &CStr = c"vulkan-async-transfer";
}

impl GetProperty for VulkanAsyncTransfer {}

pub struct VulkanAsyncCompute;

impl Property for VulkanAsyncCompute {
    type Value = bool;

    const NAME: &CStr = c"vulkan-async-compute";
}

impl GetProperty for VulkanAsyncCompute {}

pub struct VulkanDisplayDisplay;

impl Property for VulkanDisplayDisplay {
    type Value = i64;

    const NAME: &CStr = c"vulkan-display-display";
}

impl GetProperty for VulkanDisplayDisplay {}

pub struct VulkanDisplayMode;

impl Property for VulkanDisplayMode {
    type Value = i64;

    const NAME: &CStr = c"vulkan-display-mode";
}

impl GetProperty for VulkanDisplayMode {}

pub struct VulkanDisplayPlane;

impl Property for VulkanDisplayPlane {
    type Value = i64;

    const NAME: &CStr = c"vulkan-display-plane";
}

impl GetProperty for VulkanDisplayPlane {}

pub struct DrmDevice;

impl Property for DrmDevice {
    type Value = CString;

    const NAME: &CStr = c"drm-device";
}

impl GetProperty for DrmDevice {}

pub struct DrmConnector;

impl Property for DrmConnector {
    type Value = CString;

    const NAME: &CStr = c"drm-connector";
}

impl GetProperty for DrmConnector {}

pub struct DrmMode;

impl Property for DrmMode {
    type Value = CString;

    const NAME: &CStr = c"drm-mode";
}

impl GetProperty for DrmMode {}

pub enum DrmDrawPlane {
  // primary
  Primary,
  // overlay
  Overlay,
}

impl Property for DrmDrawPlane {
  type Value = Self;

    const NAME: &CStr = c"drm-draw-plane";
}

impl GetProperty for DrmDrawPlane {}

pub enum DrmDrmprimeVideoPlane {
  // primary
  Primary,
  // overlay
  Overlay,
}

impl Property for DrmDrmprimeVideoPlane {
  type Value = Self;

    const NAME: &CStr = c"drm-drmprime-video-plane";
}

impl GetProperty for DrmDrmprimeVideoPlane {}

pub enum DrmFormat {
  // xrgb8888
  Xrgb8888,
  // xrgb2101010
  Xrgb2101010,
  // xbgr8888
  Xbgr8888,
  // xbgr2101010
  Xbgr2101010,
  // rgb565
  Rgb565,
  // yuyv
  Yuyv,
}

impl Property for DrmFormat {
  type Value = Self;

    const NAME: &CStr = c"drm-format";
}

impl GetProperty for DrmFormat {}

pub struct DrmDrawSurfaceSize;

impl Property for DrmDrawSurfaceSize {
    // type: Window size
    // default_value: Some(String(""))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"drm-draw-surface-size";
}

impl GetProperty for DrmDrawSurfaceSize {}

pub enum DrmVrrEnabled {
  // no
  No,
  // yes
  Yes,
  // auto
  Auto,
}

impl Property for DrmVrrEnabled {
  type Value = Self;

    const NAME: &CStr = c"drm-vrr-enabled";
}

impl GetProperty for DrmVrrEnabled {}

pub enum CudaDecodeDevice {
  // auto
  Auto,
}

impl Property for CudaDecodeDevice {
  type Value = Self;

    const NAME: &CStr = c"cuda-decode-device";
}

impl GetProperty for CudaDecodeDevice {}

pub struct VaapiDevice;

impl Property for VaapiDevice {
    type Value = CString;

    const NAME: &CStr = c"vaapi-device";
}

impl GetProperty for VaapiDevice {}

pub enum SwsScaler {
  // fast-bilinear
  FastBilinear,
  // bilinear
  Bilinear,
  // bicubic
  Bicubic,
  // x
  X,
  // point
  Point,
  // area
  Area,
  // bicublin
  Bicublin,
  // gauss
  Gauss,
  // sinc
  Sinc,
  // lanczos
  Lanczos,
  // spline
  Spline,
}

impl Property for SwsScaler {
  type Value = Self;

    const NAME: &CStr = c"sws-scaler";
}

impl GetProperty for SwsScaler {}

pub struct SwsLgb;

impl Property for SwsLgb {
    type Value = f32;

    const NAME: &CStr = c"sws-lgb";
}

impl GetProperty for SwsLgb {}

pub struct SwsCgb;

impl Property for SwsCgb {
    type Value = f32;

    const NAME: &CStr = c"sws-cgb";
}

impl GetProperty for SwsCgb {}

pub struct SwsCvs;

impl Property for SwsCvs {
    type Value = i64;

    const NAME: &CStr = c"sws-cvs";
}

impl GetProperty for SwsCvs {}

pub struct SwsChs;

impl Property for SwsChs {
    type Value = i64;

    const NAME: &CStr = c"sws-chs";
}

impl GetProperty for SwsChs {}

pub struct SwsLs;

impl Property for SwsLs {
    type Value = f32;

    const NAME: &CStr = c"sws-ls";
}

impl GetProperty for SwsLs {}

pub struct SwsCs;

impl Property for SwsCs {
    type Value = f32;

    const NAME: &CStr = c"sws-cs";
}

impl GetProperty for SwsCs {}

pub struct SwsFast;

impl Property for SwsFast {
    type Value = bool;

    const NAME: &CStr = c"sws-fast";
}

impl GetProperty for SwsFast {}

pub struct SwsBitexact;

impl Property for SwsBitexact {
    type Value = bool;

    const NAME: &CStr = c"sws-bitexact";
}

impl GetProperty for SwsBitexact {}

pub struct SwsAllowZimg;

impl Property for SwsAllowZimg {
    type Value = bool;

    const NAME: &CStr = c"sws-allow-zimg";
}

impl GetProperty for SwsAllowZimg {}

pub enum ZimgScaler {
  // point
  Point,
  // bilinear
  Bilinear,
  // bicubic
  Bicubic,
  // spline16
  Spline16,
  // spline36
  Spline36,
  // lanczos
  Lanczos,
}

impl Property for ZimgScaler {
  type Value = Self;

    const NAME: &CStr = c"zimg-scaler";
}

impl GetProperty for ZimgScaler {}

pub struct ZimgScalerParamA;

impl Property for ZimgScalerParamA {
    // type: Double
    // default_value: Some(String("default"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"zimg-scaler-param-a";
}

impl GetProperty for ZimgScalerParamA {}

pub struct ZimgScalerParamB;

impl Property for ZimgScalerParamB {
    // type: Double
    // default_value: Some(String("default"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"zimg-scaler-param-b";
}

impl GetProperty for ZimgScalerParamB {}

pub enum ZimgScalerChroma {
  // point
  Point,
  // bilinear
  Bilinear,
  // bicubic
  Bicubic,
  // spline16
  Spline16,
  // spline36
  Spline36,
  // lanczos
  Lanczos,
}

impl Property for ZimgScalerChroma {
  type Value = Self;

    const NAME: &CStr = c"zimg-scaler-chroma";
}

impl GetProperty for ZimgScalerChroma {}

pub struct ZimgScalerChromaParamA;

impl Property for ZimgScalerChromaParamA {
    // type: Double
    // default_value: Some(String("default"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"zimg-scaler-chroma-param-a";
}

impl GetProperty for ZimgScalerChromaParamA {}

pub struct ZimgScalerChromaParamB;

impl Property for ZimgScalerChromaParamB {
    // type: Double
    // default_value: Some(String("default"))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"zimg-scaler-chroma-param-b";
}

impl GetProperty for ZimgScalerChromaParamB {}

pub enum ZimgDither {
  // no
  No,
  // ordered
  Ordered,
  // random
  Random,
  // error-diffusion
  ErrorDiffusion,
}

impl Property for ZimgDither {
  type Value = Self;

    const NAME: &CStr = c"zimg-dither";
}

impl GetProperty for ZimgDither {}

pub struct ZimgFast;

impl Property for ZimgFast {
    type Value = bool;

    const NAME: &CStr = c"zimg-fast";
}

impl GetProperty for ZimgFast {}

pub enum ZimgThreads {
  // auto
  Auto,
}

impl Property for ZimgThreads {
  type Value = Self;

    const NAME: &CStr = c"zimg-threads";
}

impl GetProperty for ZimgThreads {}

pub struct O;

impl Property for O {
    type Value = CString;

    const NAME: &CStr = c"o";
}

impl GetProperty for O {}

pub struct Of;

impl Property for Of {
    type Value = CString;

    const NAME: &CStr = c"of";
}

impl GetProperty for Of {}

pub struct Ofopts;

impl Property for Ofopts {
    // type: Key/value list
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"ofopts";
}

impl GetProperty for Ofopts {}

pub struct Ovc;

impl Property for Ovc {
    type Value = CString;

    const NAME: &CStr = c"ovc";
}

impl GetProperty for Ovc {}

pub struct Ovcopts;

impl Property for Ovcopts {
    // type: Key/value list
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"ovcopts";
}

impl GetProperty for Ovcopts {}

pub struct Oac;

impl Property for Oac {
    type Value = CString;

    const NAME: &CStr = c"oac";
}

impl GetProperty for Oac {}

pub struct Oacopts;

impl Property for Oacopts {
    // type: Key/value list
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"oacopts";
}

impl GetProperty for Oacopts {}

pub struct Orawts;

impl Property for Orawts {
    type Value = bool;

    const NAME: &CStr = c"orawts";
}

impl GetProperty for Orawts {}

pub struct OcopyMetadata;

impl Property for OcopyMetadata {
    type Value = bool;

    const NAME: &CStr = c"ocopy-metadata";
}

impl GetProperty for OcopyMetadata {}

pub struct OsetMetadata;

impl Property for OsetMetadata {
    // type: Key/value list
    // default_value: Some(Map([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"oset-metadata";
}

impl GetProperty for OsetMetadata {}

pub struct OremoveMetadata;

impl Property for OremoveMetadata {
    // type: String list
    // default_value: Some(Array([]))
    // choices: None
    type Value = ();

    const NAME: &CStr = c"oremove-metadata";
}

impl GetProperty for OremoveMetadata {}

